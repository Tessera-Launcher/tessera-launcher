use super::{Tessera, now};
use crate::backend::storage;
use crate::model::Activity;

impl Tessera {
    pub(super) fn notify(&mut self, text: impl Into<String>) {
        let text = text.into();
        tracing::info!("{text}");
        self.toast = Some((text.clone(), 40));
        self.notifications.push(text);
        if !self.notifications_open {
            self.unread += 1;
        }
    }

    pub(super) fn save(&mut self) {
        self.library.sync_tabs();
        self.library.active_build = self.current;
        if let Err(error) = storage::save(&self.library) {
            self.notify(trf!(
                "Не удалось сохранить настройки: {error}",
                "Couldn't save settings: {error}"
            ));
        }
    }

    pub(super) fn record(&mut self, text: &str, subject: impl Into<String>, warn: bool) {
        let subject = subject.into();
        let list = &mut self.library.activity;
        if warn && list.iter().any(|a| a.warn && a.subject == subject) {
            return;
        }
        list.push(Activity {
            time: now(),
            text: text.into(),
            subject,
            warn,
        });
        let extra = list.len().saturating_sub(8);
        list.drain(..extra);
        self.save();
    }
}
