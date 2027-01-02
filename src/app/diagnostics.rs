use std::path::PathBuf;

use iced::Task;

use super::{Tessera, now};
use crate::backend::diagnostics;
use crate::message::Message;
use crate::model::LogLevel;

impl Tessera {
    pub(super) fn hide_secrets(&self) {
        let accounts = self.library.accounts.iter();
        diagnostics::hide(
            accounts
                .flat_map(|a| [a.name.clone(), a.uuid.clone()])
                .collect(),
        );
    }

    pub(super) fn set_log_level(&mut self, level: LogLevel) {
        self.library.prefs.log_level = level;
        diagnostics::set_level(level);
        self.save();
    }

    pub(super) fn open_logs(&mut self) {
        let dir = diagnostics::directory();
        match std::fs::create_dir_all(&dir) {
            Ok(()) => self.open_target(&dir.to_string_lossy()),
            Err(error) => self.notify(trf!(
                "Не удалось создать папку: {error}",
                "Couldn't create the folder: {error}"
            )),
        }
    }

    pub(super) fn export_report(&mut self) -> Task<Message> {
        self.hide_secrets();
        let java: Vec<u8> = self
            .java
            .system
            .keys()
            .chain(&self.java.managed)
            .copied()
            .collect();
        let summary = diagnostics::summary(&self.library, &java, self.memory.total);
        let builds = self.library.builds.iter().map(|b| b.id).collect();
        Task::perform(
            diagnostics::export(summary, builds, now()),
            Message::ReportSaved,
        )
    }

    pub(super) fn on_report(&mut self, result: Result<PathBuf, String>) {
        match result {
            Ok(path) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                self.notify(trf!("Отчёт сохранён: {name}", "Report saved: {name}"));
                self.open_logs();
            }
            Err(error) => self.notify(trf!(
                "Не удалось сохранить отчёт: {error}",
                "Couldn't save the report: {error}"
            )),
        }
    }
}
