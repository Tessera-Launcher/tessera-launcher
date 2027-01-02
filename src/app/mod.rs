mod builds;
mod catalog;
mod content;
mod diagnostics;
mod dropping;
mod exporting;
mod folders;
mod handler;
mod importing;
mod journal;
mod launch;
mod navigation;
mod options;
mod prefs;
mod releases;
mod servers;
mod session;
mod state;
mod time;
mod windowing;

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::theme::Palette;
use iced::theme::palette::Extended;
use iced::widget::image;
use iced::{Color, Element, Point, Subscription, Task, Theme, event, keyboard, mouse, window};
use lighty_launcher::auth::UserProfile;

use crate::anim::{Anim, Animations};
use crate::backend::ping::Status;
use crate::backend::system::Memory;
use crate::backend::{account, java, storage, versions};
use crate::message::{Menu, Message, Page, Section, Tab};
use crate::model::{Kind, Library, WindowMemory};
use crate::tabs::TabDrag;
use crate::ui;

pub use options::{CATEGORIES, Filters, INSTALLED_SORTS, SORTS, tags};
pub use state::{Auth, Avatar, Catalog, Form, Modal, Run, Versions};
pub use time::{clock, now, set_offset};

pub struct Tessera {
    pub library: Library,
    pub page: Page,
    pub current: Option<u64>,
    pub tab: Tab,

    pub section: Section,
    pub search: String,
    pub category: &'static str,
    pub sort: &'static str,
    pub installed_sort: &'static str,
    pub tab_drag: Option<TabDrag>,
    pub exporting: bool,
    pub tab_widths: HashMap<u64, f32>,
    pub catalog: Catalog,
    pub filters: Filters,
    pub kind: Kind,
    pub import: Option<String>,
    pub pages: Vec<u32>,
    search_generation: u64,
    pub installing: HashSet<(u64, Kind, String)>,
    pub updates: HashMap<(u64, Kind, String), String>,

    pub group: Option<String>,
    pub library_search: String,

    pub servers_open: bool,
    pub online: HashMap<String, Option<Status>>,
    pub server_icons: HashMap<String, image::Handle>,
    pub menu: Option<Menu>,
    pub versions: Versions,
    pub java: java::Installed,
    pub icons: HashMap<String, Option<image::Handle>>,
    asked_icons: HashSet<String>,
    pub memory: Memory,
    pub anims: Animations,

    pub notifications: Vec<String>,
    pub unread: usize,
    pub notifications_open: bool,
    pub toast: Option<(String, u32)>,

    pub modal: Option<Modal>,
    pub account: Option<Box<UserProfile>>,
    pub auth: Auth,
    auth_generation: u64,
    auth_target: Option<String>,
    pub moving: bool,
    pub hovering_file: bool,
    after_login: Option<(u64, Option<String>)>,

    pub run: Option<Run>,
    pub logs: HashMap<u64, VecDeque<String>>,

    pub window_full: bool,
    window_position: Option<Point>,
    restored: Option<WindowMemory>,
    window: Option<window::Id>,
}

impl Tessera {
    pub fn new() -> (Self, Task<Message>) {
        let (library, warning) = storage::load();
        let current = library.start_build();
        let restored = library.window;
        crate::backend::folders::set(library.folders.clone());
        let active_account = library.active_account.clone();
        crate::i18n::apply(library.prefs.language);
        let client_id = account::resolve_client_id();

        let mut app = Self {
            page: if current.is_some() {
                Page::Build
            } else {
                Page::Library
            },
            library,
            current,
            tab: Tab::Overview,
            section: Section::Installed,
            search: String::new(),
            category: CATEGORIES[0].0,
            sort: SORTS[0].0,
            installed_sort: INSTALLED_SORTS[0],
            tab_drag: None,
            exporting: false,
            tab_widths: HashMap::new(),
            catalog: Catalog::default(),
            filters: Filters::default(),
            kind: Kind::Mod,
            import: None,
            pages: vec![0],
            search_generation: 0,
            installing: HashSet::new(),
            updates: HashMap::new(),
            group: None,
            library_search: String::new(),
            servers_open: false,
            online: HashMap::new(),
            server_icons: HashMap::new(),
            menu: None,
            versions: Versions::default(),
            java: java::Installed::default(),
            icons: HashMap::new(),
            asked_icons: HashSet::new(),
            memory: Memory::detect(),
            anims: Animations::default(),
            notifications: Vec::new(),
            unread: 0,
            notifications_open: false,
            toast: None,
            modal: None,
            account: None,
            auth: Auth::Idle,
            auth_generation: 0,
            auth_target: active_account.clone(),
            moving: false,
            hovering_file: false,
            after_login: None,
            run: None,
            logs: HashMap::new(),
            window_full: false,
            restored,
            window_position: None,
            window: None,
        };
        crate::backend::diagnostics::set_level(app.library.prefs.log_level);
        app.hide_secrets();
        tracing::info!("Tessera {} started", env!("CARGO_PKG_VERSION"));
        if let Some(warning) = warning {
            app.notify(warning);
        }

        let mut tasks = vec![
            window::latest().map(Message::WindowReady),
            app.check_updates(),
            app.ping_servers(),
            Task::perform(versions::minecraft(), Message::GameVersions),
        ];
        if let Some(id) = current {
            tasks.push(app.sync_mods(id, true));
        }
        tasks.push(Task::run(
            account::restore(client_id, active_account),
            |step| Message::Auth(0, step),
        ));
        tasks.push(app.load_icons());
        tasks.push(app.load_avatars());
        tasks.push(Task::perform(java::scan(), Message::JavaScanned));
        (app, Task::batch(tasks))
    }

    pub fn theme(&self) -> Theme {
        Theme::custom_with_fn("Tessera", Palette::DARK, |palette| {
            let mut extended = Extended::generate(palette);
            extended.background.weak.color = Color::TRANSPARENT;
            extended.background.strongest.color = crate::theme::BORDER_HOVER;
            extended
        })
    }

    pub fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let window_events = window::events().filter_map(|(id, event)| match event {
            window::Event::Opened { .. } | window::Event::Resized(_) => {
                Some(Message::WindowChanged(id))
            }
            window::Event::CloseRequested => Some(Message::Close),
            window::Event::FileDropped(path) => Some(Message::FileDropped(path)),
            window::Event::FileHovered(_) => Some(Message::FileHover(true)),
            window::Event::FilesHoveredLeft => Some(Message::FileHover(false)),
            window::Event::Unfocused => Some(Message::DropTab),
            _ => None,
        });
        let escape = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            } => Some(Message::Escape),
            _ => None,
        });
        let tick = if self.toast.is_some() {
            iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick)
        } else {
            Subscription::none()
        };
        let frames = if self.anims.is_running() {
            window::frames().map(|_| Message::Frame)
        } else {
            Subscription::none()
        };
        let release = event::listen_with(|event, _, _| match event {
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                Some(Message::DropTab)
            }
            _ => None,
        });
        let drag = if self.tab_drag.is_some() {
            event::listen_with(|event, _, _| match event {
                iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    Some(Message::DragTab(position.x))
                }
                _ => None,
            })
        } else {
            Subscription::none()
        };
        let every = self.library.prefs.ping_every;
        let pings = if every > 0 && !self.library.servers.is_empty() {
            iced::time::every(Duration::from_secs(every.into())).map(|_| Message::PingDue)
        } else {
            Subscription::none()
        };
        Subscription::batch([window_events, escape, tick, frames, release, drag, pings])
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let had_modal = self.modal.is_some();
        let had_drawer = self.servers_open;
        let toast = self.toast.as_ref().map(|t| t.0.clone());
        let toggled = match &message {
            Message::ToggleMod(kind, slug) => self.current.and_then(|id| {
                let item = self.item(id, *kind, slug)?;
                Some((id, *kind, slug.clone(), item.enabled))
            }),
            _ => None,
        };

        let was_packs = self.page == Page::Packs;
        let task = self.handle(message);
        self.library.sync_tabs();
        if was_packs && self.page != Page::Packs {
            self.reset_catalog();
        }

        if !had_modal && self.modal.is_some() {
            self.anims.appear(Anim::Modal);
        }
        if had_drawer != self.servers_open {
            self.anims.set(Anim::Drawer, self.servers_open);
        }
        if self.toast.is_some() && toast != self.toast.as_ref().map(|t| t.0.clone()) {
            self.anims.appear(Anim::Toast);
        }
        if let Some((id, kind, slug, before)) = toggled {
            let after = self.item(id, kind, &slug).map(|m| m.enabled);
            if after == Some(!before) {
                self.anims.set(Anim::Switch(id, slug), !before);
            }
        }
        Task::batch([task, self.load_icons(), self.load_avatars()])
    }
}
