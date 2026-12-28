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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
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

    /// Набор из макета для самого первого запуска.
    /// Моды без файла скачаются с Modrinth перед запуском игры.
    pub fn starter() -> Self {
        let sample = |slug: &str,
                      name: &str,
                      author: &str,
                      version: &str,
                      size,
                      downloads,
                      description: &str,
                      category: &str| {
            InstalledMod {
                categories: vec![category.into()],
                slug: slug.into(),
                name: name.into(),
                author: author.into(),
                description: description.into(),
                version: version.into(),
                size,
                downloads,
                file: None,
                enabled: true,
            }
        };

        let build = |id, name: &str, group: &str, loader: Loader, mc: &str, tab| Build {
            id,
            name: name.into(),
            group: group.into(),
            loader,
            loader_version: loader.default_version(mc).into(),
            mc: mc.into(),
            memory_gb: 4,
            gc: Gc::G1,
            tab,
            last_launch: None,
            mods: Vec::new(),
        };

        let mut builds = vec![
            build(
                1,
                "Fabric Opt",
                "Оптимизация",
                Loader::Fabric,
                "1.21.4",
                true,
            ),
            build(
                2,
                "NeoForge Tech",
                "Технические",
                Loader::NeoForge,
                "1.21.1",
                true,
            ),
            build(3, "Vanilla", "Основные", Loader::Vanilla, "1.21.4", true),
            build(
                4,
                "Sky Horizon",
                "Серверные",
                Loader::Fabric,
                "1.21.4",
                false,
            ),
            build(
                5,
                "Vanilla Peaceful",
                "Основные",
                Loader::Fabric,
                "1.21.4",
                false,
            ),
            build(
                6,
                "Redstone Playground",
                "Технические",
                Loader::Vanilla,
                "26.2",
                false,
            ),
            build(7, "Cobblemon", "Основные", Loader::Fabric, "1.21.1", false),
            build(8, "Wynncraft", "Серверные", Loader::Fabric, "1.21.1", false),
        ];
        builds[1].memory_gb = 6;
        builds[4].memory_gb = 3;
        builds[6].memory_gb = 6;
        builds[6].loader_version = "0.16.2".into();
        builds[7].loader_version = "0.16.2".into();
        builds[0].mods = vec![
            sample(
                "fabric-api",
                "Fabric API",
                "FabricMC",
                "0.115.0+1.21.4",
                1_992_000,
                88_000_000,
                "Базовые API Fabric: без него не запустится большинство модов.",
                "library",
            ),
            sample(
                "sodium",
                "Sodium",
                "CaffeineMC",
                "0.6.5+mc1.21.4",
                1_887_000,
                48_200_000,
                "Оптимизация рендеринга: меньше лишних draw call'ов, стабильный frame time.",
                "optimization",
            ),
            sample(
                "lithium",
                "Lithium",
                "CaffeineMC",
                "0.14.3+mc1.21.4",
                626_000,
                21_700_000,
                "Оптимизация игровой логики и тиков без изменения поведения.",
                "optimization",
            ),
        ];

        let server = |address: &str, pinned, build| Server {
            address: address.into(),
            pinned,
            build,
        };

        Self {
            builds,
            groups: ["Оптимизация", "Технические", "Основные", "Серверные"]
                .map(String::from)
                .to_vec(),
            servers: vec![
                server("example.com", true, 1),
                server("mc.technodev.ru", true, 2),
                server("sky.horizon.gg", false, 4),
                server("vanilla.peaceful.lan", false, 5),
                server("creative.pixels.ru", false, 3),
                server("lab.tessera.dev", false, 2),
            ],
            client_id: String::new(),
            activity: Vec::new(),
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
