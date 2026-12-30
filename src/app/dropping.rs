use std::path::PathBuf;

use iced::Task;

use super::{Modal, Tessera};
use crate::backend::files::{self, AddError};
use crate::backend::mrpack;
use crate::message::{Message, Page};
use crate::model::{Kind, Loader};

impl Tessera {
    pub(super) fn on_file_dropped(&mut self, path: PathBuf) -> Task<Message> {
        self.hovering_file = false;
        if files::is_extension(&path, "mrpack") {
            return self.start_import(mrpack::Source::File(path));
        }
        if files::is_extension(&path, "jar") {
            return self.drop_mod(path);
        }
        self.notify(tr!(
            "Перетаскивать можно только файлы .jar и .mrpack",
            "Only .jar and .mrpack files can be dropped here"
        ));
        Task::none()
    }

    fn drop_target(&self) -> Result<(u64, String), &'static str> {
        let build = self
            .active()
            .filter(|_| self.page == Page::Build && !matches!(self.modal, Some(Modal::Build(_))))
            .ok_or(tr!(
                "Откройте сборку, в которую нужно добавить мод",
                "Open the build you want to add the mod to"
            ))?;
        if build.loader == Loader::Vanilla {
            return Err(tr!(
                "На Vanilla моды не работают",
                "Mods don't work on Vanilla"
            ));
        }
        if self.is_running(build.id) || self.is_installing(build.id) {
            return Err(tr!(
                "Дождитесь окончания игры или установки",
                "Wait for the game or installation to finish first"
            ));
        }
        Ok((build.id, build.name.clone()))
    }

    fn drop_mod(&mut self, path: PathBuf) -> Task<Message> {
        if !self.storage_ready() {
            return Task::none();
        }
        let (id, name) = match self.drop_target() {
            Ok(target) => target,
            Err(reason) => {
                self.notify(reason);
                return Task::none();
            }
        };
        let dir = files::content_dir(id, Kind::Mod);
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || files::add_mod(&path, &dir).map_err(describe))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()))
            },
            move |result| Message::ModAdded(id, name.clone(), result),
        )
    }

    pub(super) fn on_mod_added(
        &mut self,
        id: u64,
        build: String,
        result: Result<String, String>,
    ) -> Task<Message> {
        match result {
            Ok(file) => {
                self.record("Установлен", file.clone(), false);
                self.notify(trf!(
                    "{file} добавлен в «{build}»",
                    "{file} added to “{build}”"
                ));
                self.sync_mods(id, true)
            }
            Err(error) => {
                self.notify(error);
                Task::none()
            }
        }
    }
}

fn describe(error: AddError) -> String {
    match error {
        AddError::Exists(name) => trf!(
            "{name} уже есть в этой сборке",
            "{name} is already in this build"
        ),
        AddError::NotJar => tr!(
            "Файл повреждён или это не .jar",
            "The file is damaged or isn't a .jar"
        )
        .to_string(),
        AddError::BadName => tr!("Недопустимое имя файла", "Invalid file name").to_string(),
        AddError::Io(error) => trf!(
            "Не удалось добавить мод: {error}",
            "Couldn't add the mod: {error}"
        ),
    }
}
