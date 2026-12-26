use std::time::Duration;

use iced::{Element, Subscription, Theme};

use crate::data::{self, Installed, Loader, Profile, Section, Source, SubTab};
use crate::message::Message;
use crate::ui::pages::home;

/// Этап (пока имитированного) запуска игры.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Launch {
    Idle,
    /// Идёт подготовка: прогресс от 0 до 100.
    Starting {
        profile: usize,
        progress: f32,
    },
    Running {
        profile: usize,
    },
}

pub struct SettingsDraft {
    pub name: String,
    pub loader_version: String,
    pub memory: f32,
    pub java: &'static str,
}

pub struct Tessera {
    pub profiles: Vec<Profile>,
    /// id открытой сборки; `None`, если все вкладки закрыты.
    pub active: Option<usize>,

    pub sub_tab: SubTab,
    pub section: Section,
    pub search: String,
    pub source: Option<Source>,
    pub category: &'static str,
    pub sort: &'static str,

    pub pinned_servers_open: bool,
    pub recent_servers_open: bool,
    pub all_profiles_open: bool,

    pub details: Option<&'static str>,
    pub more: Option<&'static str>,
    pub settings: Option<SettingsDraft>,

    pub launch: Launch,
    pub logs: Vec<(usize, String)>,
    /// Всплывающее сообщение и сколько тиков его ещё показывать.
    pub notice: Option<(String, u32)>,
}

impl Tessera {
    pub fn new() -> Self {
        Self {
            profiles: data::profiles(),
            active: Some(0),
            sub_tab: SubTab::Mods,
            section: Section::Installed,
            search: String::new(),
            source: None,
            category: data::ALL_CATEGORIES,
            sort: data::SORT_POPULAR,
            pinned_servers_open: true,
            recent_servers_open: true,
            all_profiles_open: false,
            details: None,
            more: None,
            settings: None,
            launch: Launch::Idle,
            logs: Vec::new(),
            notice: None,
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn subscription(&self) -> Subscription<Message> {
        if matches!(self.launch, Launch::Starting { .. }) || self.notice.is_some() {
            iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick)
        } else {
            Subscription::none()
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        home::view(self)
    }

    pub fn profile(&self) -> Option<&Profile> {
        self.profiles.iter().find(|p| Some(p.id) == self.active)
    }

    fn profile_mut(&mut self) -> Option<&mut Profile> {
        let active = self.active;
        self.profiles.iter_mut().find(|p| Some(p.id) == active)
    }

    fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), 30));
    }

    fn open_profile(&mut self, id: usize) {
        if let Some(profile) = self.profiles.iter_mut().find(|p| p.id == id) {
            profile.open = true;
        }
        if self.active != Some(id) {
            self.active = Some(id);
            self.search.clear();
            self.source = None;
            self.category = data::ALL_CATEGORIES;
            self.details = None;
            self.more = None;
            self.section = match self.profile() {
                Some(p) if p.installed.is_empty() => Section::Catalog,
                _ => Section::Installed,
            };
        }
        self.all_profiles_open = false;
    }

    fn start_game(&mut self, server: Option<&str>) {
        if self.launch != Launch::Idle {
            self.notify("Игра уже запускается или запущена");
            return;
        }
        let Some(profile) = self.profile() else {
            return;
        };
        let id = profile.id;
        let line = match server {
            Some(address) => format!("Запуск {} и подключение к {address}", profile.name),
            None => format!("Запуск {} без подключения к серверу", profile.name),
        };
        self.logs.push((id, line));
        self.launch = Launch::Starting {
            profile: id,
            progress: 0.0,
        };
    }

    /// Ставит мод вместе с недостающими зависимостями.
    fn install(&mut self, slug: &'static str) {
        let Some(profile) = self.profile_mut() else {
            return;
        };
        let Some(item) = data::find_mod(profile.loader, slug) else {
            return;
        };
        for dependency in item.depends_on.iter().copied().chain([slug]) {
            if profile.installed.iter().any(|i| i.slug == dependency) {
                continue;
            }
            if let Some(found) = data::find_mod(profile.loader, dependency) {
                profile.installed.push(Installed {
                    slug: found.slug,
                    version: found.version,
                    enabled: true,
                });
            }
        }
    }

    fn update_mods(&mut self, only: Option<&str>) {
        let Some(profile) = self.profile_mut() else {
            return;
        };
        let loader = profile.loader;
        for installed in &mut profile.installed {
            if only.is_some_and(|slug| slug != installed.slug) {
                continue;
            }
            if let Some(version) = data::find_mod(loader, installed.slug).and_then(|m| m.update) {
                installed.version = version;
            }
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::SelectProfile(id) => self.open_profile(id),
            Message::CloseProfile(id) => {
                if let Some(profile) = self.profiles.iter_mut().find(|p| p.id == id) {
                    profile.open = false;
                }
                if self.active == Some(id) {
                    self.active = None;
                    if let Some(next) = self.profiles.iter().find(|p| p.open).map(|p| p.id) {
                        self.open_profile(next);
                    }
                }
            }
            Message::TogglePin(id) => {
                if let Some(profile) = self.profiles.iter_mut().find(|p| p.id == id) {
                    profile.pinned = !profile.pinned;
                }
            }
            Message::NewProfile => {
                let id = self.profiles.iter().map(|p| p.id + 1).max().unwrap_or(0);
                self.profiles.push(Profile {
                    id,
                    name: "Сборка Fabric".into(),
                    loader: Loader::Fabric,
                    loader_version: "0.16.10".into(),
                    mc: "1.21.4",
                    pinned: false,
                    open: true,
                    last_launch: None,
                    memory: 6.0,
                    java: data::JAVAS[0],
                    installed: Vec::new(),
                });
                self.open_profile(id);
                self.update(Message::OpenSettings);
            }
            Message::ToggleAllProfiles => self.all_profiles_open = !self.all_profiles_open,

            Message::TogglePinnedServers => self.pinned_servers_open = !self.pinned_servers_open,
            Message::ToggleRecentServers => self.recent_servers_open = !self.recent_servers_open,
            Message::JoinServer(address) => {
                let Some(server) = data::SERVERS.iter().find(|s| s.address == address) else {
                    return;
                };
                if !server.online {
                    self.notify(format!("Сервер {address} не отвечает"));
                } else {
                    self.open_profile(server.profile);
                    self.start_game(Some(address));
                }
            }

            // «Играть» всегда запускает обычный Minecraft, без сервера.
            Message::PlayPressed => match self.launch {
                Launch::Running { profile } if Some(profile) == self.active => {
                    self.launch = Launch::Idle;
                    self.logs.push((profile, "Игра остановлена".into()));
                }
                _ => self.start_game(None),
            },
            Message::CancelLaunch => self.launch = Launch::Idle,
            Message::Tick => {
                if let Some((_, ticks)) = &mut self.notice {
                    *ticks = ticks.saturating_sub(1);
                    if *ticks == 0 {
                        self.notice = None;
                    }
                }
                if let Launch::Starting { profile, progress } = self.launch {
                    if progress < 100.0 {
                        self.launch = Launch::Starting {
                            profile,
                            progress: (progress + 4.0).min(100.0),
                        };
                    } else {
                        self.launch = Launch::Running { profile };
                        self.logs.push((profile, "Игра запущена (имитация)".into()));
                        if let Some(p) = self.profiles.iter_mut().find(|p| p.id == profile) {
                            p.last_launch = Some("только что");
                        }
                    }
                }
            }

            Message::SubTab(tab) => self.sub_tab = tab,
            Message::Section(section) => self.section = section,
            Message::Search(search) => self.search = search,
            Message::Source(source) => self.source = source,
            Message::Category(category) => self.category = category,
            Message::Sort(sort) => self.sort = sort,
            Message::Refresh => self.notify("Каталог обновлён"),

            Message::Install(slug) => self.install(slug),
            Message::Uninstall(slug) => {
                if let Some(profile) = self.profile_mut() {
                    profile.installed.retain(|i| i.slug != slug);
                }
                self.more = None;
                self.details = None;
            }
            Message::Update(slug) => self.update_mods(Some(slug)),
            Message::UpdateAll => self.update_mods(None),
            Message::ToggleMod(slug) => {
                if let Some(profile) = self.profile_mut() {
                    if let Some(item) = profile.installed.iter_mut().find(|i| i.slug == slug) {
                        item.enabled = !item.enabled;
                    }
                }
            }
            Message::ToggleDetails(slug) => {
                self.details = (self.details != Some(slug)).then_some(slug);
            }
            Message::ToggleMore(slug) => {
                self.more = (self.more != Some(slug)).then_some(slug);
            }

            Message::OpenSettings => {
                self.settings = self.profile().map(|p| SettingsDraft {
                    name: p.name.clone(),
                    loader_version: p.loader_version.clone(),
                    memory: p.memory,
                    java: p.java,
                });
            }
            Message::CloseSettings => self.settings = None,
            Message::SaveSettings => {
                let valid = self
                    .settings
                    .as_ref()
                    .is_some_and(|d| !d.name.trim().is_empty());
                if valid {
                    let locked = self.is_locked();
                    let draft = self.settings.take();
                    if let (Some(draft), Some(profile)) = (draft, self.profile_mut()) {
                        profile.name = draft.name.trim().to_string();
                        if !locked {
                            profile.loader_version = draft.loader_version;
                            profile.memory = draft.memory;
                            profile.java = draft.java;
                        }
                    }
                }
            }
            Message::DraftName(name) => {
                if let Some(draft) = &mut self.settings {
                    draft.name = name.chars().take(32).collect();
                }
            }
            Message::DraftVersion(version) => {
                if let Some(draft) = &mut self.settings {
                    draft.loader_version = version;
                }
            }
            Message::DraftMemory(memory) => {
                if let Some(draft) = &mut self.settings {
                    draft.memory = memory;
                }
            }
            Message::DraftJava(java) => {
                if let Some(draft) = &mut self.settings {
                    draft.java = java;
                }
            }

            Message::Notice(text) => self.notify(text),
            Message::CloseMenus => self.all_profiles_open = false,
        }
    }

    /// Пока активная сборка запущена, менять можно только название.
    pub fn is_locked(&self) -> bool {
        match self.launch {
            Launch::Idle => false,
            Launch::Starting { profile, .. } | Launch::Running { profile } => {
                Some(profile) == self.active
            }
        }
    }
}
