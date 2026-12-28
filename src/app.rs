//! Состояние приложения и реакция на события.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Point, Size, Subscription, Task, Theme, window};
use lighty_launcher::auth::UserProfile;
use lighty_launcher::prelude::AppState;

use crate::anim::{Anim, Animations};
use crate::backend::account::{self, AuthStep};
use crate::backend::game::{self, GameEvent};
use crate::backend::modrinth::{self, Hit};
use crate::backend::ping::{self, Status};
use crate::backend::system::Memory;
use crate::backend::{self, files, storage, versions};
use crate::message::{Field, Message, Page, Section, Tab};
use crate::model::{Activity, Build, Gc, InstalledMod, Library, Loader, Server, java_major};
use crate::ui;

pub const ALL_SOURCES: &str = "Источник: Все";
pub const SOURCES: [&str; 3] = [ALL_SOURCES, "Modrinth", "CurseForge"];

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
    ("По названию", "relevance"),
];

const LOG_LIMIT: usize = 500;

/// Форма окна «Настройки сборки».
#[derive(Debug, Clone)]
pub struct Form {
    /// `None` — создаётся новая сборка.
    pub id: Option<u64>,
    pub name: String,
    pub loader: Loader,
    pub loader_version: String,
    pub mc: String,
    pub group: String,
    pub gc: Gc,
    pub memory: u8,
    pub confirm_delete: bool,
    /// Версию загрузчика подставили сами: список может её уточнить.
    pub auto: bool,
}

impl Form {
    pub fn error(&self) -> Option<&'static str> {
        // Эти значения попадают в адреса запросов и имена файлов.
        let plain = |v: &str| {
            !v.is_empty()
                && v.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-+_".contains(c))
        };
        if self.name.trim().is_empty() {
            Some("Введите название")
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
    Server { address: String, build: u64 },
    Login,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Auth {
    Idle,
    Connecting,
    Code { code: String, url: String },
    Error(String),
}

/// Идущий запуск или работающая игра.
pub struct Run {
    pub request: game::Request,
    pub pid: Option<u32>,
    pub stage: &'static str,
    pub progress: Option<f32>,
}

/// Списки версий, полученные из сети.
#[derive(Default)]
pub struct Versions {
    pub game: Vec<String>,
    /// Пустой список значит, что для этой версии игры загрузчика нет.
    pub loaders: HashMap<(Loader, String), Vec<String>>,
}

impl Versions {
    pub fn of(&self, loader: Loader, mc: &str) -> Option<&Vec<String>> {
        self.loaders.get(&(loader, mc.to_string()))
    }
}

#[derive(Default)]
pub struct Catalog {
    pub hits: Vec<Hit>,
    pub loading: bool,
    pub error: Option<String>,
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
    pub catalog: Catalog,
    search_generation: u64,
    pub installing: HashSet<(u64, String)>,
    pub updates: HashMap<(u64, String), String>,

    pub group: Option<String>,
    pub library_search: String,

    pub servers_open: bool,
    /// Доступность серверов по последней проверке.
    pub online: HashMap<String, Option<Status>>,
    pub versions: Versions,
    /// Память компьютера: от неё зависят пределы для сборок.
    pub memory: Memory,
    pub anims: Animations,

    /// Уведомления, новые в конце.
    pub notifications: Vec<String>,
    pub unread: usize,
    pub notifications_open: bool,
    /// Всплывающая подсказка и сколько тиков её показывать.
    pub toast: Option<(String, u32)>,

    pub modal: Option<Modal>,
    pub account: Option<Box<UserProfile>>,
    pub auth: Auth,
    auth_generation: u64,
    /// Что запустить сразу после входа.
    after_login: Option<(u64, Option<String>)>,

    pub run: Option<Run>,
    pub logs: HashMap<u64, VecDeque<String>>,

    /// Развёрнуто во весь экран или в полноэкранном режиме.
    pub window_full: bool,
    window_maximized: bool,
    window_mode: window::Mode,
    /// Менять размер можно только в обычном режиме окна.
    window_resizable: bool,
    window_position: Option<Point>,
    window: Option<window::Id>,
}

static OFFSET: std::sync::OnceLock<time::UtcOffset> = std::sync::OnceLock::new();

pub fn set_offset(offset: time::UtcOffset) {
    let _ = OFFSET.set(offset);
}

/// Местное время «ЧЧ:ММ».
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
        let current = library.builds.iter().find(|b| b.tab).map(|b| b.id);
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
            source: ALL_SOURCES,
            category: CATEGORIES[0].0,
            sort: SORTS[0].0,
            catalog: Catalog::default(),
            search_generation: 0,
            installing: HashSet::new(),
            updates: HashMap::new(),
            group: None,
            library_search: String::new(),
            servers_open: false,
            online: HashMap::new(),
            versions: Versions::default(),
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
            window_maximized: false,
            window_mode: window::Mode::Windowed,
            window_resizable: true,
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
        (app, Task::batch(tasks))
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let window_events = window::events().filter_map(|(id, event)| match event {
            window::Event::Opened { .. } | window::Event::Resized(_) => {
                Some(Message::WindowChanged(id))
            }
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
        Subscription::batch([window_events, escape, tick, frames])
    }

    /// Узнаёт текущее состояние окна: развёрнуто ли оно и полноэкранно ли.
    fn sync_window(id: window::Id) -> Task<Message> {
        Task::batch([
            window::is_maximized(id).map(move |maximized| Message::WindowMaximized(id, maximized)),
            window::mode(id).map(move |mode| Message::WindowMode(id, mode)),
        ])
    }

    /// Сначала position, затем size монитора: по ним выравниваем отступы.
    fn fit_window(id: window::Id) -> Task<Message> {
        window::position(id)
            .map(Message::WindowPosition)
            .chain(window::monitor_size(id).map(move |size| Message::MonitorSize(id, size)))
    }

    /// В полноэкранном/развёрнутом режиме окно не меняет размер.
    fn apply_window_mode(&mut self, id: window::Id) -> Task<Message> {
        if self.window_resizable == self.window_full {
            self.window_resizable = !self.window_full;
            return window::set_resizable(id, !self.window_full);
        }
        Task::none()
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
        self.installing.iter().any(|(id, _)| *id == build)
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
        if let Err(error) = storage::save(&self.library) {
            self.notify(format!("Не удалось сохранить настройки: {error}"));
        }
    }

    /// Запись в «Недавних действиях».
    fn record(&mut self, text: &str, subject: impl Into<String>, warn: bool) {
        let subject = subject.into();
        let list = &mut self.library.activity;
        // Повторная проверка обновлений не должна забивать список.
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
        lines.push_back(line.into());
        while lines.len() > LOG_LIMIT {
            lines.pop_front();
        }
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
        self.search.clear();
        self.category = CATEGORIES[0].0;
        self.catalog = Catalog::default();
        self.save();
        let sync = self.sync_mods(id, true);
        Task::batch([sync, self.check_updates()])
    }

    /// Приводит список модов в соответствие с папкой mods: пользователь мог
    /// добавить, удалить или переименовать jar вручную.
    /// `identify_all` — заново поискать на Modrinth и старые незнакомые файлы.
    fn sync_mods(&mut self, id: u64, identify_all: bool) -> Task<Message> {
        // Во время установки файлы ещё не записаны в список.
        if self.is_running(id) || self.is_installing(id) {
            return Task::none();
        }
        let dir = files::mods_dir(id);
        let found = match files::scan(&dir) {
            Ok(found) => found,
            Err(error) => {
                self.notify(format!("Не удалось прочитать папку модов: {error}"));
                return Task::none();
            }
        };
        let Some(build) = self.build_mut(id) else {
            return Task::none();
        };
        let before = build.mods.len();
        let mut changed = false;
        build.mods.retain_mut(|item| {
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
                    // Незнакомый файл скачать неоткуда.
                    !files::is_local(&item.slug)
                }
            }
        });
        changed |= before != build.mods.len();

        let mut unknown = Vec::new();
        for (name, enabled) in found {
            if let Some(item) = build.mods.iter().find(|m| m.file.as_ref() == Some(&name)) {
                if identify_all && files::is_local(&item.slug) {
                    unknown.push(name);
                }
                continue;
            }
            let size = std::fs::metadata(dir.join(&name))
                .or_else(|_| std::fs::metadata(dir.join(format!("{name}.disabled"))))
                .map_or(0, |m| m.len());
            build.mods.push(InstalledMod {
                slug: format!("{}{name}", files::LOCAL),
                name: name.trim_end_matches(".jar").to_string(),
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
        Task::perform(modrinth::identify(dir, unknown), move |found| {
            Message::Identified(id, found)
        })
    }

    /// Заменяет незнакомые файлы найденными на Modrinth проектами.
    fn identified(&mut self, id: u64, found: Vec<(String, InstalledMod)>) {
        if self.is_running(id) || self.is_installing(id) {
            return;
        }
        let Some(build) = self.build_mut(id) else {
            return;
        };
        for (name, mut item) in found {
            let local = format!("{}{name}", files::LOCAL);
            let Some(at) = build.mods.iter().position(|m| m.slug == local) else {
                continue;
            };
            item.enabled = build.mods[at].enabled;
            match build.mods.iter().position(|m| m.slug == item.slug) {
                // Мод уже был в списке, но ждал скачивания.
                Some(same) if build.mods[same].file.is_none() => {
                    item.author.clone_from(&build.mods[same].author);
                    build.mods[same] = item;
                    build.mods.remove(at);
                }
                // Вторая копия того же мода: оставляем видимой как файл.
                Some(_) => {}
                None => build.mods[at] = item,
            }
        }
        self.save();
        self.anims.appear(Anim::Page);
    }

    /// Список версий загрузчика для формы, если его ещё не спрашивали.
    fn load_versions(&self) -> Task<Message> {
        let Some(Modal::Build(form)) = &self.modal else {
            return Task::none();
        };
        let mut tasks = Vec::new();
        if self.versions.game.is_empty() {
            tasks.push(Task::perform(versions::minecraft(), Message::GameVersions));
        }
        let (loader, mc) = (form.loader, form.mc.clone());
        // При ручном вводе не спрашиваем по каждой набранной букве.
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

    pub fn form_error(&self, form: &Form) -> Option<&'static str> {
        if form.loader != Loader::Vanilla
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
        let installed: Vec<(String, String)> = build
            .mods
            .iter()
            .filter(|m| m.file.is_some())
            .map(|m| (m.slug.clone(), m.version.clone()))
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

    /// Запрашивает каталог заново, при наборе текста — с паузой.
    fn refresh_catalog(&mut self, delay: bool) -> Task<Message> {
        if self.section != Section::Catalog {
            return Task::none();
        }
        self.search_generation += 1;
        self.catalog.loading = true;
        self.catalog.error = None;
        let generation = self.search_generation;
        let pause = Duration::from_millis(if delay { 400 } else { 0 });
        Task::perform(tokio::time::sleep(pause), move |()| {
            Message::RunSearch(generation)
        })
    }

    fn install(&mut self, build: u64, wanted: Vec<String>) -> Task<Message> {
        let Some(found) = self.build(build) else {
            return Task::none();
        };
        let present = found
            .mods
            .iter()
            .filter(|m| m.file.is_some())
            .map(|m| m.slug.clone())
            .collect();
        let (loader, mc) = (found.loader, found.mc.clone());
        for slug in &wanted {
            self.installing.insert((build, slug.clone()));
        }
        let requested = wanted.clone();
        Task::perform(
            modrinth::install(wanted, present, loader, mc, files::mods_dir(build)),
            move |result| Message::Installed(build, requested.clone(), result),
        )
    }

    /// Записывает скачанные моды в сборку, убирая старые jar после обновления.
    fn merge(&mut self, build: u64, downloaded: Vec<InstalledMod>) {
        let dir = files::mods_dir(build);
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
            self.updates.remove(&(build, item.slug.clone()));
            let Some(target) = self.build_mut(build) else {
                return;
            };
            // Тот же файл мог значиться как добавленный вручную.
            target
                .mods
                .retain(|m| !files::is_local(&m.slug) || m.file != item.file);
            let slug = item.slug.clone();
            match target.mods.iter_mut().find(|m| m.slug == item.slug) {
                Some(old) => {
                    if let Some(file) = &old.file
                        && Some(file) != item.file.as_ref()
                        && let Err(error) = files::remove(&dir, file)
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
            // Выключенный мод должен остаться выключенным и на диске.
            if let Some(saved) = target.mods.iter().find(|m| m.slug == slug)
                && !saved.enabled
                && let Some(file) = &saved.file
                && let Err(error) = files::set_enabled(&dir, file, false)
            {
                errors.push(format!("{file}: {error}"));
            }
        }
        for error in errors {
            self.notify(error);
        }
        self.save();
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
        // Вдруг файлы модов удалили руками: тогда скачаем заново.
        let sync = self.sync_mods(build, false);
        let Some(found) = self.build(build) else {
            return Task::none();
        };
        let mut request = game::Request::new(found, server, self.client_id());
        // Настройки могли перенести с компьютера, где памяти больше.
        request.memory_gb = self.memory.clamp(request.memory_gb);
        let missing: Vec<String> = found
            .mods
            .iter()
            .filter(|m| m.file.is_none() && m.enabled && !files::is_local(&m.slug))
            .map(|m| m.slug.clone())
            .collect();
        self.run = Some(Run {
            request,
            pid: None,
            stage: "Подготовка",
            progress: None,
        });
        let next = if missing.is_empty() {
            self.start_game()
        } else {
            if let Some(run) = &mut self.run {
                run.stage = "Загрузка модов";
            }
            self.install(build, missing)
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
        Task::run(game::launch(request, profile), move |event| {
            Message::Game(id, event)
        })
    }

    fn game_event(&mut self, build: u64, event: GameEvent) {
        match event {
            GameEvent::Stage(stage, progress) => {
                if let Some(run) = &mut self.run {
                    run.stage = stage;
                    run.progress = progress;
                }
            }
            GameEvent::Started(pid) => {
                if let Some(run) = &mut self.run {
                    run.pid = Some(pid);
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
            GameEvent::Line(line) => self.log(build, line),
            GameEvent::Exited(code) => {
                self.run = None;
                let code = code.map_or("неизвестен".into(), |c| c.to_string());
                self.log(build, format!("[Tessera] Игра закрыта, код выхода: {code}"));
            }
            GameEvent::Failed(error) => {
                self.run = None;
                self.log(build, format!("[Tessera] Ошибка запуска: {error}"));
                self.notify(format!("Не удалось запустить игру: {error}"));
            }
        }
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
                // Папка убранной сборки могла остаться на диске: её не занимаем.
                let mut id = self.library.next_id();
                while files::instance_dir(id).exists() {
                    id += 1;
                }
                self.library.builds.push(Build {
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
                let mut problems = Vec::new();
                if let Some(build) = self.build_mut(id) {
                    build.name = form.name;
                    build.group = form.group;
                    if !locked {
                        let incompatible = build.loader != form.loader || build.mc != form.mc;
                        build.loader = form.loader;
                        build.loader_version = form.loader_version;
                        build.mc = form.mc;
                        build.memory_gb = form.memory;
                        build.gc = form.gc;
                        if incompatible {
                            // Старые jar не подходят: подберём новые перед запуском.
                            for item in &mut build.mods {
                                if files::is_local(&item.slug) {
                                    // Чужой файл не удаляем, только выключаем.
                                    if let Some(file) = &item.file {
                                        match files::set_enabled(&files::mods_dir(id), file, false)
                                        {
                                            Ok(()) => item.enabled = false,
                                            Err(error) => problems.push(format!("{file}: {error}")),
                                        }
                                    }
                                } else if let Some(file) = &item.file {
                                    match files::remove(&files::mods_dir(id), file) {
                                        Ok(()) => {
                                            item.file = None;
                                            item.version.clear();
                                        }
                                        Err(error) => problems.push(format!("{file}: {error}")),
                                    }
                                } else {
                                    item.version.clear();
                                }
                            }
                        }
                    }
                }
                if locked {
                    self.notify("Пока сборка занята, изменены только название и группа");
                }
                for problem in problems {
                    self.notify(problem);
                }
                self.updates.retain(|(build, _), _| *build != id);
                self.catalog = Catalog::default();
                self.save();
                self.refresh_catalog(false)
            }
        }
    }

    fn delete_build(&mut self) {
        let Some(Modal::Build(form)) = &mut self.modal else {
            return;
        };
        let Some(id) = form.id else {
            return;
        };
        // Первое нажатие только спрашивает подтверждение.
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
            self.current = self.library.builds.iter().find(|b| b.tab).map(|b| b.id);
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

    /// Обрабатывает событие и запускает переходы для того, что изменилось.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let view = (self.page, self.current, self.tab, self.section);
        let had_modal = self.modal.is_some();
        let had_drawer = self.servers_open;
        let toast = self.toast.as_ref().map(|t| t.0.clone());
        let toggled = match &message {
            Message::ToggleMod(slug) => self.current.and_then(|id| {
                let item = self.build(id)?.mods.iter().find(|m| &m.slug == slug)?;
                Some((id, slug.clone(), item.enabled))
            }),
            _ => None,
        };

        let task = self.handle(message);

        if view != (self.page, self.current, self.tab, self.section) {
            self.anims.appear(Anim::Page);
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
        if let Some((id, slug, before)) = toggled {
            let after = self
                .build(id)
                .and_then(|b| b.mods.iter().find(|m| m.slug == slug))
                .map(|m| m.enabled);
            if after == Some(!before) {
                self.anims.set(Anim::Switch(id, slug), !before);
            }
        }
        task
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
                // Одинаковый отступ от всех краёв экрана.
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
                // Сохраняем центр окна при подгонке под экран.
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
            Message::WindowMaximized(id, maximized) => {
                self.window_maximized = maximized;
                self.window_full = maximized || self.window_mode == window::Mode::Fullscreen;
                return self.apply_window_mode(id);
            }
            Message::WindowMode(id, mode) => {
                self.window_mode = mode;
                self.window_full = self.window_maximized || mode == window::Mode::Fullscreen;
                return self.apply_window_mode(id);
            }
            Message::DragWindow => {
                if let Some(id) = self.window {
                    return window::drag(id);
                }
            }
            Message::ResizeWindow(direction) => {
                if let Some(id) = self.window {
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
                    return Task::batch([window::toggle_maximize(id), Self::sync_window(id)]);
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
            Message::OpenTab(id) => return self.open_tab(id),
            Message::ShowBuild(id) => {
                self.tab = Tab::Overview;
                return self.open_tab(id);
            }
            Message::Hover(key, on) => self.anims.set(key, on),
            // Кадр нужен только для перерисовки.
            Message::Frame => {}
            Message::UpdateAll => {
                let Some(id) = self.current else {
                    return Task::none();
                };
                if self.is_running(id) {
                    self.notify("Нельзя менять моды, пока игра запущена");
                    return Task::none();
                }
                let slugs: Vec<String> = self
                    .updates
                    .keys()
                    .filter(|(build, slug)| {
                        *build == id && !self.installing.contains(&(id, slug.clone()))
                    })
                    .map(|(_, slug)| slug.clone())
                    .collect();
                if !slugs.is_empty() {
                    return self.install(id, slugs);
                }
            }
            Message::CloseTab(id) => {
                if let Some(build) = self.build_mut(id) {
                    build.tab = false;
                }
                self.save();
                if self.current == Some(id) {
                    self.current = None;
                    let next = self.library.builds.iter().find(|b| b.tab).map(|b| b.id);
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
            Message::GameVersions(result) => {
                // Без сети остаётся ручной ввод версии.
                if let Ok(list) = result {
                    self.versions.game = list;
                }
            }
            Message::LoaderVersions(loader, mc, result) => {
                if let Ok(list) = result {
                    if let Some(Modal::Build(form)) = &mut self.modal
                        && form.auto
                        && form.loader == loader
                        && form.mc == mc
                        && let Some(first) = list.first()
                    {
                        form.loader_version.clone_from(first);
                    }
                    self.versions.loaders.insert((loader, mc), list);
                }
            }
            Message::Identified(build, found) => self.identified(build, found),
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
            Message::Category(category) => {
                self.category = category;
                return self.refresh_catalog(false);
            }
            Message::Sort(sort) => {
                self.sort = sort;
                return self.refresh_catalog(false);
            }
            Message::RunSearch(generation) => {
                if generation != self.search_generation {
                    return Task::none();
                }
                let Some(build) = self.active() else {
                    return Task::none();
                };
                let query = modrinth::Search {
                    text: self.search.trim().to_string(),
                    loader: build.loader,
                    mc: build.mc.clone(),
                    category: CATEGORIES
                        .iter()
                        .find(|c| c.0 == self.category)
                        .and_then(|c| c.1),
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
                        Ok(hits) => self.catalog.hits = hits,
                        Err(error) => self.catalog.error = Some(error),
                    }
                }
            }
            Message::Install(slug) => {
                if let Some(id) = self.current {
                    if self.is_running(id) {
                        self.notify("Нельзя менять моды, пока игра запущена");
                    } else {
                        return self.install(id, vec![slug]);
                    }
                }
            }
            Message::Installed(build, requested, result) => {
                for slug in &requested {
                    self.installing.remove(&(build, slug.clone()));
                }
                // Это могла быть докачка перед запуском игры.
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
                        self.notify(format!("Не удалось установить моды. {error}"));
                    }
                }
            }
            Message::UpdatesFound(build, found) => {
                for (slug, version) in found {
                    let name = self
                        .build(build)
                        .and_then(|b| b.mods.iter().find(|m| m.slug == slug))
                        .map(|m| m.name.clone());
                    if let Some(name) = name {
                        self.record("Доступно обновление", name, true);
                    }
                    self.updates.insert((build, slug), version);
                }
            }
            Message::ToggleMod(slug) => {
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
                    .and_then(|b| b.mods.iter_mut().find(|m| m.slug == slug))
                {
                    let enabled = !item.enabled;
                    let moved = item.file.as_ref().map_or(Ok(()), |file| {
                        files::set_enabled(&files::mods_dir(id), file, enabled)
                    });
                    match moved {
                        Ok(()) => item.enabled = enabled,
                        Err(error) => failure = Some(error),
                    }
                }
                match failure {
                    Some(error) => self.notify(format!("Не удалось переключить мод: {error}")),
                    None => self.save(),
                }
            }
            Message::DeleteMod(slug) => {
                let Some(id) = self.current else {
                    return Task::none();
                };
                if self.is_running(id) || self.is_installing(id) {
                    self.notify("Нельзя удалять моды во время игры или установки");
                    return Task::none();
                }
                let file = self
                    .build(id)
                    .and_then(|b| b.mods.iter().find(|m| m.slug == slug))
                    .and_then(|m| m.file.clone());
                if let Some(file) = file
                    && let Err(error) = files::remove(&files::mods_dir(id), &file)
                {
                    self.notify(format!("Не удалось удалить {file}: {error}"));
                    return Task::none();
                }
                let name = self
                    .build(id)
                    .and_then(|b| b.mods.iter().find(|m| m.slug == slug))
                    .map(|m| m.name.clone());
                if let Some(build) = self.build_mut(id) {
                    build.mods.retain(|m| m.slug != slug);
                }
                self.save();
                if let Some(name) = name {
                    self.record("Удалён", name, false);
                }
            }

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
                    name: "Новая сборка".into(),
                    loader: Loader::Fabric,
                    loader_version: Loader::Fabric.default_version("1.21.4").into(),
                    mc: "1.21.4".into(),
                    group: self
                        .group
                        .clone()
                        .or_else(|| self.library.groups.first().cloned())
                        .unwrap_or_default(),
                    gc: Gc::G1,
                    memory: self.memory.recommended().min(4),
                    confirm_delete: false,
                    auto: true,
                }));
                return self.load_versions();
            }
            Message::EditBuild(id) => {
                self.modal = self.build(id).map(|b| {
                    Modal::Build(Form {
                        id: Some(b.id),
                        name: b.name.clone(),
                        loader: b.loader,
                        loader_version: b.loader_version.clone(),
                        mc: b.mc.clone(),
                        group: b.group.clone(),
                        gc: b.gc,
                        memory: self.memory.clamp(b.memory_gb),
                        confirm_delete: false,
                        auto: false,
                    })
                });
                return self.load_versions();
            }
            Message::Form(field) => {
                let mut reload = false;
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
                            .unwrap_or_else(|| form.loader.default_version(&form.mc).into());
                    }
                }
                if reload {
                    return self.load_versions();
                }
            }
            Message::SaveBuild => return self.save_build(),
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
            Message::Stop => {
                if let Some(Run {
                    request,
                    pid: Some(pid),
                    ..
                }) = &self.run
                {
                    return Task::perform(game::stop(request.clone(), *pid), Message::Stopped);
                }
            }
            Message::Stopped(result) => {
                if let Err(error) = result {
                    self.notify(format!("Не удалось остановить игру: {error}"));
                }
            }
            Message::Game(build, event) => self.game_event(build, event),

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
                // Ответ отменённой попытки входа нам уже не нужен.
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
