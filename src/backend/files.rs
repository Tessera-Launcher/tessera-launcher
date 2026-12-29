use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lighty_launcher::prelude::AppState;
use sha2::{Digest, Sha512};

use crate::model::Kind;

pub fn instance_name(build: u64) -> String {
    format!("build-{build}")
}

pub fn instance_dir(build: u64) -> PathBuf {
    AppState::data_dir().join(instance_name(build))
}

pub fn content_dir(build: u64, kind: Kind) -> PathBuf {
    instance_dir(build).join(kind.folder())
}

pub fn safe_file_name(name: &str, extension: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':'])
        && name.ends_with(extension)
}

fn disabled(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".disabled");
    PathBuf::from(name)
}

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

pub const LOCAL: &str = "file:";

pub fn is_local(slug: &str) -> bool {
    slug.starts_with(LOCAL)
}

pub fn scan(dir: &Path, extension: &str) -> io::Result<Vec<(String, bool)>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found: Vec<(String, bool)> = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !entry.path().is_file() {
            continue;
        }
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let (name, enabled) = match name.strip_suffix(".disabled") {
            Some(base) => (base.to_string(), false),
            None => (name, true),
        };
        if !safe_file_name(&name, extension) {
            continue;
        }
        match found.iter_mut().find(|f| f.0 == name) {
            Some(same) => same.1 |= enabled,
            None => found.push((name, enabled)),
        }
    }
    found.sort();
    Ok(found)
}

fn worlds(instance: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(instance.join("saves"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
}

fn sync_worlds(instance: &Path) -> io::Result<()> {
    let source = instance.join(Kind::DataPack.folder());
    let packs = scan(&source, Kind::DataPack.extension())?;
    for world in worlds(instance) {
        for (name, enabled) in &packs {
            let dir = world.join("datapacks");
            let target = dir.join(name);
            if !enabled {
                remove(&dir, name)?;
                continue;
            }
            let size = |path: &Path| fs::metadata(path).map(|m| m.len()).ok();
            if size(&target) != size(&source.join(name)) {
                fs::create_dir_all(&dir)?;
                fs::copy(source.join(name), target)?;
            }
        }
    }
    Ok(())
}

pub fn apply_datapacks(build: u64) -> io::Result<()> {
    sync_worlds(&instance_dir(build))
}

pub fn remove_content(build: u64, kind: Kind, file: &str) -> io::Result<()> {
    remove(&content_dir(build, kind), file)?;
    if kind == Kind::DataPack {
        for world in worlds(&instance_dir(build)) {
            remove(&world.join("datapacks"), file)?;
        }
    }
    Ok(())
}

pub async fn read(dir: &Path, file: &str) -> Option<Vec<u8>> {
    let on = dir.join(file);
    match tokio::fs::read(&on).await {
        Ok(bytes) => Some(bytes),
        Err(_) => tokio::fs::read(disabled(&on)).await.ok(),
    }
}

pub fn sha512(bytes: &[u8]) -> String {
    Sha512::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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
    fn scans_mods_folder() {
        let dir = std::env::temp_dir().join(format!("tessera-scan-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for name in ["b.jar", "a.jar.disabled", "c.jar.part", "readme.txt"] {
            fs::write(dir.join(name), b"x").unwrap();
        }
        assert_eq!(
            scan(&dir, ".jar").unwrap(),
            [("a.jar".to_string(), false), ("b.jar".to_string(), true)]
        );
        assert!(scan(&dir.join("missing"), ".jar").unwrap().is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn copies_datapacks_into_worlds() {
        let dir = std::env::temp_dir().join(format!("tessera-worlds-{}", std::process::id()));
        fs::create_dir_all(dir.join("saves/World")).unwrap();
        fs::create_dir_all(dir.join("datapacks")).unwrap();
        fs::write(dir.join("datapacks/a.zip"), b"x").unwrap();
        sync_worlds(&dir).unwrap();
        assert!(dir.join("saves/World/datapacks/a.zip").exists());
        set_enabled(&dir.join("datapacks"), "a.zip", false).unwrap();
        sync_worlds(&dir).unwrap();
        assert!(!dir.join("saves/World/datapacks/a.zip").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rejects_paths() {
        assert!(safe_file_name("sodium-0.6.jar", ".jar"));
        for bad in [
            "../a.jar",
            "a/b.jar",
            "C:\\a.jar",
            ".hidden.jar",
            "a.exe",
            "",
        ] {
            assert!(!safe_file_name(bad, ".jar"), "{bad}");
        }
    }
}
