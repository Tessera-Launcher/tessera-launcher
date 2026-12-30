use std::time::Duration;

use iced::Task;
use iced::widget::image;

use super::{Modal, Tessera};
use crate::backend::{icons, ping};
use crate::message::Message;
use crate::model::Server;

impl Tessera {
    pub(super) fn ping_servers(&self) -> Task<Message> {
        let seconds = self.library.prefs.ping_timeout.max(1);
        let timeout = Duration::from_secs(seconds.into());
        Task::batch(self.library.servers.iter().map(|server| {
            let address = server.address.clone();
            let target = address.clone();
            let request = async move {
                let reply = ping::status(target.clone(), timeout).await;
                let status = reply.as_ref().map(|r| r.status);
                let favicon = reply.and_then(|r| r.favicon);
                (status, icons::server(&target, favicon).await)
            };
            Task::perform(request, move |(status, picture)| {
                Message::Pinged(address.clone(), status, picture)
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

    pub(super) fn on_pinged(
        &mut self,
        address: String,
        status: Option<ping::Status>,
        picture: Option<icons::Picture>,
    ) {
        self.online.insert(address.clone(), status);
        let Some(picture) = picture else {
            return;
        };
        let same = matches!(
            self.server_icons.get(&address),
            Some(image::Handle::Rgba { pixels, .. }) if pixels[..] == picture.rgba[..]
        );
        if !same {
            let handle = image::Handle::from_rgba(picture.width, picture.height, picture.rgba);
            self.server_icons.insert(address, handle);
        }
    }
}
