use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::backend::modrinth::{self, Located};
use crate::backend::{files, safe_name};
use crate::model::{Kind, Loader};

#[derive(Debug, Clone)]
pub struct Request {
    pub instance: PathBuf,
    pub target: PathBuf,
    pub name: String,
    pub mc: String,
    pub loader: Loader,
    pub loader_version: String,
    pub settings: bool,
    pub worlds: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub linked: usize,
    pub bundled: usize,
}

#[derive(Debug, Default)]
struct Plan {
    content: Vec<(String, PathBuf, String)>,
    overrides: Vec<(String, PathBuf)>,
}

pub fn default_target(folder: &Path, name: &str) -> PathBuf {
    let stem = safe_name(name);
    let mut target = folder.join(format!("{stem}.mrpack"));
    let mut number = 2;
    while target.exists() {
        target = folder.join(format!("{stem} ({number}).mrpack"));
        number += 1;
    }
    target
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let inside = format!("{prefix}/{name}");
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), &inside, out)?;
        } else if kind.is_file() && name != "session.lock" {
            out.push((inside, entry.path()));
        }
    }
    Ok(())
}

fn plan(request: &Request) -> io::Result<Plan> {
    let mut plan = Plan::default();
    for kind in Kind::CONTENT {
        let folder = kind.folder();
        let dir = request.instance.join(folder);
        for (name, enabled) in files::scan(&dir, kind.extension())? {
            if enabled {
                let path = dir.join(&name);
                let hash = files::sha512(&fs::read(&path)?);
                plan.content.push((format!("{folder}/{name}"), path, hash));
            }
        }
    }
    for folder in ["resourcepacks", "shaderpacks", "datapacks"] {
        let dir = request.instance.join(folder);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let inside = format!("{folder}/{name}");
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), &inside, &mut plan.overrides)?;
            } else if request.settings && folder == "shaderpacks" && name.ends_with(".txt") {
                plan.overrides.push((inside, entry.path()));
            }
        }
    }
    if request.settings {
        walk(
            &request.instance.join("config"),
            "config",
            &mut plan.overrides,
        )?;
        let options = request.instance.join("options.txt");
        if options.is_file() {
            plan.overrides.push(("options.txt".into(), options));
        }
    }
    if request.worlds {
        walk(
            &request.instance.join("saves"),
            "saves",
            &mut plan.overrides,
        )?;
    }
    Ok(plan)
}

fn index(request: &Request, files: Vec<serde_json::Value>) -> serde_json::Value {
    let mut dependencies = serde_json::Map::new();
    dependencies.insert("minecraft".into(), request.mc.clone().into());
    let loader = match request.loader {
        Loader::Fabric => Some("fabric-loader"),
        Loader::NeoForge => Some("neoforge"),
        Loader::Vanilla => None,
    };
    if let Some(loader) = loader {
        dependencies.insert(loader.into(), request.loader_version.clone().into());
    }
    serde_json::json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1.0.0",
        "name": request.name,
        "files": files,
        "dependencies": dependencies,
    })
}

fn pack(
    request: &Request,
    plan: &Plan,
    located: &HashMap<String, Located>,
    target: &Path,
) -> Result<Summary, String> {
    let failed = |e: &dyn std::fmt::Display| {
        trf!(
            "Не удалось записать архив: {e}",
            "Couldn't write the archive: {e}"
        )
    };
    let mut linked = Vec::new();
    let mut bundled: Vec<&(String, PathBuf, String)> = Vec::new();
    for item in &plan.content {
        match located.get(&item.2) {
            Some(found) => linked.push(serde_json::json!({
                "path": item.0,
                "hashes": { "sha1": found.sha1, "sha512": item.2 },
                "downloads": [found.url],
                "fileSize": found.size,
            })),
            None => bundled.push(item),
        }
    }
    let summary = Summary {
        linked: linked.len(),
        bundled: bundled.len(),
    };

    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    let file = fs::File::create(target).map_err(|e| failed(&e))?;
    let mut zip = ZipWriter::new(file);
    zip.start_file("modrinth.index.json", options)
        .map_err(|e| failed(&e))?;
    serde_json::to_writer_pretty(&mut zip, &index(request, linked)).map_err(|e| failed(&e))?;

    let sources = bundled
        .iter()
        .map(|item| (&item.0, &item.1))
        .chain(plan.overrides.iter().map(|item| (&item.0, &item.1)));
    for (inside, path) in sources {
        zip.start_file(format!("overrides/{inside}"), options)
            .map_err(|e| failed(&e))?;
        let mut source = fs::File::open(path).map_err(|e| failed(&e))?;
        io::copy(&mut source, &mut zip).map_err(|e| failed(&e))?;
    }
    zip.finish().map_err(|e| failed(&e))?;
    Ok(summary)
}

fn write(
    request: &Request,
    plan: &Plan,
    located: &HashMap<String, Located>,
) -> Result<Summary, String> {
    let mut partial = request.target.clone().into_os_string();
    partial.push(".part");
    let partial = PathBuf::from(partial);
    let result = pack(request, plan, located, &partial).and_then(|summary| {
        fs::rename(&partial, &request.target).map_err(|e| {
            trf!(
                "Не удалось сохранить архив: {e}",
                "Couldn't save the archive: {e}"
            )
        })?;
        Ok(summary)
    });
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}

pub async fn export(request: Request) -> Result<Summary, String> {
    if request.target.starts_with(&request.instance) {
        return Err(tr!(
            "Сохраните архив вне папки сборки",
            "Save the archive outside the build folder"
        )
        .into());
    }
    let (request, plan) = tokio::task::spawn_blocking(move || {
        let plan = plan(&request);
        (request, plan)
    })
    .await
    .map_err(|e| e.to_string())?;
    let plan = plan.map_err(|e| {
        trf!(
            "Не удалось прочитать файлы сборки: {e}",
            "Couldn't read the build files: {e}"
        )
    })?;
    let hashes: Vec<String> = plan.content.iter().map(|item| item.2.clone()).collect();
    let located = modrinth::locate(hashes).await?;
    tokio::task::spawn_blocking(move || write(&request, &plan, &located))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    fn put(path: PathBuf, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn links_known_files_and_bundles_the_rest() {
        let base = std::env::temp_dir().join(format!("tessera-export-{}", std::process::id()));
        let instance = base.join("instance");
        put(instance.join("mods/known.jar"), "known");
        put(instance.join("mods/own.jar"), "own");
        put(instance.join("mods/off.jar.disabled"), "off");
        put(instance.join("config/a.toml"), "a");
        put(instance.join("options.txt"), "fov:1");
        put(instance.join("saves/World/level.dat"), "w");
        let request = Request {
            target: default_target(&base, "Моя: сборка"),
            instance,
            name: "Моя сборка".into(),
            mc: "1.21.4".into(),
            loader: Loader::Fabric,
            loader_version: "0.16.10".into(),
            settings: true,
            worlds: false,
        };
        let plan = plan(&request).unwrap();
        let located = HashMap::from([(
            files::sha512(b"known"),
            Located {
                url: "https://cdn.modrinth.com/known.jar".into(),
                sha1: "11".into(),
                size: 5,
            },
        )]);
        let summary = write(&request, &plan, &located).unwrap();
        assert_eq!(
            summary,
            Summary {
                linked: 1,
                bundled: 1
            }
        );

        let mut zip = zip::ZipArchive::new(fs::File::open(&request.target).unwrap()).unwrap();
        let mut names: Vec<String> = zip.file_names().map(str::to_string).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "modrinth.index.json",
                "overrides/config/a.toml",
                "overrides/mods/own.jar",
                "overrides/options.txt",
            ]
        );
        let mut text = String::new();
        zip.by_name("modrinth.index.json")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        let index: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(index["files"][0]["path"], "mods/known.jar");
        assert_eq!(index["dependencies"]["fabric-loader"], "0.16.10");
        assert!(
            default_target(&base, "Моя: сборка")
                .to_string_lossy()
                .contains("(2)")
        );
        let unpacked = base.join("unpacked");
        crate::backend::mrpack::unpack(&request.target, &unpacked).unwrap();
        assert!(unpacked.join("mods/own.jar").is_file());
        fs::remove_dir_all(base).unwrap();
    }
}
