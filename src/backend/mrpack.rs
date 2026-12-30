use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use serde::Deserialize;

use crate::backend::folders;
use crate::backend::{files, modrinth, net, worker};
use crate::model::Loader;

const HOSTS: [&str; 4] = [
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "gitlab.com",
];
const INDEX_LIMIT: u64 = 8 << 20;
const UNPACKED_LIMIT: u64 = 4 << 30;
const PARALLEL: usize = 6;

#[derive(Debug, Clone)]
pub enum Source {
    File(PathBuf),
    Project(String),
}

#[derive(Debug, Clone)]
pub struct Imported {
    pub name: String,
    pub mc: String,
    pub loader: Loader,
    pub loader_version: String,
    pub folder: PathBuf,
}

#[derive(Debug, Clone)]
pub enum ImportEvent {
    Progress(String),
    Done(Result<Imported, String>),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Index {
    format_version: u32,
    game: String,
    name: String,
    #[serde(default)]
    files: Vec<PackFile>,
    dependencies: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
struct PackFile {
    path: String,
    hashes: Hashes,
    #[serde(default)]
    env: Option<Env>,
    downloads: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Hashes {
    sha512: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Env {
    client: String,
}

fn safe_relative(path: &str) -> Option<PathBuf> {
    if path.is_empty() || path.contains(['\\', ':']) {
        return None;
    }
    let path = Path::new(path);
    path.components()
        .all(|part| matches!(part, Component::Normal(_)))
        .then(|| path.to_path_buf())
}

fn allowed(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| {
        url.scheme() == "https" && url.host_str().is_some_and(|h| HOSTS.contains(&h))
    })
}

fn target(index: &Index) -> Result<(String, Loader, String), String> {
    if index.format_version != 1 || index.game != "minecraft" {
        return Err(tr!(
            "Этот формат сборки не поддерживается",
            "This pack format isn't supported"
        )
        .into());
    }
    let dependencies = &index.dependencies;
    let mc = dependencies
        .get("minecraft")
        .ok_or(tr!(
            "В сборке не указана версия Minecraft",
            "The pack doesn't name a Minecraft version"
        ))?
        .clone();
    if let Some(version) = dependencies.get("fabric-loader") {
        Ok((mc, Loader::Fabric, version.clone()))
    } else if let Some(version) = dependencies.get("neoforge") {
        Ok((mc, Loader::NeoForge, version.clone()))
    } else if dependencies.contains_key("forge") || dependencies.contains_key("quilt-loader") {
        Err(tr!(
            "Сборки на Forge и Quilt пока не поддерживаются",
            "Forge and Quilt packs aren't supported yet"
        )
        .into())
    } else {
        Ok((mc, Loader::Vanilla, String::new()))
    }
}

pub(crate) fn unpack(archive: &Path, folder: &Path) -> Result<Index, String> {
    let broken = |e: &dyn std::fmt::Display| {
        trf!(
            "Не удалось прочитать .mrpack: {e}",
            "Couldn't read the .mrpack: {e}"
        )
    };
    let file = fs::File::open(archive).map_err(|e| broken(&e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| broken(&e))?;

    let mut text = String::new();
    zip.by_name("modrinth.index.json")
        .map_err(|_| {
            tr!(
                "Это не сборка Modrinth: нет modrinth.index.json",
                "Not a Modrinth pack: modrinth.index.json is missing"
            )
            .to_string()
        })?
        .take(INDEX_LIMIT)
        .read_to_string(&mut text)
        .map_err(|e| broken(&e))?;
    let index: Index = serde_json::from_str(&text).map_err(|e| broken(&e))?;
    target(&index)?;

    let mut left = UNPACKED_LIMIT;
    for prefix in ["overrides/", "client-overrides/"] {
        for at in 0..zip.len() {
            let mut entry = zip.by_index(at).map_err(|e| broken(&e))?;
            let Some(rest) = entry.name().strip_prefix(prefix).map(str::to_string) else {
                continue;
            };
            if rest.is_empty() || entry.is_dir() {
                continue;
            }
            let relative = safe_relative(&rest)
                .ok_or_else(|| trf!("Подозрительный путь: {rest}", "Suspicious path: {rest}"))?;
            let path = folder.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out = fs::File::create(&path).map_err(|e| e.to_string())?;
            let written =
                io::copy(&mut (&mut entry).take(left + 1), &mut out).map_err(|e| broken(&e))?;
            left = left.checked_sub(written).ok_or(tr!(
                "Сборка слишком большая после распаковки",
                "The pack is too large once unpacked"
            ))?;
        }
    }
    Ok(index)
}

async fn fetch(client: reqwest::Client, file: PackFile, folder: PathBuf) -> Result<(), String> {
    let relative = safe_relative(&file.path)
        .ok_or_else(|| trf!("Подозрительный путь: {}", "Suspicious path: {}", file.path))?;
    let mut failure = trf!(
        "{}: нет разрешённых ссылок",
        "{}: no allowed download links",
        file.path
    );
    for url in file.downloads.iter().filter(|url| allowed(url)) {
        match net::bytes(client.get(url)).await {
            Ok(bytes) if files::sha512(&bytes).eq_ignore_ascii_case(&file.hashes.sha512) => {
                let path = folder.join(&relative);
                if let Some(parent) = path.parent() {
                    tokio::fs::create_dir_all(parent)
                        .await
                        .map_err(|e| e.to_string())?;
                }
                return tokio::fs::write(path, bytes)
                    .await
                    .map_err(|e| e.to_string());
            }
            Ok(_) => failure = trf!("{}: SHA-512 не совпал", "{}: SHA-512 mismatch", file.path),
            Err(error) => failure = format!("{}: {error}", file.path),
        }
    }
    Err(failure)
}

async fn run(
    source: Source,
    folder: &Path,
    sender: &UnboundedSender<ImportEvent>,
) -> Result<Imported, String> {
    let report = |text: String| {
        let _ = sender.unbounded_send(ImportEvent::Progress(text));
    };
    tokio::fs::create_dir_all(folder)
        .await
        .map_err(|e| e.to_string())?;
    let archive = match source {
        Source::File(path) => path,
        Source::Project(slug) => {
            report(tr!("Скачиваем сборку…", "Downloading the pack…").into());
            let path = folder.join(".download.mrpack");
            modrinth::download_pack(&slug, &path).await?;
            path
        }
    };

    report(tr!("Распаковка…", "Unpacking…").into());
    let (from, to) = (archive.clone(), folder.to_path_buf());
    let index = tokio::task::spawn_blocking(move || unpack(&from, &to))
        .await
        .map_err(|e| e.to_string())??;
    let (mc, loader, loader_version) = target(&index)?;

    let wanted: Vec<PackFile> = index
        .files
        .iter()
        .filter(|f| f.env.as_ref().is_none_or(|e| e.client != "unsupported"))
        .cloned()
        .collect();
    let client = net::client()?;
    let mut done = 0;
    for group in wanted.chunks(PARALLEL) {
        report(trf!(
            "Скачано файлов: {done} из {}",
            "Files downloaded: {done} of {}",
            wanted.len()
        ));
        let tasks: Vec<_> = group
            .iter()
            .map(|file| tokio::spawn(fetch(client.clone(), file.clone(), folder.to_path_buf())))
            .collect();
        for task in tasks {
            task.await.map_err(|e| e.to_string())??;
            done += 1;
        }
    }
    let _ = tokio::fs::remove_file(folder.join(".download.mrpack")).await;

    Ok(Imported {
        name: index.name.trim().chars().take(40).collect(),
        mc,
        loader,
        loader_version,
        folder: folder.to_path_buf(),
    })
}

pub fn import(source: Source) -> UnboundedReceiver<ImportEvent> {
    worker(move |sender| async move {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let root = folders::builds();
        let _ = tokio::fs::create_dir_all(&root).await;
        let folder = root.join(format!("import-{stamp}"));
        let result = run(source, &folder, &sender).await;
        if result.is_err() {
            let _ = tokio::fs::remove_dir_all(&folder).await;
        }
        let _ = sender.unbounded_send(ImportEvent::Done(result));
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn pack(path: &Path, entries: &[(&str, &str)]) {
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, body) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    const INDEX: &str = r#"{"formatVersion":1,"game":"minecraft","name":"Pack","versionId":"1",
        "files":[],"dependencies":{"minecraft":"1.21.4","fabric-loader":"0.16.10"}}"#;

    #[test]
    fn unpacks_overrides_in_order() {
        let base = std::env::temp_dir().join(format!("tessera-pack-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let archive = base.join("a.mrpack");
        pack(
            &archive,
            &[
                ("modrinth.index.json", INDEX),
                ("overrides/config/a.txt", "common"),
                ("client-overrides/config/a.txt", "client"),
                ("server-overrides/config/b.txt", "server"),
            ],
        );
        let out = base.join("out");
        let index = unpack(&archive, &out).unwrap();
        assert_eq!(
            target(&index).unwrap(),
            ("1.21.4".into(), Loader::Fabric, "0.16.10".into())
        );
        assert_eq!(
            fs::read_to_string(out.join("config/a.txt")).unwrap(),
            "client"
        );
        assert!(!out.join("config/b.txt").exists());

        pack(
            &archive,
            &[
                ("modrinth.index.json", INDEX),
                ("overrides/../../evil", "x"),
            ],
        );
        assert!(unpack(&archive, &out).is_err());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn rejects_unsafe_sources() {
        for bad in ["../a", "/a", "a/../../b", "C:/a", "a\\b", ""] {
            assert!(safe_relative(bad).is_none(), "{bad}");
        }
        assert!(safe_relative("mods/a.jar").is_some());
        assert!(allowed("https://cdn.modrinth.com/data/x.jar"));
        assert!(!allowed("http://cdn.modrinth.com/data/x.jar"));
        assert!(!allowed("https://example.com/x.jar"));
        assert!(!allowed("https://cdn.modrinth.com.evil.org/x.jar"));
    }
}
