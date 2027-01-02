use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Loader {
    Fabric,
    NeoForge,
    Vanilla,
}

impl Loader {
    pub const ALL: [Loader; 3] = [Loader::Fabric, Loader::NeoForge, Loader::Vanilla];

    pub fn label(self) -> &'static str {
        match self {
            Loader::Fabric => "Fabric",
            Loader::NeoForge => "NeoForge",
            Loader::Vanilla => "Vanilla",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Loader::Fabric => "fabric",
            Loader::NeoForge => "neoforge",
            Loader::Vanilla => "minecraft",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gc {
    G1,
    Z,
}

impl Gc {
    pub fn label(self) -> &'static str {
        match self {
            Gc::G1 => "G1GC",
            Gc::Z => "ZGC",
        }
    }
}

pub fn java_major(mc: &str) -> u8 {
    let mut parts = mc.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let (first, second, third) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    match (first, second) {
        (1, 0..=16) => 8,
        (1, 17..=19) => 17,
        (1, 20) if third < 5 => 17,
        (1, _) => 21,
        _ => 25,
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum Kind {
    #[default]
    Mod,
    ResourcePack,
    Shader,
    DataPack,
    Modpack,
}

impl Kind {
    pub const CONTENT: [Kind; 4] = [Kind::Mod, Kind::ResourcePack, Kind::Shader, Kind::DataPack];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Mod => tr!("Моды", "Mods"),
            Kind::ResourcePack => tr!("Ресурспаки", "Resource packs"),
            Kind::Shader => tr!("Шейдеры", "Shaders"),
            Kind::DataPack => tr!("Датапаки", "Datapacks"),
            Kind::Modpack => tr!("Готовые сборки", "Modpacks"),
        }
    }

    pub fn folder(self) -> &'static str {
        match self {
            Kind::Mod | Kind::Modpack => "mods",
            Kind::ResourcePack => "resourcepacks",
            Kind::Shader => "shaderpacks",
            Kind::DataPack => "datapacks",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Kind::Mod => ".jar",
            Kind::Modpack => ".mrpack",
            _ => ".zip",
        }
    }

    pub fn needs_loader(self) -> bool {
        matches!(self, Kind::Mod | Kind::Shader)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub icon_url: Option<String>,
    pub slug: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub version: String,
    pub size: u64,
    pub downloads: u64,
    #[serde(default)]
    pub categories: Vec<String>,
    pub file: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Build {
    pub id: u64,
    pub name: String,
    pub group: String,
    pub loader: Loader,
    pub loader_version: String,
    pub mc: String,
    pub memory_gb: u8,
    pub gc: Gc,
    pub tab: bool,
    pub last_launch: Option<u64>,
    pub mods: Vec<InstalledMod>,
    #[serde(default)]
    pub avatar: Option<String>,
}

impl Build {
    pub fn version_line(&self) -> String {
        if self.loader == Loader::Vanilla {
            format!("{} · Vanilla", self.mc)
        } else {
            format!(
                "{} · {} {}",
                self.mc,
                self.loader.label(),
                self.loader_version
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Server {
    pub address: String,
    pub pinned: bool,
    pub build: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Activity {
    pub time: u64,
    pub text: String,
    pub subject: String,
    pub warn: bool,
}

pub const VERSION: u32 = 2;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub activity: Vec<Activity>,
    pub builds: Vec<Build>,
    pub groups: Vec<String>,
    pub servers: Vec<Server>,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub tab_order: Vec<u64>,
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub active_account: Option<String>,
    #[serde(default)]
    pub folders: Folders,
    #[serde(default)]
    pub prefs: Prefs,
    #[serde(default)]
    pub active_build: Option<u64>,
    #[serde(default)]
    pub window: Option<WindowMemory>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowMemory {
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    System,
    Russian,
    English,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    Errors,
    Warnings,
    #[default]
    Info,
    Debug,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub log_level: LogLevel,
    pub language: Language,
    pub ping_every: u16,
    pub ping_timeout: u8,
    pub show_pinned: bool,
    pub show_recent: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            log_level: LogLevel::Info,
            language: Language::System,
            ping_every: 60,
            ping_timeout: 3,
            show_pinned: true,
            show_recent: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub uuid: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Folders {
    #[serde(default)]
    pub builds: Option<std::path::PathBuf>,
    #[serde(default)]
    pub cache: Option<std::path::PathBuf>,
    #[serde(default)]
    pub logs: Option<std::path::PathBuf>,
}

impl Library {
    pub fn tabs(&self) -> Vec<&Build> {
        let mut tabs: Vec<&Build> = self.builds.iter().filter(|b| b.tab).collect();
        tabs.sort_by_key(|b| {
            self.tab_order
                .iter()
                .position(|id| *id == b.id)
                .unwrap_or(usize::MAX)
        });
        tabs
    }

    pub fn start_build(&self) -> Option<u64> {
        let tabs = self.tabs();
        tabs.iter()
            .find(|b| Some(b.id) == self.active_build)
            .or(tabs.first())
            .map(|b| b.id)
    }

    pub fn sync_tabs(&mut self) {
        self.tab_order = self.tabs().iter().map(|b| b.id).collect();
    }

    pub fn remember_account(&mut self, uuid: &str, name: &str) {
        match self.accounts.iter_mut().find(|a| a.uuid == uuid) {
            Some(account) => account.name = name.to_string(),
            None => self.accounts.push(Account {
                uuid: uuid.to_string(),
                name: name.to_string(),
            }),
        }
        self.active_account = Some(uuid.to_string());
    }

    pub fn remove_account(&mut self, uuid: &str) -> bool {
        self.accounts.retain(|a| a.uuid != uuid);
        let was_active = self.active_account.as_deref() == Some(uuid);
        if was_active {
            self.active_account = None;
        }
        was_active
    }

    pub fn next_id(&self) -> u64 {
        self.builds.iter().map(|b| b.id + 1).max().unwrap_or(1)
    }

    pub fn empty() -> Self {
        Self {
            version: VERSION,
            ..Self::default()
        }
    }
}

impl Gc {
    pub fn jvm_flags(self) -> &'static [&'static str] {
        match self {
            Gc::G1 => &["+UseG1GC", "+ParallelRefProcEnabled"],
            Gc::Z => &["+UseZGC"],
        }
    }
}
