use std::collections::HashMap;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

use serde::Deserialize;

use crate::backend::{files, net};
use crate::model::{InstalledMod, Kind, Loader};

const API: &str = "https://api.modrinth.com/v2";

fn api() -> String {
    std::env::var("TESSERA_MODRINTH_URL").unwrap_or_else(|_| API.into())
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hit {
    #[allow(dead_code)]
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub author: String,
    pub description: String,
    pub downloads: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<Hit>,
    total_hits: u32,
}

#[derive(Debug, Deserialize)]
struct Project {
    id: String,
    slug: String,
    title: String,
    description: String,
    downloads: u64,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    icon_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Version {
    project_id: String,
    version_number: String,
    #[serde(default)]
    version_type: String,
    files: Vec<VersionFile>,
    #[serde(default)]
    dependencies: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
struct VersionFile {
    url: String,
    filename: String,
    size: u64,
    #[serde(default)]
    primary: bool,
    hashes: Hashes,
}

#[derive(Debug, Deserialize)]
struct Hashes {
    sha512: String,
    #[serde(default)]
    sha1: String,
}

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
    let versions: HashMap<String, Version> = serde_json::from_slice(&body)
        .map_err(|e| format!("Modrinth прислал непонятный ответ: {e}"))?;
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

#[derive(Debug, Deserialize)]
struct Dependency {
    project_id: Option<String>,
    dependency_type: String,
}

async fn get<T: serde::de::DeserializeOwned>(
    client: &reqwest::Client,
    path: &str,
    query: &[(&str, String)],
) -> Result<T, String> {
    let mut url = reqwest::Url::parse(&format!("{}{path}", api())).map_err(|e| e.to_string())?;
    if !query.is_empty() {
        url.query_pairs_mut()
            .extend_pairs(query.iter().map(|(k, v)| (*k, v.as_str())));
    }
    let body = net::bytes(client.get(url))
        .await
        .map_err(|e| format!("Modrinth: {e}"))?;
    serde_json::from_slice(&body).map_err(|e| format!("Modrinth прислал непонятный ответ: {e}"))
}

#[derive(Debug, Clone)]
pub struct Search {
    pub kind: Kind,
    pub text: String,
    pub loader: Loader,
    pub mc: String,
    pub include: Vec<&'static str>,
    pub exclude: Vec<&'static str>,
    pub client: bool,
    pub server: bool,
    pub index: &'static str,
    pub offset: u32,
}

#[derive(Debug, Clone)]
pub struct Found {
    pub hits: Vec<Hit>,
    pub next: Option<u32>,
}

pub const PAGE: usize = 20;
const BATCH: u32 = 40;
const ROUNDS: u32 = 5;

fn version_loader(kind: Kind, loader: Loader) -> &'static str {
    match kind {
        Kind::Mod | Kind::Modpack => loader.slug(),
        Kind::ResourcePack => "minecraft",
        Kind::Shader => "iris",
        Kind::DataPack => "datapack",
    }
}

fn facets(search: &Search) -> Vec<Vec<String>> {
    let one = |facet: &str| vec![facet.to_string()];
    let mut facets = match search.kind {
        Kind::Mod => vec![
            one("project_type:mod"),
            vec![format!("categories:{}", search.loader.slug())],
        ],
        Kind::ResourcePack => vec![one("project_type:resourcepack")],
        Kind::Shader => vec![one("project_type:shader"), one("categories:iris")],
        Kind::DataPack => vec![one("categories:datapack")],
        Kind::Modpack => vec![
            one("project_type:modpack"),
            vec!["categories:fabric".into(), "categories:neoforge".into()],
        ],
    };
    if search.kind != Kind::Modpack {
        facets.push(vec![format!("versions:{}", search.mc)]);
    }
    facets.extend(
        search
            .include
            .iter()
            .map(|c| vec![format!("categories:{c}")]),
    );
    facets.extend(
        search
            .exclude
            .iter()
            .map(|c| vec![format!("categories!={c}")]),
    );
    let environment = matches!(search.kind, Kind::Mod | Kind::Modpack);
    for (wanted, side) in [
        (search.client, "client_side"),
        (search.server, "server_side"),
    ] {
        if wanted && environment {
            facets.push(vec![format!("{side}:required"), format!("{side}:optional")]);
        }
    }
    facets
}

pub async fn search(search: Search) -> Result<Found, String> {
    let client = net::client()?;
    let facets = serde_json::to_string(&facets(&search)).map_err(|e| e.to_string())?;
    let mut offset = search.offset;
    let mut hits = Vec::with_capacity(PAGE);

    for _ in 0..ROUNDS {
        let response: SearchResponse = get(
            &client,
            "/search",
            &[
                ("query", search.text.clone()),
                ("facets", facets.clone()),
                ("index", search.index.to_string()),
                ("offset", offset.to_string()),
                ("limit", BATCH.to_string()),
            ],
        )
        .await?;
        if response.hits.is_empty() {
            return Ok(Found { hits, next: None });
        }
        let total = response.total_hits;
        for group in response.hits.chunks(8) {
            let verdicts = if search.kind == Kind::Modpack {
                vec![true; group.len()]
            } else {
                let loader = version_loader(search.kind, search.loader);
                compatible(&client, group, loader, &search.mc).await
            };
            for (hit, fits) in group.iter().zip(verdicts) {
                offset += 1;
                if fits {
                    hits.push(hit.clone());
                }
                if hits.len() == PAGE {
                    let next = (offset < total).then_some(offset);
                    return Ok(Found { hits, next });
                }
            }
        }
        if offset >= total {
            return Ok(Found { hits, next: None });
        }
    }
    Ok(Found {
        hits,
        next: Some(offset),
    })
}

type Compatibility = HashMap<(String, &'static str, String), bool>;

static COMPATIBLE: LazyLock<Mutex<Compatibility>> = LazyLock::new(Mutex::default);

async fn supports(client: reqwest::Client, slug: String, loader: &'static str, mc: String) -> bool {
    let key = (slug, loader, mc);
    if let Some(known) = COMPATIBLE.lock().ok().and_then(|c| c.get(&key).copied()) {
        return known;
    }
    let versions: Result<Vec<serde::de::IgnoredAny>, String> = get(
        &client,
        &format!("/project/{}/version", key.0),
        &[
            ("loaders", format!("[\"{loader}\"]")),
            ("game_versions", format!("[\"{}\"]", key.2)),
            ("include_changelog", "false".to_string()),
        ],
    )
    .await;
    let Ok(versions) = versions else {
        return true;
    };
    let found = !versions.is_empty();
    if let Ok(mut cache) = COMPATIBLE.lock() {
        cache.insert(key, found);
    }
    found
}

async fn compatible(
    client: &reqwest::Client,
    hits: &[Hit],
    loader: &'static str,
    mc: &str,
) -> Vec<bool> {
    let checks: Vec<_> = hits
        .iter()
        .map(|hit| {
            tokio::spawn(supports(
                client.clone(),
                hit.slug.clone(),
                loader,
                mc.to_string(),
            ))
        })
        .collect();
    let mut verdicts = Vec::with_capacity(checks.len());
    for check in checks {
        verdicts.push(check.await.unwrap_or(true));
    }
    verdicts
}

async fn latest(
    client: &reqwest::Client,
    project: &str,
    kind: Kind,
    loader: Loader,
    mc: &str,
) -> Result<Version, String> {
    let versions: Vec<Version> = get(
        client,
        &format!("/project/{project}/version"),
        &[
            ("loaders", format!("[\"{}\"]", version_loader(kind, loader))),
            ("game_versions", format!("[\"{mc}\"]")),
        ],
    )
    .await?;
    newest(versions).ok_or_else(|| format!("{project}: нет версии для Minecraft {mc}"))
}

fn newest(mut versions: Vec<Version>) -> Option<Version> {
    let release = versions.iter().position(|v| v.version_type == "release");
    (!versions.is_empty()).then(|| versions.swap_remove(release.unwrap_or(0)))
}

pub async fn updates(
    installed: Vec<(Kind, String, String)>,
    loader: Loader,
    mc: String,
) -> Vec<(Kind, String, String)> {
    let Ok(client) = net::client() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (kind, slug, version) in installed {
        if files::is_local(&slug) {
            continue;
        }
        if let Ok(newest) = latest(&client, &slug, kind, loader, &mc).await
            && newest.version_number != version
        {
            found.push((kind, slug, newest.version_number));
        }
    }
    found
}

pub async fn download_pack(slug: &str, target: &Path) -> Result<(), String> {
    let client = net::client()?;
    let versions: Vec<Version> = get(
        &client,
        &format!("/project/{slug}/version"),
        &[("loaders", "[\"fabric\",\"neoforge\"]".to_string())],
    )
    .await?;
    let version = newest(versions).ok_or("У сборки нет версии на Fabric или NeoForge")?;
    let file = version
        .files
        .iter()
        .find(|f| f.primary)
        .or_else(|| version.files.first())
        .ok_or("У версии сборки нет файлов")?;
    let bytes = net::bytes(client.get(&file.url)).await?;
    if !files::sha512(&bytes).eq_ignore_ascii_case(&file.hashes.sha512) {
        return Err("Скачанная сборка повреждена: SHA-512 не совпал".into());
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
        return Err(format!("Подозрительное имя файла: {}", file.filename));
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
        return Err(format!("{}: SHA-512 не совпал", file.filename));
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
            .ok_or_else(|| format!("{}: у версии нет файлов", project.title))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_api_answers() {
        let hits: SearchResponse = serde_json::from_str(
            r#"{"hits":[{"project_id":"AANobbMI","slug":"sodium","title":"Sodium",
            "author":"jellysquid3","description":"d","downloads":5,"extra":1}],"total_hits":1}"#,
        )
        .unwrap();
        assert_eq!(hits.hits[0].slug, "sodium");

        let version: Version = serde_json::from_str(
            r#"{"project_id":"a","version_number":"1.0","files":[{"url":"u","filename":"a.jar",
            "size":1,"primary":true,"hashes":{"sha512":"00","sha1":"11"}}],
            "dependencies":[{"project_id":null,"dependency_type":"required"}]}"#,
        )
        .unwrap();
        assert!(version.files[0].primary);
    }
}
