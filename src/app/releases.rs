use iced::Task;

use super::{Modal, Tessera};
use crate::backend::versions;
use crate::message::Message;
use crate::model::{Gc, Loader, java_major};

impl Tessera {
    pub(super) fn load_versions(&self) -> Task<Message> {
        let Some(Modal::Build(form)) = &self.modal else {
            return Task::none();
        };
        let mut tasks = Vec::new();
        if self.versions.game.is_empty() {
            tasks.push(Task::perform(versions::minecraft(), Message::GameVersions));
        }
        let (loader, mc) = (form.loader, form.mc.clone());
        if loader != Loader::Vanilla
            && !self.versions.game.is_empty()
            && !self.versions.supported.contains_key(&loader)
        {
            let releases = self.versions.game.clone();
            tasks.push(Task::perform(
                versions::supported(loader, releases),
                move |found| Message::Supported(loader, found),
            ));
        }
        let complete = self.versions.game.is_empty() || self.versions.game.contains(&mc);
        if loader != Loader::Vanilla
            && complete
            && mc.split('.').count() >= 2
            && !mc.ends_with('.')
            && self.versions.of(loader, &mc).is_none()
        {
            let key = mc.clone();
            tasks.push(Task::perform(versions::loader(loader, mc), move |found| {
                Message::LoaderVersions(loader, key.clone(), found)
            }));
        }
        Task::batch(tasks)
    }

    pub(super) fn fit_version(&mut self) {
        let Some(Modal::Build(form)) = &mut self.modal else {
            return;
        };
        let games = self.versions.games(form.loader);
        let Some(newest) = games.first() else {
            return;
        };
        let replace =
            (form.latest && &form.mc != newest) || (form.auto && !games.contains(&form.mc));
        if !replace {
            return;
        }
        form.mc.clone_from(newest);
        if java_major(&form.mc) < 17 {
            form.gc = Gc::G1;
        }
        form.loader_version = self
            .versions
            .of(form.loader, &form.mc)
            .and_then(|list| list.first().cloned())
            .unwrap_or_default();
    }

    pub(super) fn on_game_versions(
        &mut self,
        result: Result<Vec<String>, String>,
    ) -> Task<Message> {
        match result {
            Ok(list) => {
                self.versions.game = list;
                self.versions.game_error = None;
                if let Some(Modal::Build(form)) = &mut self.modal
                    && form.latest
                    && let Some(newest) = self.versions.game.first()
                {
                    form.mc.clone_from(newest);
                }
                self.fit_version();
                return self.load_versions();
            }
            Err(error) => self.versions.game_error = Some(error),
        }
        Task::none()
    }

    pub(super) fn on_supported(
        &mut self,
        loader: Loader,
        result: Result<Vec<String>, String>,
    ) -> Task<Message> {
        match result {
            Ok(list) => {
                self.versions.unsupported.remove(&loader);
                self.versions.supported.insert(loader, list);
                self.fit_version();
                return self.load_versions();
            }
            Err(error) => {
                self.versions.unsupported.insert(loader, error);
            }
        }
        Task::none()
    }

    pub(super) fn on_loader_versions(
        &mut self,
        loader: Loader,
        mc: String,
        result: Result<Vec<String>, String>,
    ) {
        match result {
            Ok(list) => {
                if let Some(Modal::Build(form)) = &mut self.modal
                    && form.auto
                    && form.loader == loader
                    && form.mc == mc
                    && let Some(first) = list.first()
                {
                    form.loader_version.clone_from(first);
                }
                self.versions.errors.remove(&(loader, mc.clone()));
                self.versions.loaders.insert((loader, mc), list);
            }
            Err(error) => {
                self.versions.errors.insert((loader, mc), error);
            }
        }
    }

    pub(super) fn retry_versions(&mut self) -> Task<Message> {
        self.versions.game_error = None;
        self.versions.errors.clear();
        self.versions.unsupported.clear();
        self.load_versions()
    }
}
