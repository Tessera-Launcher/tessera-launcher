mod account;
mod build;
mod common;
mod crash;
mod library;
mod transfer;

use iced::Element;

use self::account::login;
use self::build::build;
use self::crash::crash;
use self::library::{group, server};
use self::transfer::{export, import};
use crate::app::{Modal, Tessera};
use crate::message::Message;

const WIDTH: f32 = 460.0;

pub fn view<'a>(app: &'a Tessera, modal: &'a Modal) -> Element<'a, Message> {
    match modal {
        Modal::Build(form) => build(app, form),
        Modal::Group(name) => group(name),
        Modal::Server { address, build } => server(app, address, *build),
        Modal::Login => login(app),
        Modal::Import(path) => import(path),
        Modal::Export {
            path,
            settings,
            worlds,
            ..
        } => export(app, path, *settings, *worlds),
        Modal::Crash {
            build,
            title,
            reason,
        } => crash(app, *build, title, reason),
    }
}
