use iced::Task;
use iced::widget::image;

use super::{Auth, Modal, Tessera};
use crate::backend::account::AuthStep;
use crate::backend::{account, files, icons, modrinth};
use crate::message::{Message, Page};

impl Tessera {
    pub fn client_id(&self) -> String {
        account::resolve_client_id()
    }

    pub(super) fn sign_in(&mut self) -> Task<Message> {
        let client_id = self.client_id();
        self.auth_generation += 1;
        self.auth = Auth::Connecting;
        let generation = self.auth_generation;
        let target = self.auth_target.clone();
        Task::run(account::sign_in(client_id, target), move |step| {
            Message::Auth(generation, step)
        })
    }

    pub fn avatar(&self) -> Option<&image::Handle> {
        self.account_avatar(&self.account.as_ref()?.uuid)
    }

    pub fn account_avatar(&self, uuid: &str) -> Option<&image::Handle> {
        self.icons.get(&icons::avatar_url(uuid))?.as_ref()
    }

    pub(super) fn load_avatars(&mut self) -> Task<Message> {
        let known = self.library.accounts.iter().map(|a| a.uuid.as_str());
        let signed = self.account.as_ref().map(|p| p.uuid.as_str());
        let urls: Vec<String> = known.chain(signed).map(icons::avatar_url).collect();
        let mut tasks = Vec::new();
        for url in urls {
            if self.icons.contains_key(&url) {
                continue;
            }
            self.icons.insert(url.clone(), None);
            let key = url.clone();
            tasks.push(Task::perform(icons::refresh(url), move |picture| {
                Message::IconLoaded(key.clone(), picture)
            }));
        }
        Task::batch(tasks)
    }

    pub(super) fn load_icons(&mut self) -> Task<Message> {
        let build = self.current.and_then(|id| self.build(id));
        let id = build.map_or(0, |b| b.id);
        let mods = build.map_or(&[][..], |b| &b.mods);
        let urls: Vec<String> = mods
            .iter()
            .filter_map(|m| m.icon_url.as_ref())
            .chain(self.catalog.hits.iter().filter_map(|h| h.icon_url.as_ref()))
            .filter(|url| !url.is_empty() && !self.icons.contains_key(*url))
            .cloned()
            .collect();
        let unknown: Vec<String> = mods
            .iter()
            .filter(|m| m.icon_url.is_none() && !files::is_local(&m.slug))
            .filter(|m| !self.asked_icons.contains(&m.slug))
            .map(|m| m.slug.clone())
            .collect();

        let mut tasks = Vec::new();
        for url in urls {
            if self.icons.insert(url.clone(), None).is_none() {
                let key = url.clone();
                tasks.push(Task::perform(icons::load(url), move |picture| {
                    Message::IconLoaded(key.clone(), picture)
                }));
            }
        }
        if !unknown.is_empty() {
            self.asked_icons.extend(unknown.iter().cloned());
            tasks.push(Task::perform(modrinth::icon_urls(unknown), move |found| {
                Message::IconUrls(id, found)
            }));
        }
        Task::batch(tasks)
    }

    pub(super) fn on_account(&mut self) {
        if self.account.is_some() {
            self.page = Page::Settings;
        } else {
            let active = self.library.active_account.clone();
            if self.auth_target != active {
                self.reset_auth(active);
            }
            self.modal = Some(Modal::Login);
        }
    }

    fn reset_auth(&mut self, target: Option<String>) {
        self.auth_target = target;
        self.auth = Auth::Idle;
        self.auth_generation += 1;
    }

    pub(super) fn add_account(&mut self) {
        self.reset_auth(None);
        self.modal = Some(Modal::Login);
    }

    pub(super) fn switch_account(&mut self, uuid: String) -> Task<Message> {
        self.reset_auth(Some(uuid));
        self.modal = Some(Modal::Login);
        self.sign_in()
    }

    pub(super) fn sign_out(&mut self, uuid: String) -> Task<Message> {
        account::forget(&uuid);
        let was_active = self.library.remove_account(&uuid);
        self.save();
        let signed_in = self.account.as_ref().is_some_and(|p| p.uuid == uuid);
        if !signed_in && !was_active {
            return Task::none();
        }
        self.account = None;
        self.reset_auth(None);
        match self.library.accounts.first().map(|a| a.uuid.clone()) {
            Some(next) => {
                self.auth_target = Some(next);
                self.sign_in()
            }
            None => Task::none(),
        }
    }

    pub(super) fn on_auth(&mut self, generation: u64, step: AuthStep) -> Task<Message> {
        if generation != self.auth_generation {
            return Task::none();
        }
        match step {
            AuthStep::Code { code, url } => self.auth = Auth::Code { code, url },
            AuthStep::Done(profile) => {
                self.auth = Auth::Idle;
                self.library
                    .remember_account(&profile.uuid, &profile.username);
                self.save();
                self.hide_secrets();
                self.auth_target = Some(profile.uuid.clone());
                self.account = Some(profile);
                if matches!(self.modal, Some(Modal::Login)) {
                    self.modal = None;
                }
                let avatars = self.load_avatars();
                if let Some((build, server)) = self.after_login.take() {
                    return Task::batch([avatars, self.play(build, server)]);
                }
                return avatars;
            }
            AuthStep::Failed(error) => {
                let reason = account::explain(&error);
                tracing::warn!("Sign-in failed: {error}");
                self.auth = Auth::Error(reason.clone());
                self.notify(trf!(
                    "Вход не выполнен. {reason}",
                    "Sign-in failed. {reason}"
                ));
            }
        }
        Task::none()
    }

    pub(super) fn open_folder(&mut self, id: u64) {
        let dir = files::instance_dir(id);
        match std::fs::create_dir_all(&dir) {
            Ok(()) => self.open_target(&dir.to_string_lossy()),
            Err(error) => self.notify(trf!(
                "Не удалось создать папку: {error}",
                "Couldn't create the folder: {error}"
            )),
        }
    }
}
