//! Данные лаунчера, которые сохраняются между запусками.
//! База данных не нужна: всё лежит в одном `launcher.json`.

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

    /// Имя загрузчика в API Modrinth.
    pub fn slug(self) -> &'static str {
        match self {
            Loader::Fabric => "fabric",
            Loader::NeoForge => "neoforge",
            Loader::Vanilla => "minecraft",
        }
    }

    pub fn default_version(self, mc: &str) -> &'static str {
        match (self, mc) {
            (Loader::Fabric, _) => "0.16.10",
            (Loader::NeoForge, "1.21.1") => "21.1.72",
            (Loader::NeoForge, "1.21.4") => "21.4.118",
            _ => "",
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

/// Мажорная версия Java, которую требует эта версия Minecraft.
/// Саму Java скачивает lighty по манифесту, это значение только для подписи.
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    /// slug проекта на Modrinth.
    pub slug: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub version: String,
    pub size: u64,
    pub downloads: u64,
    /// Категории Modrinth: по ним работает фильтр.
    #[serde(default)]
    pub categories: Vec<String>,
    /// Имя jar-файла в папке mods; `None`, пока мод не скачан.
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
    /// Открыта ли сборка во вкладке.
    pub tab: bool,
    pub last_launch: Option<u64>,
    pub mods: Vec<InstalledMod>,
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
    /// Сборка, с которой сервер запускается.
    pub build: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Activity {
    pub time: u64,
    pub text: String,
    /// Выделенная часть строки: название сборки или мода.
    pub subject: String,
    pub warn: bool,
}

/// Версия формата `launcher.json`.
pub const VERSION: u32 = 2;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Library {
    /// Меньше [`VERSION`] — в файле могли остаться тестовые данные.
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub activity: Vec<Activity>,
    pub builds: Vec<Build>,
    pub groups: Vec<String>,
    pub servers: Vec<Server>,
    /// Azure Application (client) ID для входа через Microsoft.
    #[serde(default)]
    pub client_id: String,
}

impl Library {
    pub fn next_id(&self) -> u64 {
        self.builds.iter().map(|b| b.id + 1).max().unwrap_or(1)
    }

    /// Пустая библиотека для первого запуска.
    pub fn empty() -> Self {
        Self {
            version: VERSION,
            ..Self::default()
        }
    }
}

impl Gc {
    /// Аргументы JVM, с которыми запускается игра.
    pub fn jvm_flags(self) -> &'static [&'static str] {
        match self {
            Gc::G1 => &["+UseG1GC", "+ParallelRefProcEnabled"],
            Gc::Z => &["+UseZGC"],
        }
    }
}
