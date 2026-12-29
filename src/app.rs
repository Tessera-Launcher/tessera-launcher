use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::Color;
use iced::futures::channel::oneshot;
use iced::keyboard::{self, Key, key::Named};
use iced::task;
use iced::theme::{Palette, palette::Extended};
use iced::widget::image;
use iced::{Element, Point, Size, Subscription, Task, Theme, window};
use iced::{event, mouse};
use lighty_launcher::auth::UserProfile;
use lighty_launcher::prelude::AppState;

use crate::anim::{Anim, Animations};
use crate::backend::account::{self, AuthStep};
use crate::backend::game::{self, GameEvent};
use crate::backend::modrinth::{self, Hit};
use crate::backend::ping::{self, Status};
use crate::backend::system::Memory;
use crate::backend::{
    self, avatar, crash, dialog, export, files, icons, java, mrpack, storage, versions,
};
use crate::message::{Field, Message, Page, Section, Tab};
use crate::model::{Activity, Build, Gc, InstalledMod, Kind, Library, Loader, Server, java_major};
use crate::tabs::{self, TabDrag};
use crate::{shape, ui};

pub const SOURCES: [&str; 2] = ["Modrinth", "CurseForge"];

pub const CATEGORIES: [(&str, Option<&str>); 7] = [
    ("Все категории", None),
    ("Оптимизация", Some("optimization")),
    ("Технологии", Some("technology")),
    ("Утилиты", Some("utility")),
    ("Библиотеки", Some("library")),
    ("Приключения", Some("adventure")),
    ("Декорации", Some("decoration")),
];

pub const SORTS: [(&str, &str); 3] = [
    ("По популярности", "downloads"),
    ("По дате обновления", "updated"),
    ("По релевантности", "relevance"),
];

pub const INSTALLED_SORTS: [&str; 2] = ["По популярности", "По названию"];

pub const TAGS: [(&str, &str); 19] = [
    ("adventure", "Приключения"),
    ("cursed", "Проклятое"),
    ("decoration", "Декорации"),
    ("economy", "Экономика"),
    ("equipment", "Снаряжение"),
    ("food", "Еда"),
    ("game-mechanics", "Механики"),
    ("library", "Библиотеки"),
    ("magic", "Магия"),
    ("management", "Управление"),
    ("minigame", "Мини-игры"),
    ("mobs", "Мобы"),
    ("optimization", "Оптимизация"),
    ("social", "Общение"),
    ("storage", "Хранение"),
    ("technology", "Технологии"),
    ("transportation", "Транспорт"),
    ("utility", "Утилиты"),
    ("worldgen", "Генерация мира"),
];

#[derive(Debug, Default)]
pub struct Filters {
    pub include: BTreeSet<&'static str>,
    pub exclude: BTreeSet<&'static str>,
    pub client: bool,
    pub server: bool,
}

impl Filters {
    pub fn is_empty(&self) -> bool {
        self.include.is_empty() && self.exclude.is_empty() && !self.client && !self.server
    }

    fn include(&mut self, tag: &'static str) {
        self.exclude.remove(tag);
        if !self.include.remove(tag) {
            self.include.insert(tag);
        }
    }

    fn exclude(&mut self, tag: &'static str) {
        self.include.remove(tag);
        if !self.exclude.remove(tag) {
            self.exclude.insert(tag);
        }
    }
}

const RESOURCE_TAGS: [(&str, &str); 10] = [
    ("combat", "Бой"),
    ("cursed", "Проклятое"),
    ("decoration", "Декорации"),
    ("modded", "Для модов"),
    ("realistic", "Реализм"),
    ("simplistic", "Простые"),
    ("themed", "Тематические"),
    ("tweaks", "Правки"),
    ("utility", "Утилиты"),
    ("vanilla-like", "Как ванилла"),
];

const SHADER_TAGS: [(&str, &str); 5] = [
    ("cartoon", "Мультяшные"),
    ("fantasy", "Фэнтези"),
    ("realistic", "Реализм"),
    ("semi-realistic", "Полуреализм"),
    ("vanilla-like", "Как ванилла"),
];

const PACK_TAGS: [(&str, &str); 10] = [
    ("adventure", "Приключения"),
    ("challenging", "Сложные"),
    ("combat", "Бой"),
    ("kitchen-sink", "Всё и сразу"),
    ("lightweight", "Лёгкие"),
    ("magic", "Магия"),
    ("multiplayer", "Мультиплеер"),
    ("optimization", "Оптимизация"),
    ("quests", "Квесты"),
    ("technology", "Технологии"),
];

pub fn tags(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Mod | Kind::DataPack => &TAGS,
        Kind::ResourcePack => &RESOURCE_TAGS,
        Kind::Shader => &SHADER_TAGS,
        Kind::Modpack => &PACK_TAGS,
    }
}

const LOG_LIMIT: usize = 500;

fn load_avatar(path: std::path::PathBuf) -> Task<Message> {
    Task::perform(avatar::load(path), Message::AvatarLoaded)
}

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
            Some("Введите название")
        } else if self.id.is_some() {
            None
        } else if !plain(&self.mc) {
            Some("Укажите версию Minecraft")
        } else if self.loader != Loader::Vanilla && !plain(&self.loader_version) {
            Some("Укажите версию загрузчика")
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
    cancel: Option<oneshot::Sender<()>>,
    download: Option<task::Handle>,
    watch: crash::Watch,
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

pub struct Tessera {
    pub library: Library,
    pub page: Page,
    pub current: Option<u64>,
    pub tab: Tab,

    pub section: Section,
    pub search: String,
    pub source: &'static str,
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
    after_login: Option<(u64, Option<String>)>,

    pub run: Option<Run>,
    pub logs: HashMap<u64, VecDeque<String>>,

    pub window_full: bool,
    window_position: Option<Point>,
    window: Option<window::Id>,
}

static OFFSET: std::sync::OnceLock<time::UtcOffset> = std::sync::OnceLock::new();

pub fn set_offset(offset: time::UtcOffset) {
    let _ = OFFSET.set(offset);
}

pub fn clock(time: u64) -> String {
    let offset = OFFSET.get().copied().unwrap_or(time::UtcOffset::UTC);
    time::OffsetDateTime::from_unix_timestamp(time as i64).map_or_else(
        |_| String::new(),
        |moment| {
            let local = moment.to_offset(offset);
            format!("{:02}:{:02}", local.hour(), local.minute())
        },
    )
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Tessera {
    pub fn new() -> (Self, Task<Message>) {
        let (library, warning) = storage::load();
        let current = library.tabs().first().map(|b| b.id);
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
            source: SOURCES[0],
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
            after_login: None,
            run: None,
            logs: HashMap::new(),
            window_full: false,
            window_position: None,
            window: None,
        };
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
        tasks.push(Task::run(account::restore(client_id), |step| {
            Message::Auth(0, step)
        }));
        tasks.push(app.load_icons());
        tasks.push(app.load_avatar());
        tasks.push(Task::perform(java::scan(), Message::JavaScanned));
        (app, Task::batch(tasks))
    }

    pub fn theme(&self) -> Theme {
        Theme::custom_with_fn("Tessera", Palette::DARK, |palette| {
            let mut extended = Extended::generate(palette);
            extended.background.weak.color = Color::TRANSPARENT;
            extended.background.strongest.color = crate::theme::LINE_STRONG;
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
            window::Event::FileDropped(path) => Some(Message::FileDropped(path)),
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
        Subscription::batch([window_events, escape, tick, frames, release, drag])
    }

    fn sync_window(id: window::Id) -> Task<Message> {
        window::is_maximized(id).then(move |maximized| {
            window::mode(id).map(move |mode| {
                Message::WindowState(id, maximized || mode == window::Mode::Fullscreen)
            })
        })
    }

    pub fn radius(&self) -> f32 {
        if cfg!(windows) || self.window_full {
            0.0
        } else {
            ui::RADIUS
        }
    }

    fn fit_window(id: window::Id) -> Task<Message> {
        window::position(id)
            .map(Message::WindowPosition)
            .chain(window::monitor_size(id).map(move |size| Message::MonitorSize(id, size)))
    }

    pub fn build(&self, id: u64) -> Option<&Build> {
        self.library.builds.iter().find(|b| b.id == id)
    }

    pub fn active(&self) -> Option<&Build> {
        self.current.and_then(|id| self.build(id))
    }

    fn build_mut(&mut self, id: u64) -> Option<&mut Build> {
        self.library.builds.iter_mut().find(|b| b.id == id)
    }

    pub fn client_id(&self) -> String {
        account::resolve_client_id()
    }

    pub fn is_running(&self, build: u64) -> bool {
        self.run.as_ref().is_some_and(|r| r.request.build == build)
    }

    pub fn is_installing(&self, build: u64) -> bool {
        self.installing.iter().any(|(id, _, _)| *id == build)
    }

    fn notify(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.toast = Some((text.clone(), 40));
        self.notifications.push(text);
        if !self.notifications_open {
            self.unread += 1;
        }
    }

    fn save(&mut self) {
        self.library.sync_tabs();
        if let Err(error) = storage::save(&self.library) {
            self.notify(format!("Не удалось сохранить настройки: {error}"));
        }
    }

    fn record(&mut self, text: &str, subject: impl Into<String>, warn: bool) {
        let subject = subject.into();
        let list = &mut self.library.activity;
        if warn && list.iter().any(|a| a.warn && a.subject == subject) {
            return;
        }
        list.push(Activity {
            time: now(),
            text: text.into(),
            subject,
            warn,
        });
        let extra = list.len().saturating_sub(8);
        list.drain(..extra);
        self.save();
    }

    fn log(&mut self, build: u64, line: impl Into<String>) {
        let lines = self.logs.entry(build).or_default();
        lines.push_back(line.into().replace('\t', "    "));
        while lines.len() > LOG_LIMIT {
            lines.pop_front();
        }
    }

    fn item(&self, build: u64, kind: Kind, slug: &str) -> Option<&InstalledMod> {
        self.build(build)?
            .mods
            .iter()
            .find(|m| m.kind == kind && m.slug == slug)
    }

    fn tab_order_widths(&self) -> Vec<(u64, f32)> {
        self.library
            .tabs()
            .iter()
            .map(|b| {
                (
                    b.id,
                    self.tab_widths.get(&b.id).copied().unwrap_or_default(),
                )
            })
            .collect()
    }

    fn start_drag(&self, id: u64) -> Option<TabDrag> {
        let tabs = self.tab_order_widths();
        let left = tabs::left_of(&tabs, id)?;
        Some(TabDrag {
            id,
            start: left,
            left,
            origin: None,
            moved: false,
        })
    }

    fn drag_tab(&mut self, x: f32) {
        let widths = self.tab_order_widths();
        let Some(drag) = &mut self.tab_drag else {
            return;
        };
        let origin = *drag.origin.get_or_insert(x);
        if !drag.moved && (x - origin).abs() < tabs::THRESHOLD {
            return;
        }
        drag.moved = true;
        let (left, index) = tabs::place(&widths, drag.id, drag.start + x - origin);
        drag.left = left;
        let id = drag.id;
        let order = &mut self.library.tab_order;
        if let Some(from) = order.iter().position(|v| *v == id) {
            order.remove(from);
            order.insert(index.min(order.len()), id);
        }
    }

    pub fn tab_offset(&self, id: u64) -> f32 {
        self.tab_drag
            .as_ref()
            .filter(|drag| drag.id == id && drag.moved)
            .and_then(|drag| {
                let slot = tabs::left_of(&self.tab_order_widths(), id)?;
                Some(drag.left - slot)
            })
            .unwrap_or_default()
    }

    fn start_export(&mut self) -> Task<Message> {
        let Some(Modal::Export {
            build,
            path,
            settings,
            worlds,
        }) = &self.modal
        else {
            return Task::none();
        };
        if self.exporting || path.trim().is_empty() {
            return Task::none();
        }
        let id = *build;
        let Some(found) = self.build(id) else {
            return Task::none();
        };
        if self.is_running(id) || self.is_installing(id) {
            self.notify("Сначала дождитесь окончания игры или установки");
            return Task::none();
        }
        if found
            .mods
            .iter()
            .any(|m| m.enabled && m.file.is_none() && !files::is_local(&m.slug))
        {
            self.notify("Часть модов ещё не скачана. Скачайте их и повторите экспорт");
            return Task::none();
        }
        let mut target = std::path::PathBuf::from(path.trim().trim_matches('"'));
        if !target
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mrpack"))
        {
            target.as_mut_os_string().push(".mrpack");
        }
        if !target.is_absolute() {
            self.notify("Укажите полный путь к файлу");
            return Task::none();
        }
        let request = export::Request {
            instance: files::instance_dir(id),
            target: target.clone(),
            name: found.name.clone(),
            mc: found.mc.clone(),
            loader: found.loader,
            loader_version: found.loader_version.clone(),
            settings: *settings,
            worlds: *worlds,
        };
        self.exporting = true;
        let shown = target.to_string_lossy().into_owned();
        Task::perform(export::export(request), move |result| {
            Message::Exported(shown.clone(), result)
        })
    }

    fn open_tab(&mut self, id: u64) -> Task<Message> {
        let Some(build) = self.build_mut(id) else {
            return Task::none();
        };
        build.tab = true;
        self.page = Page::Build;
        if self.current == Some(id) {
            return Task::none();
        }
        self.current = Some(id);
        self.section = Section::Installed;
        self.kind = Kind::Mod;
        self.search.clear();
        self.category = CATEGORIES[0].0;
        self.catalog = Catalog::default();
        self.filters = Filters::default();
        self.save();
        let sync = self.sync_mods(id, true);
        Task::batch([sync, self.check_updates()])
    }

    fn sync_mods(&mut self, id: u64, identify_all: bool) -> Task<Message> {
        if self.is_running(id) || self.is_installing(id) {
            return Task::none();
        }
        Task::batch(Kind::CONTENT.map(|kind| self.sync_kind(id, kind, identify_all)))
    }

    fn sync_kind(&mut self, id: u64, kind: Kind, identify_all: bool) -> Task<Message> {
        let dir = files::content_dir(id, kind);
        let found = match files::scan(&dir, kind.extension()) {
            Ok(found) => found,
            Err(error) => {
                self.notify(format!(
                    "Не удалось прочитать папку {}: {error}",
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

    fn identified(&mut self, id: u64, kind: Kind, found: Vec<(String, InstalledMod)>) {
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

    fn load_versions(&self) -> Task<Message> {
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

    fn fit_version(&mut self) {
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

    pub fn form_error(&self, form: &Form) -> Option<&'static str> {
        if form.id.is_none()
            && form.loader != Loader::Vanilla
            && self
                .versions
                .of(form.loader, &form.mc)
                .is_some_and(Vec::is_empty)
        {
            return Some("Для этой версии Minecraft такого загрузчика нет");
        }
        form.error()
    }

    fn check_updates(&self) -> Task<Message> {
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

    fn ping_servers(&self) -> Task<Message> {
        Task::batch(self.library.servers.iter().map(|server| {
            let address = server.address.clone();
            Task::perform(ping::status(address.clone()), move |online| {
                Message::Pinged(address.clone(), online)
            })
        }))
    }

    fn refresh_catalog(&mut self, delay: bool) -> Task<Message> {
        self.pages = vec![0];
        self.load_catalog(delay)
    }

    fn load_catalog(&mut self, delay: bool) -> Task<Message> {
        if self.section != Section::Catalog && self.page != Page::Packs {
            return Task::none();
        }
        self.search_generation += 1;
        self.catalog.loading = true;
        self.catalog.error = None;
        self.catalog.next = None;
        let generation = self.search_generation;
        let pause = Duration::from_millis(if delay { 400 } else { 0 });
        Task::perform(tokio::time::sleep(pause), move |()| {
            Message::RunSearch(generation)
        })
    }

    fn reset_catalog(&mut self) {
        self.search.clear();
        self.filters = Filters::default();
        self.catalog = Catalog::default();
        self.section = Section::Installed;
        self.search_generation += 1;
    }

    pub fn catalog_kind(&self) -> Kind {
        if self.page == Page::Packs {
            Kind::Modpack
        } else {
            self.kind
        }
    }

    fn install(&mut self, build: u64, wanted: Vec<(Kind, String)>) -> Task<Message> {
        let Some(found) = self.build(build) else {
            return Task::none();
        };
        if found.loader == Loader::Vanilla && wanted.iter().any(|w| w.0.needs_loader()) {
            self.notify("Для модов и шейдеров нужна сборка на Fabric или NeoForge");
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

    fn merge(&mut self, build: u64, downloaded: Vec<InstalledMod>) {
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
            errors.push(format!("Датапаки: {error}"));
        }
        for error in errors {
            self.notify(error);
        }
        self.save();
    }

    fn start_import(&mut self, source: mrpack::Source) -> Task<Message> {
        if self.import.is_some() {
            self.notify("Дождитесь окончания текущего импорта");
            return Task::none();
        }
        self.modal = None;
        self.import = Some("Подготовка…".into());
        Task::run(mrpack::import(source), Message::Import)
    }

    fn finish_import(&mut self, pack: mrpack::Imported) -> Task<Message> {
        let mut id = self.library.next_id();
        while files::instance_dir(id).exists() {
            id += 1;
        }
        if let Err(error) = std::fs::rename(&pack.folder, files::instance_dir(id)) {
            self.notify(format!("Не удалось сохранить сборку: {error}"));
            return Task::none();
        }
        self.library.builds.push(Build {
            id,
            name: pack.name.clone(),
            group: String::new(),
            loader: pack.loader,
            loader_version: pack.loader_version,
            mc: pack.mc,
            memory_gb: self.memory.recommended(),
            gc: Gc::G1,
            tab: true,
            last_launch: None,
            mods: Vec::new(),
            avatar: None,
        });
        self.save();
        self.record("Импортирована сборка", pack.name.clone(), false);
        self.notify(format!("Сборка «{}» готова", pack.name));
        self.tab = Tab::Content;
        self.open_tab(id)
    }

    fn play(&mut self, build: u64, server: Option<String>) -> Task<Message> {
        if self.run.is_some() {
            self.notify("Игра уже запускается или запущена");
            return Task::none();
        }
        if self.account.is_none() {
            self.after_login = Some((build, server));
            self.modal = Some(Modal::Login);
            return Task::none();
        }
        if self.is_installing(build) {
            self.notify("Дождитесь окончания установки модов");
            return Task::none();
        }
        let sync = self.sync_mods(build, false);
        let Some(found) = self.build(build) else {
            return Task::none();
        };
        let mut request = game::Request::new(found, server, self.client_id());
        request.memory_gb = self.memory.clamp(request.memory_gb);
        let missing: Vec<(Kind, String)> = found
            .mods
            .iter()
            .filter(|m| {
                m.kind == Kind::Mod && m.file.is_none() && m.enabled && !files::is_local(&m.slug)
            })
            .map(|m| (m.kind, m.slug.clone()))
            .collect();
        self.run = Some(Run {
            request,
            cancel: None,
            download: None,
            watch: crash::Watch::default(),
            stopping: false,
            pid: None,
            stage: "Подготовка",
            progress: None,
        });
        let next = if missing.is_empty() {
            self.start_game()
        } else {
            let (task, handle) = self.install(build, missing).abortable();
            if let Some(run) = &mut self.run {
                run.stage = "Загрузка модов";
                run.download = Some(handle);
            }
            task
        };
        Task::batch([sync, next])
    }

    fn start_game(&mut self) -> Task<Message> {
        let (Some(run), Some(profile)) = (&self.run, &self.account) else {
            self.run = None;
            return Task::none();
        };
        let id = run.request.build;
        let request = run.request.clone();
        let line = match &request.server {
            Some(address) => format!("[Tessera] Запуск с подключением к {address}"),
            None => "[Tessera] Запуск игры".to_string(),
        };
        let profile = (**profile).clone();
        self.log(id, line);
        let (events, cancel) = game::launch(request, profile);
        if let Some(run) = &mut self.run {
            run.cancel = Some(cancel);
            run.download = None;
        }
        Task::run(events, move |event| Message::Game(id, event))
    }

    fn game_event(&mut self, build: u64, event: GameEvent) {
        match event {
            GameEvent::Stage(stage, progress) => {
                if let Some(run) = &mut self.run
                    && !run.stopping
                {
                    run.stage = stage;
                    run.progress = progress;
                }
            }
            GameEvent::Started(pid) => {
                if let Some(run) = &mut self.run {
                    run.pid = Some(pid);
                    run.stopping = false;
                    run.stage = "Игра запущена";
                    run.progress = None;
                }
                self.log(build, format!("[Tessera] Игра запущена, PID {pid}"));
                if let Some(target) = self.build_mut(build) {
                    target.last_launch = Some(now());
                }
                self.save();
                if let Some(name) = self.build(build).map(|b| b.name.clone()) {
                    self.record("Запуск сборки", name, false);
                }
            }
            GameEvent::Line(line) => {
                if let Some(run) = &mut self.run {
                    run.watch.feed(&line);
                }
                self.log(build, line);
            }
            GameEvent::Exited(code) => {
                let run = self.run.take();
                let shown = code.map_or("неизвестен".into(), |c| c.to_string());
                self.log(
                    build,
                    format!("[Tessera] Игра закрыта, код выхода: {shown}"),
                );
                if let Some(run) = run
                    && !run.stopping
                    && code != Some(0)
                {
                    let reason = run.watch.report(code);
                    self.report_crash(build, "Игра вылетела", reason);
                }
            }
            GameEvent::Failed(error) => {
                self.run = None;
                self.log(build, format!("[Tessera] Ошибка запуска: {error}"));
                self.report_crash(build, "Не удалось запустить игру", error);
            }
            GameEvent::Cancelled => self.cancelled(build),
        }
    }

    fn cancelled(&mut self, build: u64) {
        self.run = None;
        self.log(build, "[Tessera] Запуск отменён");
    }

    fn report_crash(&mut self, build: u64, title: &'static str, reason: String) {
        let Some(name) = self.build(build).map(|b| b.name.clone()) else {
            return;
        };
        self.record(title, name.clone(), false);
        self.notify(format!("{title}: {name}"));
        if self.modal.is_none() {
            self.toast = None;
            self.modal = Some(Modal::Crash {
                build,
                title,
                reason,
            });
        }
    }

    fn stop_game(&mut self) -> Task<Message> {
        let Some(run) = &mut self.run else {
            return Task::none();
        };
        let build = run.request.build;
        if let Some(pid) = run.pid {
            run.stopping = true;
            return Task::perform(game::stop(run.request.clone(), pid), Message::Stopped);
        }
        if let Some(download) = run.download.take() {
            download.abort();
            self.installing.retain(|(id, _, _)| *id != build);
            self.cancelled(build);
        } else if let Some(cancel) = run.cancel.take() {
            run.stopping = true;
            run.stage = "Отмена…";
            run.progress = None;
            let _ = cancel.send(());
        }
        Task::none()
    }

    fn save_build(&mut self) -> Task<Message> {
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
                    self.notify("Пока сборка занята, память и Java не меняются");
                }
                self.save();
                Task::none()
            }
        }
    }

    fn store_avatar(&mut self, id: u64, choice: &Avatar) -> Option<String> {
        match choice {
            Avatar::Keep(name) => name.clone(),
            Avatar::New(bytes, _) => match avatar::store(&files::instance_dir(id), bytes) {
                Ok(name) => Some(name),
                Err(error) => {
                    self.notify(format!("Не удалось сохранить картинку: {error}"));
                    self.build(id).and_then(|b| b.avatar.clone())
                }
            },
        }
    }

    fn delete_build(&mut self) {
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
            self.notify("Сначала дождитесь окончания игры или установки");
            return;
        }
        let dir = files::instance_dir(id);
        if dir.exists()
            && let Err(error) = std::fs::remove_dir_all(&dir)
        {
            self.notify(format!("Не удалось удалить папку сборки: {error}"));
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

    fn sign_in(&mut self) -> Task<Message> {
        let client_id = self.client_id();
        self.auth_generation += 1;
        self.auth = Auth::Connecting;
        let generation = self.auth_generation;
        Task::run(account::sign_in(client_id), move |step| {
            Message::Auth(generation, step)
        })
    }

    fn open_target(&mut self, target: &str) {
        if let Err(error) = backend::open(target) {
            self.notify(format!("Не удалось открыть {target}: {error}"));
        }
    }

    fn close_overlay(&mut self) {
        if self.modal.is_some() {
            if matches!(self.modal, Some(Modal::Login)) {
                self.after_login = None;
            }
            self.modal = None;
        } else {
            self.notifications_open = false;
        }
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
        Task::batch([task, self.load_icons(), self.load_avatar()])
    }

    pub fn avatar(&self) -> Option<&image::Handle> {
        let url = icons::avatar_url(&self.account.as_ref()?.uuid);
        self.icons.get(&url)?.as_ref()
    }

    fn load_avatar(&mut self) -> Task<Message> {
        let Some(profile) = &self.account else {
            return Task::none();
        };
        let url = icons::avatar_url(&profile.uuid);
        if self.icons.contains_key(&url) {
            return Task::none();
        }
        self.icons.insert(url.clone(), None);
        let key = url.clone();
        Task::perform(icons::refresh(url), move |picture| {
            Message::IconLoaded(key.clone(), picture)
        })
    }

    fn load_icons(&mut self) -> Task<Message> {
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

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowReady(id) => {
                self.window = id;
                return id.map_or(Task::none(), |id| {
                    Task::batch([Self::sync_window(id), Self::fit_window(id)])
                });
            }
            Message::WindowPosition(position) => self.window_position = position,
            Message::MonitorSize(id, Some(monitor)) => {
                const MARGIN: f32 = 28.0;
                let scale = crate::UI_SCALE;
                let min = Size::new(
                    crate::MIN_SIZE.width / scale,
                    crate::MIN_SIZE.height / scale,
                );
                let size = Size::new(
                    (monitor.width - 2.0 * MARGIN).max(min.width),
                    (monitor.height - 2.0 * MARGIN).max(min.height),
                );
                let initial = crate::INITIAL_SIZE;
                let monitor_os = Size::new(monitor.width * scale, monitor.height * scale);
                let old_pos = self.window_position.unwrap_or(Point::new(
                    (monitor_os.width - initial.width) / 2.0,
                    (monitor_os.height - initial.height) / 2.0,
                ));
                let center = Point::new(
                    old_pos.x + initial.width / 2.0,
                    old_pos.y + initial.height / 2.0,
                );
                let pos = Point::new(
                    center.x - size.width * scale / 2.0,
                    center.y - size.height * scale / 2.0,
                );
                return Task::batch([window::resize(id, size), window::move_to(id, pos)]);
            }
            Message::MonitorSize(_, None) => {}
            Message::WindowChanged(id) => return Self::sync_window(id),
            Message::WindowState(id, full) => {
                self.window_full = full;
                return window::run(id, move |handle| shape::apply(handle, !full)).discard();
            }
            Message::DragWindow => {
                if let Some(id) = self.window {
                    return window::drag(id);
                }
            }
            Message::ResizeWindow(direction) => {
                if let Some(id) = self.window
                    && !self.window_full
                {
                    return window::drag_resize(id, direction);
                }
            }
            Message::Minimize => {
                if let Some(id) = self.window {
                    return window::minimize(id, true);
                }
            }
            Message::ToggleMaximize => {
                if let Some(id) = self.window {
                    return window::toggle_maximize(id);
                }
            }
            Message::Close => return iced::exit(),
            Message::Escape => self.close_overlay(),
            Message::Tick => {
                if let Some((_, ticks)) = &mut self.toast {
                    *ticks = ticks.saturating_sub(1);
                    if *ticks == 0 {
                        self.toast = None;
                    }
                }
            }

            Message::Open(page) => {
                if page == Page::Packs && self.page != Page::Packs {
                    self.reset_catalog();
                    self.page = page;
                    self.notifications_open = false;
                    return self.refresh_catalog(false);
                }
                if page == Page::Build && self.active().is_none() {
                    self.page = Page::Library;
                } else {
                    self.page = page;
                }
                self.notifications_open = false;
                if matches!(self.modal, Some(Modal::Login)) {
                    self.modal = None;
                    self.after_login = None;
                }
            }
            Message::PressTab(id) => {
                let task = self.open_tab(id);
                self.library.sync_tabs();
                self.tab_drag = self.start_drag(id);
                return task;
            }
            Message::DragTab(x) => self.drag_tab(x),
            Message::DropTab => {
                if self.tab_drag.take().is_some_and(|drag| drag.moved) {
                    for build in &self.library.builds {
                        self.anims.set(Anim::Tab(build.id), false);
                    }
                    self.save();
                }
            }
            Message::TabWidth(id, width) => {
                self.tab_widths.insert(id, width);
            }
            Message::ShowBuild(id) => {
                self.tab = Tab::Overview;
                return self.open_tab(id);
            }
            Message::Hover(key, on) => self.anims.set(key, on),
            Message::Frame => {}
            Message::UpdateAll => {
                let Some(id) = self.current else {
                    return Task::none();
                };
                if self.is_running(id) {
                    self.notify("Нельзя менять моды, пока игра запущена");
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
            }
            Message::CloseTab(id) => {
                let position = self.library.tabs().iter().position(|b| b.id == id);
                self.tab_drag = None;
                if let Some(build) = self.build_mut(id) {
                    build.tab = false;
                }
                self.save();
                if self.current == Some(id) {
                    self.current = None;
                    let tabs = self.library.tabs();
                    let next = position
                        .and_then(|index| tabs.get(index))
                        .or(tabs.last())
                        .map(|b| b.id);
                    match next {
                        Some(next) => {
                            let page = self.page;
                            let task = self.open_tab(next);
                            self.page = page;
                            return task;
                        }
                        None => self.page = Page::Library,
                    }
                }
            }
            Message::BuildTab(tab) => {
                self.tab = tab;
                if tab == Tab::Content
                    && let Some(id) = self.current
                {
                    return self.sync_mods(id, false);
                }
            }
            Message::ToggleServers => {
                self.servers_open = !self.servers_open;
                if self.servers_open {
                    return self.ping_servers();
                }
            }
            Message::GameVersions(result) => match result {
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
            },
            Message::Supported(loader, result) => match result {
                Ok(list) => {
                    self.versions.unsupported.remove(&loader);
                    self.versions.supported.insert(loader, list);
                    self.fit_version();
                    return self.load_versions();
                }
                Err(error) => {
                    self.versions.unsupported.insert(loader, error);
                }
            },
            Message::LoaderVersions(loader, mc, result) => match result {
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
            },
            Message::RetryVersions => {
                self.versions.game_error = None;
                self.versions.errors.clear();
                self.versions.unsupported.clear();
                return self.load_versions();
            }
            Message::JavaScanned(found) => self.java = found,
            Message::Identified(build, kind, found) => self.identified(build, kind, found),
            Message::IconUrls(build, found) => {
                if let Some(build) = self.build_mut(build) {
                    for item in &mut build.mods {
                        if let Some((_, url)) = found.iter().find(|f| f.0 == item.slug) {
                            item.icon_url = Some(url.clone());
                        }
                    }
                    self.save();
                }
            }
            Message::IconLoaded(url, picture) => {
                let handle = picture.map(|p| image::Handle::from_rgba(p.width, p.height, p.rgba));
                self.icons.insert(url, handle);
            }
            Message::Pinged(address, online) => {
                self.online.insert(address, online);
            }
            Message::ToggleNotifications => {
                self.notifications_open = !self.notifications_open;
                self.unread = 0;
                self.toast = None;
            }

            Message::Section(section) => {
                self.section = section;
                self.search.clear();
                return self.refresh_catalog(false);
            }
            Message::Search(text) => {
                self.search = text;
                return self.refresh_catalog(true);
            }
            Message::Source(source) => self.source = source,
            Message::Category(category) => self.category = category,
            Message::IncludeCategory(tag) => {
                self.filters.include(tag);
                return self.refresh_catalog(true);
            }
            Message::ExcludeCategory(tag) => {
                self.filters.exclude(tag);
                return self.refresh_catalog(true);
            }
            Message::ToggleClient => {
                self.filters.client = !self.filters.client;
                return self.refresh_catalog(true);
            }
            Message::ToggleServer => {
                self.filters.server = !self.filters.server;
                return self.refresh_catalog(true);
            }
            Message::ResetFilters => {
                self.filters = Filters::default();
                return self.refresh_catalog(false);
            }
            Message::NextPage => {
                if let Some(next) = self.catalog.next {
                    self.pages.push(next);
                    return Task::batch([self.load_catalog(false), ui::scroll_to_top()]);
                }
            }
            Message::PreviousPage => {
                if self.pages.len() > 1 {
                    self.pages.pop();
                    return Task::batch([self.load_catalog(false), ui::scroll_to_top()]);
                }
            }
            Message::SortInstalled(sort) => self.installed_sort = sort,
            Message::Sort(sort) => {
                self.sort = sort;
                return self.refresh_catalog(false);
            }
            Message::RunSearch(generation) => {
                if generation != self.search_generation {
                    return Task::none();
                }
                let build = self.active();
                if build.is_none() && self.page != Page::Packs {
                    return Task::none();
                }
                let query = modrinth::Search {
                    text: self.search.trim().to_string(),
                    kind: self.catalog_kind(),
                    loader: build.map_or(Loader::Vanilla, |b| b.loader),
                    mc: build.map_or_else(String::new, |b| b.mc.clone()),
                    include: self.filters.include.iter().copied().collect(),
                    exclude: self.filters.exclude.iter().copied().collect(),
                    client: self.filters.client,
                    server: self.filters.server,
                    offset: self.pages.last().copied().unwrap_or_default(),
                    index: SORTS
                        .iter()
                        .find(|s| s.0 == self.sort)
                        .map_or("downloads", |s| s.1),
                };
                return Task::perform(modrinth::search(query), move |result| {
                    Message::SearchDone(generation, result)
                });
            }
            Message::SearchDone(generation, result) => {
                if generation == self.search_generation {
                    self.catalog.loading = false;
                    match result {
                        Ok(found) => {
                            self.catalog.hits = found.hits;
                            self.catalog.next = found.next;
                        }
                        Err(error) => self.catalog.error = Some(error),
                    }
                }
            }
            Message::Install(kind, slug) => {
                if let Some(id) = self.current {
                    if self.is_running(id) {
                        self.notify("Нельзя менять моды, пока игра запущена");
                    } else {
                        return self.install(id, vec![(kind, slug)]);
                    }
                }
            }
            Message::Installed(build, requested, result) => {
                for (kind, slug) in &requested {
                    self.installing.remove(&(build, *kind, slug.clone()));
                }
                let launching = self
                    .run
                    .as_ref()
                    .is_some_and(|r| r.request.build == build && r.stage == "Загрузка модов");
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
                        self.notify(format!("Не удалось установить. {error}"));
                    }
                }
            }
            Message::UpdatesFound(build, found) => {
                for (kind, slug, version) in found {
                    let name = self.item(build, kind, &slug).map(|m| m.name.clone());
                    if let Some(name) = name {
                        self.record("Доступно обновление", name, true);
                    }
                    self.updates.insert((build, kind, slug), version);
                }
            }
            Message::ToggleMod(kind, slug) => {
                let Some(id) = self.current else {
                    return Task::none();
                };
                if self.is_running(id) {
                    self.notify("Нельзя менять моды, пока игра запущена");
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
                    Some(error) => self.notify(format!("Не удалось переключить: {error}")),
                    None => self.save(),
                }
            }
            Message::DeleteMod(kind, slug) => {
                let Some(id) = self.current else {
                    return Task::none();
                };
                if self.is_running(id) || self.is_installing(id) {
                    self.notify("Нельзя удалять во время игры или установки");
                    return Task::none();
                }
                let Some(item) = self.item(id, kind, &slug).cloned() else {
                    return Task::none();
                };
                if let Some(file) = &item.file
                    && let Err(error) = files::remove_content(id, kind, file)
                {
                    self.notify(format!("Не удалось удалить {file}: {error}"));
                    return Task::none();
                }
                if let Some(build) = self.build_mut(id) {
                    build.mods.retain(|m| m.kind != kind || m.slug != slug);
                }
                self.save();
                self.record("Удалён", item.name, false);
            }
            Message::ContentKind(kind) => {
                self.kind = kind;
                self.category = CATEGORIES[0].0;
                self.filters = Filters::default();
                self.catalog = Catalog::default();
                return self.refresh_catalog(false);
            }

            Message::OpenImport => self.modal = Some(Modal::Import(String::new())),
            Message::ImportPath(path) => {
                if let Some(Modal::Import(value)) = &mut self.modal {
                    *value = path;
                }
            }
            Message::PickPack => {
                return Task::perform(dialog::pick_mrpack(), Message::PackPicked);
            }
            Message::PackPicked(result) => match result {
                Ok(Some(path)) => return self.start_import(mrpack::Source::File(path)),
                Ok(None) => {}
                Err(error) => self.notify(error),
            },
            Message::ImportFile => {
                if let Some(Modal::Import(path)) = &self.modal {
                    let path = std::path::PathBuf::from(path.trim().trim_matches('"'));
                    if path.is_file() {
                        return self.start_import(mrpack::Source::File(path));
                    }
                    self.notify("Файл не найден");
                }
            }
            Message::FileDropped(path)
                if matches!(self.modal, Some(Modal::Build(_))) && avatar::is_picture(&path) =>
            {
                return load_avatar(path);
            }
            Message::FileDropped(path) => {
                let pack = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("mrpack"));
                if pack {
                    return self.start_import(mrpack::Source::File(path));
                }
                self.notify("Перетаскивать можно только файлы .mrpack");
            }
            Message::InstallPack(slug) => {
                return self.start_import(mrpack::Source::Project(slug));
            }
            Message::Import(event) => match event {
                mrpack::ImportEvent::Progress(text) => self.import = Some(text),
                mrpack::ImportEvent::Done(result) => {
                    self.import = None;
                    match result {
                        Ok(pack) => return self.finish_import(pack),
                        Err(error) => self.notify(format!("Импорт не удался. {error}")),
                    }
                }
            },

            Message::Group(group) => self.group = group,
            Message::LibrarySearch(text) => self.library_search = text,
            Message::NewGroup => self.modal = Some(Modal::Group(String::new())),
            Message::GroupName(name) => {
                if let Some(Modal::Group(value)) = &mut self.modal {
                    *value = name.chars().take(24).collect();
                }
            }
            Message::SaveGroup => {
                if let Some(Modal::Group(name)) = &self.modal {
                    let name = name.trim().to_string();
                    if !name.is_empty() && !self.library.groups.contains(&name) {
                        self.library.groups.push(name);
                        self.save();
                    }
                    self.modal = None;
                }
            }

            Message::NewBuild => {
                self.modal = Some(Modal::Build(Form {
                    id: None,
                    avatar: Avatar::Keep(None),
                    name: "Новая сборка".into(),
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
                return self.load_versions();
            }
            Message::EditBuild(id) => {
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
            Message::Form(field) => {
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
            }
            Message::SaveBuild => return self.save_build(),
            Message::PickAvatar => {
                return Task::perform(dialog::pick_picture(), Message::AvatarPicked);
            }
            Message::AvatarPicked(result) => match result {
                Ok(Some(path)) => return load_avatar(path),
                Ok(None) => {}
                Err(error) => self.notify(error),
            },
            Message::AvatarLoaded(result) => match result {
                Ok(bytes) => {
                    if let Some(Modal::Build(form)) = &mut self.modal {
                        let handle = image::Handle::from_bytes(bytes.clone());
                        form.avatar = Avatar::New(bytes, handle);
                    }
                }
                Err(error) => self.notify(error),
            },
            Message::RemoveAvatar => {
                if let Some(Modal::Build(form)) = &mut self.modal {
                    form.avatar = Avatar::Keep(None);
                }
            }
            Message::DeleteBuild => self.delete_build(),
            Message::CloseModal => self.close_overlay(),

            Message::NewServer => {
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
            Message::ServerAddress(text) => {
                if let Some(Modal::Server { address, .. }) = &mut self.modal {
                    *address = text.trim().to_string();
                }
            }
            Message::ServerBuild(name) => {
                let found = self.library.builds.iter().find(|b| b.name == name);
                if let (Some(found), Some(Modal::Server { build, .. })) = (found, &mut self.modal) {
                    *build = found.id;
                }
            }
            Message::SaveServer => {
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
            }
            Message::RemoveServer(address) => {
                self.library.servers.retain(|s| s.address != address);
                self.save();
            }

            Message::Play(build) => return self.play(build, None),
            Message::Join(address) => {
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
            }
            Message::Stop => return self.stop_game(),
            Message::OpenExport(build) => {
                if let Some(found) = self.build(build) {
                    let path = export::default_target(&backend::downloads_dir(), &found.name);
                    self.modal = Some(Modal::Export {
                        build,
                        path: path.to_string_lossy().into_owned(),
                        settings: true,
                        worlds: false,
                    });
                }
            }
            Message::ExportPath(text) => {
                if let Some(Modal::Export { path, .. }) = &mut self.modal {
                    *path = text;
                }
            }
            Message::ExportSettings(on) => {
                if let Some(Modal::Export { settings, .. }) = &mut self.modal {
                    *settings = on;
                }
            }
            Message::ExportWorlds(on) => {
                if let Some(Modal::Export { worlds, .. }) = &mut self.modal {
                    *worlds = on;
                }
            }
            Message::PickExport => {
                if let Some(Modal::Export { path, .. }) = &self.modal {
                    return Task::perform(dialog::save_mrpack(path.into()), Message::ExportPicked);
                }
            }
            Message::ExportPicked(result) => match result {
                Ok(Some(mut chosen)) => {
                    if !chosen
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("mrpack"))
                    {
                        chosen.as_mut_os_string().push(".mrpack");
                    }
                    if let Some(Modal::Export { path, .. }) = &mut self.modal {
                        *path = chosen.to_string_lossy().into_owned();
                    }
                }
                Ok(None) => {}
                Err(error) => self.notify(error),
            },
            Message::Export => return self.start_export(),
            Message::Exported(path, result) => {
                self.exporting = false;
                match result {
                    Ok(summary) => {
                        if matches!(self.modal, Some(Modal::Export { .. })) {
                            self.modal = None;
                        }
                        let file = std::path::Path::new(&path)
                            .file_name()
                            .map_or(path.clone(), |n| n.to_string_lossy().into_owned());
                        self.record("Экспорт сборки", file, false);
                        self.notify(format!(
                            "Сборка сохранена: {path}\nПо ссылкам с Modrinth: {}, файлов внутри: {}",
                            summary.linked, summary.bundled
                        ));
                    }
                    Err(error) => self.notify(format!("Экспорт не удался. {error}")),
                }
            }
            Message::ShowLogs(id) => {
                self.modal = None;
                self.tab = Tab::Logs;
                return self.open_tab(id);
            }
            Message::Stopped(result) => {
                if let Err(error) = result {
                    self.notify(format!("Не удалось остановить игру: {error}"));
                }
            }
            Message::Game(build, event) => {
                let started = matches!(event, GameEvent::Started(_));
                self.game_event(build, event);
                if started {
                    return Task::perform(java::scan(), Message::JavaScanned);
                }
            }

            Message::Account => {
                if self.account.is_some() {
                    self.page = Page::Settings;
                } else {
                    self.modal = Some(Modal::Login);
                }
            }
            Message::SignIn => return self.sign_in(),
            Message::SignOut => {
                account::forget();
                self.account = None;
                self.auth = Auth::Idle;
                self.auth_generation += 1;
            }
            Message::Auth(generation, step) => {
                if generation != self.auth_generation {
                    return Task::none();
                }
                match step {
                    AuthStep::Code { code, url } => self.auth = Auth::Code { code, url },
                    AuthStep::Done(profile) => {
                        self.auth = Auth::Idle;
                        self.account = Some(profile);
                        if matches!(self.modal, Some(Modal::Login)) {
                            self.modal = None;
                        }
                        if let Some((build, server)) = self.after_login.take() {
                            return self.play(build, server);
                        }
                    }
                    AuthStep::Failed(error) => {
                        let reason = account::explain(&error);
                        self.auth = Auth::Error(reason.clone());
                        self.notify(format!("Вход не выполнен. {reason}"));
                    }
                }
            }
            Message::Copy(text) => return iced::clipboard::write(text),
            Message::Browse(url) => {
                if url.starts_with("https://") {
                    self.open_target(&url);
                }
            }
            Message::OpenFolder(id) => {
                let dir = files::instance_dir(id);
                match std::fs::create_dir_all(&dir) {
                    Ok(()) => self.open_target(&dir.to_string_lossy()),
                    Err(error) => self.notify(format!("Не удалось создать папку: {error}")),
                }
            }
            Message::OpenDataFolder => {
                self.open_target(&AppState::data_dir().to_string_lossy());
            }
        }
        Task::none()
    }
}
