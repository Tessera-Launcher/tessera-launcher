use std::path::PathBuf;

use iced::Task;
use iced::widget::image;

use super::{Avatar, Form, Modal, Tessera};
use crate::backend::{avatar, files};
use crate::message::{Field, Message, Page};
use crate::model::{Build, Gc, Loader, java_major};

pub(super) fn load_picture(path: std::path::PathBuf) -> Task<Message> {
    Task::perform(avatar::load(path), Message::AvatarLoaded)
}

impl Tessera {
    pub fn build(&self, id: u64) -> Option<&Build> {
        self.library.builds.iter().find(|b| b.id == id)
    }

    pub fn active(&self) -> Option<&Build> {
        self.current.and_then(|id| self.build(id))
    }

    pub(super) fn build_mut(&mut self, id: u64) -> Option<&mut Build> {
        self.library.builds.iter_mut().find(|b| b.id == id)
    }

    pub fn form_error(&self, form: &Form) -> Option<&'static str> {
        if form.id.is_none()
            && form.loader != Loader::Vanilla
            && self
                .versions
                .of(form.loader, &form.mc)
                .is_some_and(Vec::is_empty)
        {
            return Some(tr!(
                "Для этой версии Minecraft такого загрузчика нет",
                "This loader is not available for this Minecraft version"
            ));
        }
        form.error()
    }

    pub(super) fn save_build(&mut self) -> Task<Message> {
        let Some(Modal::Build(form)) = &self.modal else {
            return Task::none();
        };
        if self.form_error(form).is_some() {
            return Task::none();
        }
        let mut form = form.clone();
        form.name = form.name.trim().to_string();
        if form.loader == Loader::Vanilla {
            form.loader_version.clear();
        }
        self.modal = None;

        match form.id {
            None => {
                let mut id = self.library.next_id();
                while files::instance_dir(id).exists() {
                    id += 1;
                }
                let avatar = self.store_avatar(id, &form.avatar);
                self.library.builds.push(Build {
                    avatar,
                    id,
                    name: form.name,
                    group: form.group,
                    loader: form.loader,
                    loader_version: form.loader_version,
                    mc: form.mc,
                    memory_gb: form.memory,
                    gc: form.gc,
                    tab: true,
                    last_launch: None,
                    mods: Vec::new(),
                });
                self.save();
                self.open_tab(id)
            }
            Some(id) => {
                let locked = self.is_running(id) || self.is_installing(id);
                let avatar = self.store_avatar(id, &form.avatar);
                if let Some(build) = self.build_mut(id) {
                    build.name = form.name;
                    build.group = form.group;
                    let old = std::mem::replace(&mut build.avatar, avatar);
                    if let Some(old) = old.filter(|old| build.avatar.as_ref() != Some(old))
                        && files::safe_file_name(&old, ".png")
                    {
                        let _ = std::fs::remove_file(files::instance_dir(id).join(old));
                    }
                    if !locked {
                        build.memory_gb = form.memory;
                        build.gc = form.gc;
                    }
                }
                if locked {
                    self.notify(tr!(
                        "Пока сборка занята, память и Java не меняются",
                        "Memory and Java can't change while the build is busy"
                    ));
                }
                self.save();
                Task::none()
            }
        }
    }

    pub(super) fn store_avatar(&mut self, id: u64, choice: &Avatar) -> Option<String> {
        match choice {
            Avatar::Keep(name) => name.clone(),
            Avatar::New(bytes, _) => match avatar::store(&files::instance_dir(id), bytes) {
                Ok(name) => Some(name),
                Err(error) => {
                    self.notify(trf!(
                        "Не удалось сохранить картинку: {error}",
                        "Couldn't save the picture: {error}"
                    ));
                    self.build(id).and_then(|b| b.avatar.clone())
                }
            },
        }
    }

    pub(super) fn delete_build(&mut self) {
        let Some(Modal::Build(form)) = &mut self.modal else {
            return;
        };
        let Some(id) = form.id else {
            return;
        };
        if !form.confirm_delete {
            form.confirm_delete = true;
            return;
        }
        if self.is_running(id) || self.is_installing(id) {
            self.notify(tr!(
                "Сначала дождитесь окончания игры или установки",
                "Wait for the game or installation to finish first"
            ));
            return;
        }
        let dir = files::instance_dir(id);
        if dir.exists()
            && let Err(error) = std::fs::remove_dir_all(&dir)
        {
            self.notify(trf!(
                "Не удалось удалить папку сборки: {error}",
                "Couldn't delete the build folder: {error}"
            ));
            return;
        }
        self.modal = None;
        self.library.builds.retain(|b| b.id != id);
        self.logs.remove(&id);
        let fallback = self.library.builds.first().map(|b| b.id);
        match fallback {
            Some(other) => {
                for server in &mut self.library.servers {
                    if server.build == id {
                        server.build = other;
                    }
                }
            }
            None => self.library.servers.clear(),
        }
        if self.current == Some(id) {
            self.current = self.library.tabs().first().map(|b| b.id);
            self.page = Page::Library;
        }
        self.save();
    }

    pub(super) fn on_new_build(&mut self) -> Task<Message> {
        self.modal = Some(Modal::Build(Form {
            id: None,
            avatar: Avatar::Keep(None),
            name: tr!("Новая сборка", "New build").into(),
            loader: Loader::Fabric,
            loader_version: String::new(),
            mc: self.versions.game.first().cloned().unwrap_or_default(),
            group: self
                .group
                .clone()
                .or_else(|| self.library.groups.first().cloned())
                .unwrap_or_default(),
            gc: Gc::G1,
            memory: self.memory.recommended().min(4),
            confirm_delete: false,
            auto: true,
            latest: true,
        }));
        if let Some(Modal::Build(form)) = &mut self.modal {
            form.loader_version = self
                .versions
                .of(form.loader, &form.mc)
                .and_then(|list| list.first().cloned())
                .unwrap_or_default();
        }
        self.versions.errors.clear();
        self.versions.unsupported.clear();
        self.fit_version();
        self.load_versions()
    }

    pub(super) fn on_edit_build(&mut self, id: u64) {
        self.modal = self.build(id).map(|b| {
            Modal::Build(Form {
                id: Some(b.id),
                avatar: Avatar::Keep(b.avatar.clone()),
                name: b.name.clone(),
                loader: b.loader,
                loader_version: b.loader_version.clone(),
                mc: b.mc.clone(),
                group: b.group.clone(),
                gc: b.gc,
                memory: self.memory.clamp(b.memory_gb),
                confirm_delete: false,
                auto: false,
                latest: false,
            })
        });
    }

    pub(super) fn on_form(&mut self, field: Field) -> Task<Message> {
        let mut reload = false;
        let refit = matches!(field, Field::Loader(_));
        if let Some(Modal::Build(form)) = &mut self.modal {
            form.confirm_delete = false;
            match field {
                Field::Name(name) => form.name = name.chars().take(32).collect(),
                Field::Loader(loader) => {
                    form.loader = loader;
                    reload = true;
                }
                Field::LoaderVersion(version) => {
                    form.loader_version = version.trim().into();
                    form.auto = false;
                }
                Field::Minecraft(mc) => {
                    form.latest = false;
                    form.mc = mc.trim().into();
                    if java_major(&form.mc) < 17 {
                        form.gc = Gc::G1;
                    }
                    reload = true;
                }
                Field::Group(group) => form.group = group,
                Field::Gc(gc) => form.gc = gc,
                Field::Memory(memory) => form.memory = memory,
            }
            if reload {
                form.auto = true;
                form.loader_version = self
                    .versions
                    .of(form.loader, &form.mc)
                    .and_then(|list| list.first().cloned())
                    .unwrap_or_default();
            }
        }
        if reload {
            if refit {
                self.fit_version();
            }
            return self.load_versions();
        }
        Task::none()
    }

    pub(super) fn on_avatar_picked(
        &mut self,
        result: Result<Option<PathBuf>, String>,
    ) -> Task<Message> {
        match result {
            Ok(Some(path)) => return load_picture(path),
            Ok(None) => {}
            Err(error) => self.notify(error),
        }
        Task::none()
    }

    pub(super) fn on_avatar_loaded(&mut self, result: Result<Vec<u8>, String>) {
        match result {
            Ok(bytes) => {
                if let Some(Modal::Build(form)) = &mut self.modal {
                    let handle = image::Handle::from_bytes(bytes.clone());
                    form.avatar = Avatar::New(bytes, handle);
                }
            }
            Err(error) => self.notify(error),
        }
    }

    pub(super) fn save_group(&mut self) {
        if let Some(Modal::Group(name)) = &self.modal {
            let name = name.trim().to_string();
            if !name.is_empty() && !self.library.groups.contains(&name) {
                self.library.groups.push(name);
                self.save();
            }
            self.modal = None;
        }
    }
}
