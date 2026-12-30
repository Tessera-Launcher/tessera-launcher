use std::path::PathBuf;

use iced::Task;

use super::{Modal, Tessera};
use crate::backend;
use crate::backend::export::Summary;
use crate::backend::{dialog, export, files};
use crate::message::Message;

impl Tessera {
    pub(super) fn start_export(&mut self) -> Task<Message> {
        let Some(Modal::Export {
            build,
            path,
            settings,
            worlds,
        }) = &self.modal
        else {
            return Task::none();
        };
        if self.exporting || path.trim().is_empty() {
            return Task::none();
        }
        let id = *build;
        let Some(found) = self.build(id) else {
            return Task::none();
        };
        if self.is_running(id) || self.is_installing(id) {
            self.notify(tr!(
                "Сначала дождитесь окончания игры или установки",
                "Wait for the game or installation to finish first"
            ));
            return Task::none();
        }
        if found
            .mods
            .iter()
            .any(|m| m.enabled && m.file.is_none() && !files::is_local(&m.slug))
        {
            self.notify(tr!(
                "Часть модов ещё не скачана. Скачайте их и повторите экспорт",
                "Some mods aren't downloaded yet. Download them and export again"
            ));
            return Task::none();
        }
        let mut target = std::path::PathBuf::from(path.trim().trim_matches('"'));
        if !target
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mrpack"))
        {
            target.as_mut_os_string().push(".mrpack");
        }
        if !target.is_absolute() {
            self.notify(tr!(
                "Укажите полный путь к файлу",
                "Enter the full file path"
            ));
            return Task::none();
        }
        let request = export::Request {
            instance: files::instance_dir(id),
            target: target.clone(),
            name: found.name.clone(),
            mc: found.mc.clone(),
            loader: found.loader,
            loader_version: found.loader_version.clone(),
            settings: *settings,
            worlds: *worlds,
        };
        self.exporting = true;
        let shown = target.to_string_lossy().into_owned();
        Task::perform(export::export(request), move |result| {
            Message::Exported(shown.clone(), result)
        })
    }

    pub(super) fn on_open_export(&mut self, build: u64) {
        if let Some(found) = self.build(build) {
            let path = export::default_target(&backend::downloads_dir(), &found.name);
            self.modal = Some(Modal::Export {
                build,
                path: path.to_string_lossy().into_owned(),
                settings: true,
                worlds: false,
            });
        }
    }

    pub(super) fn pick_export(&mut self) -> Task<Message> {
        if let Some(Modal::Export { path, .. }) = &self.modal {
            return Task::perform(dialog::save_mrpack(path.into()), Message::ExportPicked);
        }
        Task::none()
    }

    pub(super) fn on_export_picked(&mut self, result: Result<Option<PathBuf>, String>) {
        match result {
            Ok(Some(mut chosen)) => {
                if !chosen
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("mrpack"))
                {
                    chosen.as_mut_os_string().push(".mrpack");
                }
                if let Some(Modal::Export { path, .. }) = &mut self.modal {
                    *path = chosen.to_string_lossy().into_owned();
                }
            }
            Ok(None) => {}
            Err(error) => self.notify(error),
        }
    }

    pub(super) fn on_exported(&mut self, path: String, result: Result<Summary, String>) {
        self.exporting = false;
        match result {
            Ok(summary) => {
                if matches!(self.modal, Some(Modal::Export { .. })) {
                    self.modal = None;
                }
                let file = std::path::Path::new(&path)
                    .file_name()
                    .map_or(path.clone(), |n| n.to_string_lossy().into_owned());
                self.record("Экспорт сборки", file, false);
                self.notify(trf!(
                    "Сборка сохранена: {path}\nПо ссылкам с Modrinth: {}, файлов внутри: {}",
                    "Build saved: {path}\nLinked from Modrinth: {}, files inside: {}",
                    summary.linked,
                    summary.bundled
                ));
            }
            Err(error) => self.notify(trf!("Экспорт не удался. {error}", "Export failed. {error}")),
        }
    }
}
