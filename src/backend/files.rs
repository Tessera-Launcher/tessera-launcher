//! Папка сборки и jar-файлы модов в ней.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lighty_launcher::prelude::AppState;

/// Имя сборки для lighty: от него зависит папка игры.
pub fn instance_name(build: u64) -> String {
    format!("build-{build}")
}

pub fn instance_dir(build: u64) -> PathBuf {
    AppState::data_dir().join(instance_name(build))
}

pub fn mods_dir(build: u64) -> PathBuf {
    instance_dir(build).join("mods")
}

/// Имя файла из сети не должно выводить за пределы папки mods.
pub fn safe_file_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':'])
        && name.ends_with(".jar")
}

fn disabled(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".disabled");
    PathBuf::from(name)
}

/// Выключенный мод остаётся в папке как `*.jar.disabled`.
pub fn set_enabled(dir: &Path, file: &str, enabled: bool) -> io::Result<()> {
    let on = dir.join(file);
    let off = disabled(&on);
    let (from, to) = if enabled { (off, on) } else { (on, off) };
    if from.exists() {
        fs::rename(from, to)?;
    }
    Ok(())
}

pub fn remove(dir: &Path, file: &str) -> io::Result<()> {
    let on = dir.join(file);
    for path in [disabled(&on), on] {
        match fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disable_enable_remove() {
        let dir = std::env::temp_dir().join(format!("tessera-files-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.jar"), b"x").unwrap();

        set_enabled(&dir, "a.jar", false).unwrap();
        assert!(dir.join("a.jar.disabled").exists() && !dir.join("a.jar").exists());
        set_enabled(&dir, "a.jar", true).unwrap();
        assert!(dir.join("a.jar").exists());
        remove(&dir, "a.jar").unwrap();
        assert!(!dir.join("a.jar").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rejects_paths() {
        assert!(safe_file_name("sodium-0.6.jar"));
        for bad in [
            "../a.jar",
            "a/b.jar",
            "C:\\a.jar",
            ".hidden.jar",
            "a.exe",
            "",
        ] {
            assert!(!safe_file_name(bad), "{bad}");
        }
    }
}
