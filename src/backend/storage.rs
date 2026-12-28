use std::fs;
use std::path::PathBuf;

use lighty_launcher::prelude::AppState;

use crate::model::{Library, VERSION};

fn path() -> PathBuf {
    AppState::data_dir().join("launcher.json")
}

/// Читает библиотеку. При первом запуске она пустая.
/// Испорченный файл не затирается, а откладывается в сторону.
pub fn load() -> (Library, Option<String>) {
    let path = path();
    let Ok(text) = fs::read_to_string(&path) else {
        return (Library::empty(), None);
    };
    match serde_json::from_str(&text) {
        Ok(mut library) => {
            migrate(&mut library);
            (library, None)
        }
        Err(error) => {
            let backup = path.with_extension("json.broken");
            let _ = fs::rename(&path, &backup);
            (
                Library::empty(),
                Some(format!(
                    "Настройки не прочитались ({error}). Старый файл сохранён как {}",
                    backup.display()
                )),
            )
        }
    }
}

/// Тестовые сборки всех прошлых версий лаунчера, который создавал их сам.
const DEMO_BUILDS: [(u64, &str); 13] = [
    (1, "Fabric Opt"),
    (2, "NeoForge Tech"),
    (3, "Vanilla"),
    (4, "Create Industry"),
    (5, "Survival"),
    (6, "Snapshot Lab"),
    (7, "SkyBlock"),
    (8, "PvP"),
    (4, "Sky Horizon"),
    (5, "Vanilla Peaceful"),
    (6, "Redstone Playground"),
    (7, "Cobblemon"),
    (8, "Wynncraft"),
];
const DEMO_SERVERS: [&str; 6] = [
    "example.com",
    "mc.technodev.ru",
    "sky.horizon.gg",
    "vanilla.peaceful.lan",
    "creative.pixels.ru",
    "lab.tessera.dev",
];
const DEMO_GROUPS: [&str; 4] = ["Оптимизация", "Технические", "Основные", "Серверные"];

/// Один раз убирает тестовые данные из старого файла: остаётся только то,
/// что добавил пользователь.
/// Папки сборок на диске не трогаются: в них могут быть миры.
fn migrate(library: &mut Library) {
    if library.version >= VERSION {
        return;
    }
    // В истории файла без версии есть записи о тестовых модах.
    if library.version == 0 {
        library.activity.clear();
    }
    library.version = VERSION;
    library
        .builds
        .retain(|b| !DEMO_BUILDS.contains(&(b.id, b.name.as_str())));
    for build in &mut library.builds {
        if DEMO_GROUPS.contains(&build.group.as_str()) {
            build.group.clear();
        }
    }
    library
        .groups
        .retain(|group| !DEMO_GROUPS.contains(&group.as_str()));
    library
        .servers
        .retain(|s| !DEMO_SERVERS.contains(&s.address.as_str()));
    // Свой сервер мог быть привязан к убранной сборке.
    let builds = &library.builds;
    match builds.first() {
        Some(first) => {
            for server in &mut library.servers {
                if !builds.iter().any(|b| b.id == server.build) {
                    server.build = first.id;
                }
            }
        }
        None => library.servers.clear(),
    }
}

pub fn save(library: &Library) -> std::io::Result<()> {
    let path = path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // Сначала во временный файл, чтобы сбой не оставил половину JSON.
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_string_pretty(library)?)?;
    fs::rename(temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Build, Gc, Loader, Server};

    fn build(id: u64, name: &str, group: &str) -> Build {
        Build {
            id,
            name: name.into(),
            group: group.into(),
            loader: Loader::Vanilla,
            loader_version: String::new(),
            mc: "1.21.4".into(),
            memory_gb: 4,
            gc: Gc::G1,
            tab: true,
            last_launch: None,
            mods: Vec::new(),
        }
    }

    #[test]
    fn removes_demo_data_once() {
        let server = |address: &str, build| Server {
            address: address.into(),
            pinned: true,
            build,
        };
        // Файл, в котором после первой очистки остался старый набор.
        let mut library = Library {
            version: 1,
            builds: vec![
                build(4, "Create Industry", "Технические"),
                build(5, "Survival", "Основные"),
                build(6, "Snapshot Lab", "Основные"),
                build(7, "SkyBlock", "Серверные"),
                build(8, "PvP", "Серверные"),
                build(9, "Новая сборка", "Оптимизация"),
            ],
            groups: ["Оптимизация", "Технические", "Мои"]
                .map(String::from)
                .to_vec(),
            servers: vec![server("example.com", 9), server("my.server", 4)],
            ..Library::default()
        };
        migrate(&mut library);
        assert_eq!(library.builds.len(), 1);
        assert_eq!(library.builds[0].name, "Новая сборка");
        assert_eq!(library.builds[0].group, "");
        assert_eq!(library.groups, ["Мои"]);
        assert_eq!(library.servers.len(), 1);
        assert_eq!(library.servers[0].build, 9);
        // Позже пользователь может сам добавить такой же адрес.
        library.servers[0].address = "example.com".into();
        migrate(&mut library);
        assert_eq!(library.servers.len(), 1);
    }
}
