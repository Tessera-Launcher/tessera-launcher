use std::collections::HashMap;

use super::{Project, Version, api, get};
use crate::backend::{files, net};
use crate::model::{InstalledMod, Kind};

#[derive(Debug, Clone)]
pub struct Located {
    pub url: String,
    pub sha1: String,
    pub size: u64,
}

pub async fn locate(hashes: Vec<String>) -> Result<HashMap<String, Located>, String> {
    if hashes.is_empty() {
        return Ok(HashMap::new());
    }
    let client = net::client()?;
    let request = client
        .post(format!("{}/version_files", api()))
        .json(&serde_json::json!({ "hashes": hashes, "algorithm": "sha512" }));
    let body = net::bytes(request)
        .await
        .map_err(|e| format!("Modrinth: {e}"))?;
    let versions: HashMap<String, Version> = serde_json::from_slice(&body).map_err(|e| {
        trf!(
            "Modrinth прислал непонятный ответ: {e}",
            "Modrinth sent an unreadable reply: {e}"
        )
    })?;
    Ok(versions
        .into_iter()
        .filter_map(|(hash, version)| {
            let file = version
                .files
                .into_iter()
                .find(|f| f.hashes.sha512.eq_ignore_ascii_case(&hash))?;
            let found = Located {
                url: file.url,
                sha1: file.hashes.sha1,
                size: file.size,
            };
            (!found.sha1.is_empty()).then_some((hash, found))
        })
        .collect())
}

pub async fn identify(
    kind: Kind,
    dir: std::path::PathBuf,
    names: Vec<String>,
) -> Vec<(String, InstalledMod)> {
    let mut found = try_identify(dir, names).await.unwrap_or_default();
    for (_, item) in &mut found {
        item.kind = kind;
    }
    found
}

async fn try_identify(
    dir: std::path::PathBuf,
    names: Vec<String>,
) -> Result<Vec<(String, InstalledMod)>, String> {
    let mut hashes = Vec::new();
    for name in names {
        if let Some(bytes) = files::read(&dir, &name).await {
            hashes.push((files::sha512(&bytes), name, bytes.len() as u64));
        }
    }
    if hashes.is_empty() {
        return Ok(Vec::new());
    }
    let client = net::client()?;
    let request = client
        .post(format!("{}/version_files", api()))
        .json(&serde_json::json!({
            "hashes": hashes.iter().map(|h| &h.0).collect::<Vec<_>>(),
            "algorithm": "sha512",
        }));
    let body = net::bytes(request).await?;
    let versions: HashMap<String, Version> =
        serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    if versions.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&String> = versions.values().map(|v| &v.project_id).collect();
    let ids = serde_json::to_string(&ids).map_err(|e| e.to_string())?;
    let projects: Vec<Project> = get(&client, "/projects", &[("ids", ids)]).await?;

    let mut found = Vec::new();
    for (hash, name, size) in hashes {
        let Some(version) = versions.get(&hash) else {
            continue;
        };
        let Some(project) = projects.iter().find(|p| p.id == version.project_id) else {
            continue;
        };
        let item = InstalledMod {
            kind: Kind::Mod,
            icon_url: Some(project.icon_url.clone().unwrap_or_default()),
            slug: project.slug.clone(),
            name: project.title.clone(),
            author: String::new(),
            description: project.description.clone(),
            version: version.version_number.clone(),
            size,
            downloads: project.downloads,
            file: Some(name.clone()),
            enabled: true,
            categories: project.categories.clone(),
        };
        found.push((name, item));
    }
    Ok(found)
}

pub async fn icon_urls(slugs: Vec<String>) -> Vec<(String, String)> {
    let Ok(client) = net::client() else {
        return Vec::new();
    };
    let Ok(ids) = serde_json::to_string(&slugs) else {
        return Vec::new();
    };
    let projects: Vec<Project> = get(&client, "/projects", &[("ids", ids)])
        .await
        .unwrap_or_default();
    projects
        .into_iter()
        .map(|p| (p.slug, p.icon_url.unwrap_or_default()))
        .collect()
}
