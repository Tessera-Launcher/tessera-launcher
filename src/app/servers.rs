use std::time::Duration;

use iced::Task;

use super::{Modal, Tessera};
use crate::backend::ping;
use crate::message::Message;
use crate::model::Server;

impl Tessera {
    pub(super) fn ping_servers(&self) -> Task<Message> {
        let seconds = self.library.prefs.ping_timeout.max(1);
        let timeout = Duration::from_secs(seconds.into());
        Task::batch(self.library.servers.iter().map(|server| {
            let address = server.address.clone();
            Task::perform(ping::status(address.clone(), timeout), move |online| {
                Message::Pinged(address.clone(), online)
            })
        }))
    }

    pub(super) fn on_new_server(&mut self) {
        match self.current.or(self.library.builds.first().map(|b| b.id)) {
            Some(build) => {
                self.modal = Some(Modal::Server {
                    address: String::new(),
                    build,
                });
            }
            None => self.notify(tr!("Сначала создайте сборку", "Create a build first")),
        }
    }

    pub(super) fn on_server_build(&mut self, name: String) {
        let found = self.library.builds.iter().find(|b| b.name == name);
        if let (Some(found), Some(Modal::Server { build, .. })) = (found, &mut self.modal) {
            *build = found.id;
        }
    }

    pub(super) fn save_server(&mut self) -> Task<Message> {
        if let Some(Modal::Server { address, build }) = &self.modal
            && !address.is_empty()
            && !address.starts_with('-')
        {
            let server = Server {
                address: address.clone(),
                pinned: true,
                build: *build,
            };
            self.library.servers.retain(|s| s.address != server.address);
            self.library.servers.push(server);
            self.modal = None;
            self.save();
            return self.ping_servers();
        }
        Task::none()
    }

    pub(super) fn remove_server(&mut self, address: String) {
        self.library.servers.retain(|s| s.address != address);
        self.save();
    }

    pub(super) fn toggle_pin(&mut self, address: String) {
        if let Some(server) = self
            .library
            .servers
            .iter_mut()
            .find(|s| s.address == address)
        {
            server.pinned = !server.pinned;
            self.save();
        }
    }

    pub(super) fn join(&mut self, address: String) -> Task<Message> {
        let found = self
            .library
            .servers
            .iter()
            .find(|s| s.address == address)
            .map(|s| s.build);
        if let Some(build) = found {
            let open = self.open_tab(build);
            return Task::batch([open, self.play(build, Some(address))]);
        }
        Task::none()
    }
}
