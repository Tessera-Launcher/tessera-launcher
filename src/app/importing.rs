use std::path::PathBuf;

use iced::Task;

use super::{Modal, Tessera};
use crate::backend::mrpack::ImportEvent;
use crate::backend::{files, mrpack};
use crate::message::{Message, Tab};
use crate::model::{Build, Gc};

impl Tessera {
    pub(super) fn start_import(&mut self, source: mrpack::Source) -> Task<Message> {
        if self.import.is_some() {
            self.notify(tr!(
                "Дождитесь окончания текущего импорта",
                "Wait for the current import to finish"
            ));
            return Task::none();
        }
        if !self.storage_ready() {
            return Task::none();
        }
        self.modal = None;
        self.import = Some(tr!("Подготовка…", "Preparing…").into());
        Task::run(mrpack::import(source), Message::Import)
    }

    pub(super) fn finish_import(&mut self, pack: mrpack::Imported) -> Task<Message> {
        let mut id = self.library.next_id();
        while files::instance_dir(id).exists() {
            id += 1;
        }
        if let Err(error) = std::fs::rename(&pack.folder, files::instance_dir(id)) {
            self.notify(trf!(
                "Не удалось сохранить сборку: {error}",
                "Couldn't save the build: {error}"
            ));
            return Task::none();
        }
        self.library.builds.push(Build {
            id,
            name: pack.name.clone(),
            group: String::new(),
            loader: pack.loader,
            loader_version: pack.loader_version,
            mc: pack.mc,
            memory_gb: self.memory.recommended(),
            gc: Gc::G1,
            tab: true,
            last_launch: None,
            mods: Vec::new(),
            avatar: None,
        });
        self.save();
        self.record("Импортирована сборка", pack.name.clone(), false);
        self.notify(trf!("Сборка «{}» готова", "Build “{}” is ready", pack.name));
        self.tab = Tab::Content;
        self.open_tab(id)
    }

    pub(super) fn on_pack_picked(
        &mut self,
        result: Result<Option<PathBuf>, String>,
    ) -> Task<Message> {
        match result {
            Ok(Some(path)) => return self.start_import(mrpack::Source::File(path)),
            Ok(None) => {}
            Err(error) => self.notify(error),
        }
        Task::none()
    }

    pub(super) fn on_import_file(&mut self) -> Task<Message> {
        if let Some(Modal::Import(path)) = &self.modal {
            let path = std::path::PathBuf::from(path.trim().trim_matches('"'));
            if path.is_file() {
                return self.start_import(mrpack::Source::File(path));
            }
            self.notify(tr!("Файл не найден", "File not found"));
        }
        Task::none()
    }

    pub(super) fn on_file_dropped(&mut self, path: PathBuf) -> Task<Message> {
        let pack = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mrpack"));
        if pack {
            return self.start_import(mrpack::Source::File(path));
        }
        self.notify(tr!(
            "Перетаскивать можно только файлы .mrpack",
            "Only .mrpack files can be dropped here"
        ));
        Task::none()
    }

    pub(super) fn on_import(&mut self, event: ImportEvent) -> Task<Message> {
        match event {
            mrpack::ImportEvent::Progress(text) => self.import = Some(text),
            mrpack::ImportEvent::Done(result) => {
                self.import = None;
                match result {
                    Ok(pack) => return self.finish_import(pack),
                    Err(error) => {
                        self.notify(trf!("Импорт не удался. {error}", "Import failed. {error}"))
                    }
                }
            }
        }
        Task::none()
    }
}
