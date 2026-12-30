use std::path::Path;

use super::compat::{latest, newest};
use super::{Project, Version, VersionFile, get};
use crate::backend::{files, net};
use crate::model::{InstalledMod, Kind, Loader};

pub async fn download_pack(slug: &str, target: &Path) -> Result<(), String> {
    let client = net::client()?;
    let versions: Vec<Version> = get(
        &client,
        &format!("/project/{slug}/version"),
        &[("loaders", "[\"fabric\",\"neoforge\"]".to_string())],
    )
    .await?;
    let version = newest(versions).ok_or(tr!(
        "У сборки нет версии на Fabric или NeoForge",
        "The pack has no Fabric or NeoForge version"
    ))?;
    let file = version
        .files
        .iter()
        .find(|f| f.primary)
        .or_else(|| version.files.first())
        .ok_or(tr!(
            "У версии сборки нет файлов",
            "The pack version has no files"
        ))?;
    let bytes = net::bytes(client.get(&file.url)).await?;
    if !files::sha512(&bytes).eq_ignore_ascii_case(&file.hashes.sha512) {
        return Err(tr!(
            "Скачанная сборка повреждена: SHA-512 не совпал",
            "The downloaded pack is damaged: SHA-512 mismatch"
        )
        .into());
    }
    tokio::fs::write(target, bytes)
        .await
        .map_err(|e| e.to_string())
}

async fn download(
    client: &reqwest::Client,
    file: &VersionFile,
    dir: &Path,
    extension: &str,
) -> Result<(), String> {
    if !files::safe_file_name(&file.filename, extension) {
        return Err(trf!(
            "Подозрительное имя файла: {}",
            "Suspicious file name: {}",
            file.filename
        ));
    }
    let target = dir.join(&file.filename);
    let matches = |bytes: &[u8]| files::sha512(bytes).eq_ignore_ascii_case(&file.hashes.sha512);
    if tokio::fs::read(&target).await.is_ok_and(|b| matches(&b)) {
        return Ok(());
    }

    let bytes = net::bytes(client.get(&file.url))
        .await
        .map_err(|e| format!("{}: {e}", file.filename))?;
    if !matches(&bytes) {
        return Err(trf!(
            "{}: SHA-512 не совпал",
            "{}: SHA-512 mismatch",
            file.filename
        ));
    }

    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|e| e.to_string())?;
    let partial = dir.join(format!("{}.part", file.filename));
    tokio::fs::write(&partial, &bytes)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::rename(&partial, &target)
        .await
        .map_err(|e| e.to_string())
}

pub async fn install(
    wanted: Vec<(Kind, String)>,
    present: Vec<(Kind, String)>,
    loader: Loader,
    mc: String,
    instance: std::path::PathBuf,
) -> Result<Vec<InstalledMod>, String> {
    let client = net::client()?;
    let mut queue: Vec<(Kind, String, bool)> = wanted
        .into_iter()
        .map(|(kind, slug)| (kind, slug, true))
        .collect();
    if queue.iter().any(|item| item.0 == Kind::Shader) {
        queue.push((Kind::Mod, "iris".into(), false));
    }
    let mut seen: Vec<(Kind, String)> = Vec::new();
    let mut result = Vec::new();

    while let Some((kind, key, requested)) = queue.pop() {
        let project: Project = get(&client, &format!("/project/{key}"), &[]).await?;
        let identity = (kind, project.id.clone());
        if seen.contains(&identity)
            || (!requested && present.contains(&(kind, project.slug.clone())))
        {
            continue;
        }
        seen.push(identity);

        let version = latest(&client, &project.id, kind, loader, &mc).await?;
        debug_assert_eq!(version.project_id, project.id);
        let file = version
            .files
            .iter()
            .find(|f| f.primary)
            .or_else(|| version.files.first())
            .ok_or_else(|| {
                trf!(
                    "{}: у версии нет файлов",
                    "{}: the version has no files",
                    project.title
                )
            })?;
        let dir = instance.join(kind.folder());
        download(&client, file, &dir, kind.extension()).await?;

        if kind == Kind::Mod {
            for dependency in &version.dependencies {
                if dependency.dependency_type == "required"
                    && let Some(id) = &dependency.project_id
                {
                    queue.push((Kind::Mod, id.clone(), false));
                }
            }
        }

        result.push(InstalledMod {
            kind,
            icon_url: Some(project.icon_url.unwrap_or_default()),
            slug: project.slug,
            name: project.title,
            author: String::new(),
            description: project.description,
            version: version.version_number,
            size: file.size,
            downloads: project.downloads,
            file: Some(file.filename.clone()),
            enabled: true,
            categories: project.categories,
        });
    }
    Ok(result)
}
