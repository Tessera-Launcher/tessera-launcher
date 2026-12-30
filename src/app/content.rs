use std::collections::HashMap;

use iced::Task;

use super::Tessera;
use crate::backend::{files, folders, modrinth};
use crate::message::Message;
use crate::model::{InstalledMod, Kind, Loader};

impl Tessera {
    pub fn is_installing(&self, build: u64) -> bool {
        self.installing.iter().any(|(id, _, _)| *id == build)
    }

    pub(super) fn item(&self, build: u64, kind: Kind, slug: &str) -> Option<&InstalledMod> {
        self.build(build)?
            .mods
            .iter()
            .find(|m| m.kind == kind && m.slug == slug)
    }

    pub(super) fn sync_mods(&mut self, id: u64, identify_all: bool) -> Task<Message> {
        if self.is_running(id) || self.is_installing(id) {
            return Task::none();
        }
        Task::batch(Kind::CONTENT.map(|kind| self.sync_kind(id, kind, identify_all)))
    }

    pub(super) fn sync_kind(&mut self, id: u64, kind: Kind, identify_all: bool) -> Task<Message> {
        if self.moving || !folders::builds_available() {
            return Task::none();
        }
        let dir = files::content_dir(id, kind);
        let found = match files::scan(&dir, kind.extension()) {
            Ok(found) => found,
            Err(error) => {
                self.notify(trf!(
                    "Не удалось прочитать папку {}: {error}",
                    "Couldn't read the {} folder: {error}",
                    kind.folder()
                ));
                return Task::none();
            }
        };
        let Some(build) = self.build_mut(id) else {
            return Task::none();
        };
        let before = build.mods.len();
        let mut changed = false;
        build.mods.retain_mut(|item| {
            if item.kind != kind {
                return true;
            }
            let Some(file) = &item.file else {
                return true;
            };
            match found.iter().find(|f| &f.0 == file) {
                Some((_, enabled)) => {
                    changed |= item.enabled != *enabled;
                    item.enabled = *enabled;
                    true
                }
                None => {
                    changed = true;
                    item.file = None;
                    !files::is_local(&item.slug)
                }
            }
        });
        changed |= before != build.mods.len();

        let mut unknown = Vec::new();
        for (name, enabled) in found {
            if let Some(item) = build
                .mods
                .iter()
                .find(|m| m.kind == kind && m.file.as_ref() == Some(&name))
            {
                if identify_all && files::is_local(&item.slug) {
                    unknown.push(name);
                }
                continue;
            }
            let size = std::fs::metadata(dir.join(&name))
                .or_else(|_| std::fs::metadata(dir.join(format!("{name}.disabled"))))
                .map_or(0, |m| m.len());
            build.mods.push(InstalledMod {
                kind,
                icon_url: None,
                slug: format!("{}{name}", files::LOCAL),
                name: name.trim_end_matches(kind.extension()).to_string(),
                author: String::new(),
                description: "Добавлен в папку вручную.".into(),
                version: String::new(),
                size,
                downloads: 0,
                categories: Vec::new(),
                file: Some(name.clone()),
                enabled,
            });
            unknown.push(name);
            changed = true;
        }
        if changed {
            self.save();
        }
        if unknown.is_empty() {
            return Task::none();
        }
        Task::perform(modrinth::identify(kind, dir, unknown), move |found| {
            Message::Identified(id, kind, found)
        })
    }

    pub(super) fn identified(&mut self, id: u64, kind: Kind, found: Vec<(String, InstalledMod)>) {
        if self.is_running(id) || self.is_installing(id) {
            return;
        }
        let Some(build) = self.build_mut(id) else {
            return;
        };
        let position = |mods: &[InstalledMod], slug: &str| {
            mods.iter().position(|m| m.kind == kind && m.slug == slug)
        };
        for (name, mut item) in found {
            let local = format!("{}{name}", files::LOCAL);
            let Some(at) = position(&build.mods, &local) else {
                continue;
            };
            item.enabled = build.mods[at].enabled;
            match position(&build.mods, &item.slug) {
                Some(same) if build.mods[same].file.is_none() => {
                    item.author.clone_from(&build.mods[same].author);
                    build.mods[same] = item;
                    build.mods.remove(at);
                }
                Some(_) => {}
                None => build.mods[at] = item,
            }
        }
        self.save();
    }

    pub(super) fn check_updates(&self) -> Task<Message> {
        let Some(build) = self.active() else {
            return Task::none();
        };
        let installed: Vec<(Kind, String, String)> = build
            .mods
            .iter()
            .filter(|m| m.file.is_some())
            .map(|m| (m.kind, m.slug.clone(), m.version.clone()))
            .collect();
        if installed.is_empty() {
            return Task::none();
        }
        let id = build.id;
        Task::perform(
            modrinth::updates(installed, build.loader, build.mc.clone()),
            move |found| Message::UpdatesFound(id, found),
        )
    }

    pub(super) fn install(&mut self, build: u64, wanted: Vec<(Kind, String)>) -> Task<Message> {
        let Some(found) = self.build(build) else {
            return Task::none();
        };
        if found.loader == Loader::Vanilla && wanted.iter().any(|w| w.0.needs_loader()) {
            self.notify(tr!(
                "Для модов и шейдеров нужна сборка на Fabric или NeoForge",
                "Mods and shaders need a Fabric or NeoForge build"
            ));
            return Task::none();
        }
        let present = found
            .mods
            .iter()
            .filter(|m| m.file.is_some())
            .map(|m| (m.kind, m.slug.clone()))
            .collect();
        let (loader, mc) = (found.loader, found.mc.clone());
        for (kind, slug) in &wanted {
            self.installing.insert((build, *kind, slug.clone()));
        }
        let requested = wanted.clone();
        Task::perform(
            modrinth::install(wanted, present, loader, mc, files::instance_dir(build)),
            move |result| Message::Installed(build, requested.clone(), result),
        )
    }

    pub(super) fn merge(&mut self, build: u64, downloaded: Vec<InstalledMod>) {
        let authors: HashMap<String, String> = self
            .catalog
            .hits
            .iter()
            .map(|h| (h.slug.clone(), h.author.clone()))
            .collect();
        let mut errors = Vec::new();
        for mut item in downloaded {
            if let Some(author) = authors.get(&item.slug) {
                item.author.clone_from(author);
            }
            let kind = item.kind;
            self.updates.remove(&(build, kind, item.slug.clone()));
            let Some(target) = self.build_mut(build) else {
                return;
            };
            target
                .mods
                .retain(|m| m.kind != kind || !files::is_local(&m.slug) || m.file != item.file);
            let slug = item.slug.clone();
            match target
                .mods
                .iter_mut()
                .find(|m| m.kind == kind && m.slug == item.slug)
            {
                Some(old) => {
                    if let Some(file) = &old.file
                        && Some(file) != item.file.as_ref()
                        && let Err(error) = files::remove_content(build, kind, file)
                    {
                        errors.push(format!("{file}: {error}"));
                    }
                    item.enabled = old.enabled;
                    if item.author.is_empty() {
                        item.author.clone_from(&old.author);
                    }
                    *old = item;
                }
                None => target.mods.push(item),
            }
            if let Some(saved) = target
                .mods
                .iter()
                .find(|m| m.kind == kind && m.slug == slug)
                && !saved.enabled
                && let Some(file) = &saved.file
                && let Err(error) =
                    files::set_enabled(&files::content_dir(build, kind), file, false)
            {
                errors.push(format!("{file}: {error}"));
            }
        }
        if let Err(error) = files::apply_datapacks(build) {
            errors.push(trf!("Датапаки: {error}", "Datapacks: {error}"));
        }
        for error in errors {
            self.notify(error);
        }
        self.save();
    }

    pub(super) fn on_icon_urls(&mut self, build: u64, found: Vec<(String, String)>) {
        if let Some(build) = self.build_mut(build) {
            for item in &mut build.mods {
                if let Some((_, url)) = found.iter().find(|f| f.0 == item.slug) {
                    item.icon_url = Some(url.clone());
                }
            }
            self.save();
        }
    }

    pub(super) fn on_update_all(&mut self) -> Task<Message> {
        let Some(id) = self.current else {
            return Task::none();
        };
        if self.is_running(id) {
            self.notify(tr!(
                "Нельзя менять моды, пока игра запущена",
                "Mods can't be changed while the game is running"
            ));
            return Task::none();
        }
        let wanted: Vec<(Kind, String)> = self
            .updates
            .keys()
            .filter(|key| key.0 == id && !self.installing.contains(*key))
            .map(|key| (key.1, key.2.clone()))
            .collect();
        if !wanted.is_empty() {
            return self.install(id, wanted);
        }
        Task::none()
    }

    pub(super) fn on_install(&mut self, kind: Kind, slug: String) -> Task<Message> {
        if let Some(id) = self.current {
            if self.is_running(id) {
                self.notify(tr!(
                    "Нельзя менять моды, пока игра запущена",
                    "Mods can't be changed while the game is running"
                ));
            } else {
                return self.install(id, vec![(kind, slug)]);
            }
        }
        Task::none()
    }

    pub(super) fn on_installed(
        &mut self,
        build: u64,
        requested: Vec<(Kind, String)>,
        result: Result<Vec<InstalledMod>, String>,
    ) -> Task<Message> {
        for (kind, slug) in &requested {
            self.installing.remove(&(build, *kind, slug.clone()));
        }
        let launching = self.run.as_ref().is_some_and(|r| {
            r.request.build == build && r.stage == tr!("Загрузка модов", "Downloading mods")
        });
        match result {
            Ok(mods) => {
                let added: Vec<String> = mods
                    .iter()
                    .map(|m| format!("{} {}", m.name, m.version))
                    .collect();
                self.merge(build, mods);
                for item in added {
                    self.record("Установлен", item, false);
                }
                if launching {
                    return self.start_game();
                }
            }
            Err(error) => {
                if launching {
                    self.run = None;
                }
                self.notify(trf!(
                    "Не удалось установить. {error}",
                    "Installation failed. {error}"
                ));
            }
        }
        Task::none()
    }

    pub(super) fn on_updates_found(&mut self, build: u64, found: Vec<(Kind, String, String)>) {
        for (kind, slug, version) in found {
            let name = self.item(build, kind, &slug).map(|m| m.name.clone());
            if let Some(name) = name {
                self.record("Доступно обновление", name, true);
            }
            self.updates.insert((build, kind, slug), version);
        }
    }

    pub(super) fn on_toggle_mod(&mut self, kind: Kind, slug: String) -> Task<Message> {
        let Some(id) = self.current else {
            return Task::none();
        };
        if self.is_running(id) {
            self.notify(tr!(
                "Нельзя менять моды, пока игра запущена",
                "Mods can't be changed while the game is running"
            ));
            return Task::none();
        }
        let mut failure = None;
        if let Some(item) = self
            .build_mut(id)
            .and_then(|b| b.mods.iter_mut().find(|m| m.kind == kind && m.slug == slug))
        {
            let enabled = !item.enabled;
            let moved = item.file.as_ref().map_or(Ok(()), |file| {
                files::set_enabled(&files::content_dir(id, kind), file, enabled)
            });
            match moved.and_then(|()| files::apply_datapacks(id)) {
                Ok(()) => item.enabled = enabled,
                Err(error) => failure = Some(error),
            }
        }
        match failure {
            Some(error) => self.notify(trf!(
                "Не удалось переключить: {error}",
                "Couldn't toggle: {error}"
            )),
            None => self.save(),
        }
        Task::none()
    }

    pub(super) fn on_delete_mod(&mut self, kind: Kind, slug: String) -> Task<Message> {
        let Some(id) = self.current else {
            return Task::none();
        };
        if self.is_running(id) || self.is_installing(id) {
            self.notify(tr!(
                "Нельзя удалять во время игры или установки",
                "Can't delete while playing or installing"
            ));
            return Task::none();
        }
        let Some(item) = self.item(id, kind, &slug).cloned() else {
            return Task::none();
        };
        if let Some(file) = &item.file
            && let Err(error) = files::remove_content(id, kind, file)
        {
            self.notify(trf!(
                "Не удалось удалить {file}: {error}",
                "Couldn't delete {file}: {error}"
            ));
            return Task::none();
        }
        if let Some(build) = self.build_mut(id) {
            build.mods.retain(|m| m.kind != kind || m.slug != slug);
        }
        self.save();
        self.record("Удалён", item.name, false);
        Task::none()
    }
}
