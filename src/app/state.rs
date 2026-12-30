use std::collections::HashMap;

use iced::futures::channel::oneshot;
use iced::task;
use iced::widget::image;

use crate::backend::modrinth::Hit;
use crate::backend::{crash, game};
use crate::model::{Gc, Loader};

#[derive(Debug, Clone)]
pub struct Form {
    pub id: Option<u64>,
    pub avatar: Avatar,
    pub name: String,
    pub loader: Loader,
    pub loader_version: String,
    pub mc: String,
    pub group: String,
    pub gc: Gc,
    pub memory: u8,
    pub confirm_delete: bool,
    pub auto: bool,
    pub latest: bool,
}

#[derive(Debug, Clone)]
pub enum Avatar {
    Keep(Option<String>),
    New(Vec<u8>, image::Handle),
}

impl Form {
    pub fn error(&self) -> Option<&'static str> {
        let plain = |v: &str| {
            !v.is_empty()
                && v.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-+_".contains(c))
        };
        if self.name.trim().is_empty() {
            Some(tr!("Введите название", "Enter a name"))
        } else if self.id.is_some() {
            None
        } else if !plain(&self.mc) {
            Some(tr!(
                "Укажите версию Minecraft",
                "Choose a Minecraft version"
            ))
        } else if self.loader != Loader::Vanilla && !plain(&self.loader_version) {
            Some(tr!("Укажите версию загрузчика", "Choose a loader version"))
        } else {
            None
        }
    }
}

pub enum Modal {
    Build(Form),
    Group(String),
    Server {
        address: String,
        build: u64,
    },
    Login,
    Import(String),
    Export {
        build: u64,
        path: String,
        settings: bool,
        worlds: bool,
    },
    Crash {
        build: u64,
        title: &'static str,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Auth {
    Idle,
    Connecting,
    Code { code: String, url: String },
    Error(String),
}

pub struct Run {
    pub request: game::Request,
    pub(super) cancel: Option<oneshot::Sender<()>>,
    pub(super) download: Option<task::Handle>,
    pub(super) watch: crash::Watch,
    pub stopping: bool,
    pub pid: Option<u32>,
    pub stage: &'static str,
    pub progress: Option<f32>,
}

#[derive(Default)]
pub struct Versions {
    pub game: Vec<String>,
    pub loaders: HashMap<(Loader, String), Vec<String>>,
    pub game_error: Option<String>,
    pub supported: HashMap<Loader, Vec<String>>,
    pub unsupported: HashMap<Loader, String>,
    pub errors: HashMap<(Loader, String), String>,
}

impl Versions {
    pub fn of(&self, loader: Loader, mc: &str) -> Option<&Vec<String>> {
        self.loaders.get(&(loader, mc.to_string()))
    }

    pub fn games(&self, loader: Loader) -> &[String] {
        match loader {
            Loader::Vanilla => &self.game,
            _ => self.supported.get(&loader).map_or(&[], Vec::as_slice),
        }
    }
}

#[derive(Default)]
pub struct Catalog {
    pub hits: Vec<Hit>,
    pub loading: bool,
    pub error: Option<String>,
    pub next: Option<u32>,
}
