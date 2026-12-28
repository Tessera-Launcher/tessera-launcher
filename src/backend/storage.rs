use std::fs;
use std::path::PathBuf;

use lighty_launcher::prelude::AppState;

use crate::model::Library;

fn path() -> PathBuf {
    AppState::data_dir().join("launcher.json")
}

/// Читает библиотеку. При первом запуске отдаёт стартовый набор.
/// Испорченный файл не затирается, а откладывается в сторону.
pub fn load() -> (Library, Option<String>) {
    let path = path();
    let Ok(text) = fs::read_to_string(&path) else {
        return (Library::starter(), None);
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
                Library::starter(),
                Some(format!(
                    "Настройки не прочитались ({error}). Старый файл сохранён как {}",
                    backup.display()
                )),
            )
        }
    }
}

/// Исправляет данные прошлых версий лаунчера.
fn migrate(library: &mut Library) {
    for build in &mut library.builds {
        // В стартовом наборе была несуществующая версия.
        if build.mc == "1.26.2" {
            build.mc = "26.2".into();
        }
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
