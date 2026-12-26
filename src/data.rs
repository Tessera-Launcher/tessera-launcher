//! Демонстрационные данные из макета. Когда появится настоящая логика
//! (lighty-launcher, Modrinth, CurseForge), этот файл можно будет заменить.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loader {
    Fabric,
    NeoForge,
    Vanilla,
}

impl Loader {
    pub fn label(self) -> &'static str {
        match self {
            Loader::Fabric => "Fabric",
            Loader::NeoForge => "NeoForge",
            Loader::Vanilla => "Vanilla",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Modrinth,
    CurseForge,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Modrinth => "Modrinth",
            Source::CurseForge => "CurseForge",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubTab {
    Mods,
    Runtime,
    Logs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Installed,
    Catalog,
}

pub const ALL_CATEGORIES: &str = "Все категории";
pub const CATEGORIES: [&str; 6] = [
    ALL_CATEGORIES,
    "Оптимизация",
    "Графика",
    "Технологии",
    "Утилиты",
    "Библиотеки",
];

pub const SORT_POPULAR: &str = "По популярности";
pub const SORT_UPDATED: &str = "По дате обновления";
pub const SORT_NAME: &str = "По названию";
pub const SORT_SIZE: &str = "По размеру";
pub const SORTS: [&str; 4] = [SORT_POPULAR, SORT_UPDATED, SORT_NAME, SORT_SIZE];

pub const JAVAS: [&str; 3] = ["Temurin 21.0.5", "Temurin 17.0.12", "Zulu 21.0.6"];

pub struct Profile {
    pub id: usize,
    pub name: String,
    pub loader: Loader,
    pub loader_version: String,
    pub mc: &'static str,
    pub pinned: bool,
    pub open: bool,
    pub last_launch: Option<&'static str>,
    pub memory: f32,
    pub java: &'static str,
    pub installed: Vec<Installed>,
}

pub struct Installed {
    pub slug: &'static str,
    pub version: &'static str,
    pub enabled: bool,
}

pub struct Mod {
    pub slug: &'static str,
    pub name: &'static str,
    pub author: &'static str,
    pub source: Source,
    pub loader: Loader,
    pub category: &'static str,
    pub version: &'static str,
    pub update: Option<&'static str>,
    pub size: &'static str,
    pub size_kb: u32,
    pub downloads: &'static str,
    pub downloads_k: u32,
    pub updated: &'static str,
    pub depends_on: &'static [&'static str],
    pub conflicts_with: &'static [&'static str],
    pub desc: &'static str,
    /// Цвет плитки с буквами (RGB).
    pub tone: [u8; 3],
}

pub struct Server {
    pub address: &'static str,
    pub letter: &'static str,
    pub ping: u32,
    pub online: bool,
    pub pinned: bool,
    /// id сборки, с которой запускается сервер.
    pub profile: usize,
    pub tone: [u8; 3],
}

const MINT: [u8; 3] = [0x9d, 0xf0, 0xc5];
const SKY: [u8; 3] = [0xa5, 0xcd, 0xfb];
const VIOLET: [u8; 3] = [0xc9, 0xb5, 0xff];
const SAND: [u8; 3] = [0xe2, 0xc8, 0xa5];
const CORAL: [u8; 3] = [0xff, 0xb4, 0x8a];
const AMBER: [u8; 3] = [0xf4, 0xd1, 0x87];

macro_rules! mods {
    ($($slug:literal, $name:literal, $author:literal, $source:ident, $loader:ident, $category:literal,
       $version:literal, $update:expr, $size:literal, $size_kb:literal, $downloads:literal, $downloads_k:literal,
       $updated:literal, $deps:expr, $conflicts:expr, $tone:ident, $desc:literal;)*) => {
        &[$(Mod {
            slug: $slug, name: $name, author: $author, source: Source::$source, loader: Loader::$loader,
            category: $category, version: $version, update: $update, size: $size, size_kb: $size_kb,
            downloads: $downloads, downloads_k: $downloads_k, updated: $updated, depends_on: $deps,
            conflicts_with: $conflicts, tone: $tone, desc: $desc,
        }),*]
    };
}

pub const MODS: &[Mod] = mods![
    "sodium", "Sodium", "CaffeineMC", Modrinth, Fabric, "Оптимизация", "0.6.5+mc1.21.4", Some("0.6.6+mc1.21.4"), "1.8 MB", 1843, "48.2M", 48200, "2026-12-18", &[], &[], MINT, "Оптимизация рендеринга: меньше лишних draw call’ов, стабильный frame time.";
    "lithium", "Lithium", "CaffeineMC", Modrinth, Fabric, "Оптимизация", "0.14.3+mc1.21.4", None, "612 KB", 612, "21.7M", 21700, "2026-11-30", &[], &[], SKY, "Оптимизация игровой логики и тиков без изменения поведения.";
    "iris", "Iris Shaders", "IrisShaders", Modrinth, Fabric, "Графика", "1.8.4+mc1.21.4", None, "2.4 MB", 2458, "19.3M", 19300, "2026-12-12", &["sodium"], &[], VIOLET, "Шейдеры и постобработка. Работает в паре с Sodium.";
    "fabric-api", "Fabric API", "FabricMC", Modrinth, Fabric, "Библиотеки", "0.115.0+1.21.4", None, "1.9 MB", 1946, "88M", 88000, "2026-12-20", &[], &[], SAND, "Базовые API Fabric: без него не запустится большинство модов.";
    "create", "Create", "Creators of Create", CurseForge, Fabric, "Технологии", "6.0.4+mc1.21.4", None, "14.8 MB", 15155, "12.6M", 12600, "2026-12-08", &["config-api"], &[], CORAL, "Кинематика, механизмы и автоматизация. Для сборок с инженерными цепочками.";
    "jei", "Just Enough Items", "mezz", CurseForge, Fabric, "Утилиты", "19.21.0.247", None, "1.2 MB", 1229, "64.1M", 64100, "2026-10-27", &["fabric-api"], &[], AMBER, "Просмотр рецептов и применений предметов прямо в интерфейсе.";
    "config-api", "Forge Config API Port", "Fuzs", Modrinth, Fabric, "Библиотеки", "21.4.1", None, "420 KB", 420, "31.5M", 31500, "2026-11-04", &[], &[], SAND, "Библиотека конфигурации, которую требуют портированные моды.";
    "create", "Create", "Creators of Create", CurseForge, NeoForge, "Технологии", "6.0.4+mc1.21.1", Some("6.0.5+mc1.21.1"), "14.6 MB", 14950, "12.6M", 12600, "2026-12-15", &[], &[], CORAL, "Кинематика, механизмы и автоматизация. Ядро технологической сборки.";
    "jei", "Just Enough Items", "mezz", CurseForge, NeoForge, "Утилиты", "19.21.0.247", None, "1.2 MB", 1229, "64.1M", 64100, "2026-10-27", &[], &[], AMBER, "Просмотр рецептов и применений предметов прямо в интерфейсе.";
    "architectury", "Architectury API", "shedaniel", CurseForge, NeoForge, "Библиотеки", "13.0.2", None, "1.1 MB", 1126, "29.8M", 29800, "2026-11-19", &[], &[], SAND, "Общий слой API для мультизагрузочных модов.";
    "ferrite-core", "FerriteCore", "malte0811", Modrinth, NeoForge, "Оптимизация", "6.0.1+mc1.21.1", None, "2.0 MB", 2048, "11.2M", 11200, "2026-09-14", &[], &[], MINT, "Снижает потребление памяти без изменения игровой логики.";
    "entityculling", "EntityCulling", "tr7zw", Modrinth, NeoForge, "Оптимизация", "1.7.4+mc1.21.1", None, "512 KB", 512, "17.9M", 17900, "2026-12-02", &[], &[], SKY, "Не рендерит сущности, скрытые за блоками.";
    "oculus", "Oculus", "Asek3", CurseForge, NeoForge, "Графика", "1.8.0+mc1.21.1", None, "2.2 MB", 2253, "14.2M", 14200, "2026-08-21", &["architectury"], &["create"], VIOLET, "Шейдеры и Iris-совместимые паки для NeoForge.";
];

pub const SERVERS: &[Server] = &[
    Server {
        address: "example.com",
        letter: "E",
        ping: 24,
        online: true,
        pinned: true,
        profile: 0,
        tone: [0x8f, 0xe7, 0xb0],
    },
    Server {
        address: "mc.technodev.ru",
        letter: "T",
        ping: 38,
        online: true,
        pinned: true,
        profile: 1,
        tone: [0xff, 0xb2, 0x7a],
    },
    Server {
        address: "sky.horizon.gg",
        letter: "H",
        ping: 71,
        online: true,
        pinned: false,
        profile: 0,
        tone: [0x8e, 0xc5, 0xff],
    },
    Server {
        address: "vanilla.peaceful.lan",
        letter: "V",
        ping: 12,
        online: true,
        pinned: false,
        profile: 2,
        tone: [0xc0, 0xd3, 0xb8],
    },
    Server {
        address: "creative.pixels.ru",
        letter: "P",
        ping: 46,
        online: true,
        pinned: false,
        profile: 2,
        tone: [0xd3, 0xa7, 0xf5],
    },
    Server {
        address: "lab.tessera.dev",
        letter: "L",
        ping: 0,
        online: false,
        pinned: false,
        profile: 1,
        tone: [0x7f, 0x8b, 0x98],
    },
];

pub fn find_mod(loader: Loader, slug: &str) -> Option<&'static Mod> {
    MODS.iter().find(|m| m.loader == loader && m.slug == slug)
}

/// Версии загрузчика, доступные в настройках.
pub fn loader_versions(loader: Loader, mc: &str) -> &'static [&'static str] {
    match (loader, mc) {
        (Loader::Fabric, "1.21.4") => &["0.16.10", "0.16.9"],
        (Loader::NeoForge, "1.21.1") => &["21.1.72", "21.1.71"],
        _ => &[],
    }
}

fn installed(slug: &'static str, loader: Loader) -> Installed {
    Installed {
        slug,
        version: find_mod(loader, slug).map_or("", |m| m.version),
        enabled: true,
    }
}

pub fn profiles() -> Vec<Profile> {
    vec![
        Profile {
            id: 0,
            name: "Fabric Opt".into(),
            loader: Loader::Fabric,
            loader_version: "0.16.10".into(),
            mc: "1.21.4",
            pinned: true,
            open: true,
            last_launch: Some("сегодня, 12:04"),
            memory: 6.0,
            java: JAVAS[0],
            installed: ["sodium", "lithium", "fabric-api"]
                .into_iter()
                .map(|slug| installed(slug, Loader::Fabric))
                .collect(),
        },
        Profile {
            id: 1,
            name: "NeoForge Tech".into(),
            loader: Loader::NeoForge,
            loader_version: "21.1.72".into(),
            mc: "1.21.1",
            pinned: false,
            open: true,
            last_launch: Some("вчера, 11:42"),
            memory: 8.0,
            java: JAVAS[0],
            installed: ["create", "jei"]
                .into_iter()
                .map(|slug| installed(slug, Loader::NeoForge))
                .collect(),
        },
        Profile {
            id: 2,
            name: "Vanilla".into(),
            loader: Loader::Vanilla,
            loader_version: String::new(),
            mc: "1.21.4",
            pinned: false,
            open: true,
            last_launch: Some("сегодня, 09:18"),
            memory: 4.0,
            java: JAVAS[0],
            installed: Vec::new(),
        },
    ]
}
