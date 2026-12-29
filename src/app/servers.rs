use iced::Task;

use super::{Modal, Tessera};
use crate::backend::ping;
use crate::message::Message;
use crate::model::Server;

impl Tessera {
    pub(super) fn ping_servers(&self) -> Task<Message> {
        Task::batch(self.library.servers.iter().map(|server| {
            let address = server.address.clone();
            Task::perform(ping::status(address.clone()), move |online| {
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
            None => self.notify("Сначала создайте сборку"),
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
