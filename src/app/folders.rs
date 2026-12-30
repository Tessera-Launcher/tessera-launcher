use std::path::PathBuf;

use iced::Task;

use super::Tessera;
use crate::backend::{dialog, files, folders, java, relocate};
use crate::message::{Folder, Message};

impl Tessera {
    pub(super) fn storage_ready(&mut self) -> bool {
        if self.moving {
            self.notify(tr!(
                "Дождитесь окончания переноса сборок",
                "Wait until the builds are moved"
            ));
            return false;
        }
        if !folders::builds_available() {
            let path = folders::builds();
            self.notify(trf!(
                "Папка сборок недоступна: {}",
                "Builds folder is unavailable: {}",
                path.display()
            ));
            return false;
        }
        true
    }

    fn busy(&self) -> bool {
        self.moving
            || self.run.is_some()
            || !self.installing.is_empty()
            || self.import.is_some()
            || self.exporting
    }

    pub(super) fn open_location(&mut self, folder: Folder) {
        let dir = match folder {
            Folder::Data => folders::default_builds(),
            Folder::Builds => folders::builds(),
            Folder::Cache => folders::cache(),
            Folder::Logs => self
                .library
                .folders
                .logs
                .clone()
                .unwrap_or_else(folders::builds),
        };
        if folder == Folder::Builds && !folders::builds_available() {
            self.storage_ready();
            return;
        }
        match std::fs::create_dir_all(&dir) {
            Ok(()) => self.open_target(&dir.to_string_lossy()),
            Err(error) => self.notify(trf!(
                "Не удалось открыть папку: {error}",
                "Couldn't open the folder: {error}"
            )),
        }
    }

    pub(super) fn choose_folder(&mut self, folder: Folder) -> Task<Message> {
        if self.busy() {
            self.notify(tr!(
                "Дождитесь окончания игры, установки или переноса",
                "Wait for the game, installation or move to finish"
            ));
            return Task::none();
        }
        Task::perform(dialog::pick_folder(), move |result| {
            Message::FolderPicked(folder, result)
        })
    }

    pub(super) fn folder_picked(
        &mut self,
        folder: Folder,
        result: Result<Option<PathBuf>, String>,
    ) -> Task<Message> {
        match result {
            Ok(Some(path)) => self.change_folder(folder, Some(path)),
            Ok(None) => Task::none(),
            Err(error) => {
                self.notify(error);
                Task::none()
            }
        }
    }

    pub(super) fn change_folder(
        &mut self,
        folder: Folder,
        chosen: Option<PathBuf>,
    ) -> Task<Message> {
        if self.busy() {
            self.notify(tr!(
                "Дождитесь окончания игры, установки или переноса",
                "Wait for the game, installation or move to finish"
            ));
            return Task::none();
        }
        match folder {
            Folder::Data => Task::none(),
            Folder::Builds => self.move_builds(chosen),
            Folder::Cache => {
                self.library.folders.cache = chosen;
                self.apply_folders();
                self.icons.clear();
                self.asked_icons.clear();
                Task::batch([
                    self.load_avatars(),
                    self.load_icons(),
                    Task::perform(java::scan(), Message::JavaScanned),
                ])
            }
            Folder::Logs => {
                self.library.folders.logs = chosen;
                self.apply_folders();
                Task::none()
            }
        }
    }

    fn apply_folders(&mut self) {
        folders::set(self.library.folders.clone());
        self.save();
    }

    fn move_builds(&mut self, chosen: Option<PathBuf>) -> Task<Message> {
        let chosen = chosen.filter(|path| *path != folders::default_builds());
        let from = folders::builds();
        let to = chosen.clone().unwrap_or_else(folders::default_builds);
        if from == to {
            return Task::none();
        }
        if !folders::builds_available() {
            self.notify(tr!(
                "Сначала подключите прежнюю папку сборок",
                "Reconnect the previous builds folder first"
            ));
            return Task::none();
        }
        let names: Vec<String> = self
            .library
            .builds
            .iter()
            .map(|b| files::instance_name(b.id))
            .collect();
        self.moving = true;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || relocate::relocate(&from, &to, &names))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()))
            },
            move |result| Message::BuildsMoved(chosen.clone(), result),
        )
    }

    pub(super) fn builds_moved(
        &mut self,
        chosen: Option<PathBuf>,
        result: Result<Vec<PathBuf>, String>,
    ) -> Task<Message> {
        self.moving = false;
        match result {
            Ok(leftovers) => {
                self.library.folders.builds = chosen;
                self.apply_folders();
                self.notify(tr!("Сборки перенесены", "Builds moved"));
                Task::perform(
                    async move {
                        for path in leftovers {
                            let _ = tokio::fs::remove_dir_all(path).await;
                        }
                    },
                    |()| Message::Frame,
                )
            }
            Err(error) => {
                self.notify(error);
                Task::none()
            }
        }
    }
}
