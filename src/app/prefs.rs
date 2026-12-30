use iced::Task;

use super::Tessera;
use crate::i18n;
use crate::message::Message;
use crate::model::Language;

impl Tessera {
    pub(super) fn set_language(&mut self, language: Language) {
        self.library.prefs.language = language;
        i18n::apply(language);
        self.save();
    }

    pub(super) fn set_ping_every(&mut self, seconds: u16) {
        self.library.prefs.ping_every = seconds;
        self.save();
    }

    pub(super) fn set_ping_timeout(&mut self, seconds: u8) -> Task<Message> {
        self.library.prefs.ping_timeout = seconds;
        self.save();
        self.ping_servers()
    }

    pub(super) fn toggle_section(&mut self, pinned: bool) {
        let prefs = &mut self.library.prefs;
        let shown = if pinned {
            &mut prefs.show_pinned
        } else {
            &mut prefs.show_recent
        };
        *shown = !*shown;
        self.save();
    }
}
