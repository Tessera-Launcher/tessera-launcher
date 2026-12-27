//! Клиент Modrinth API v2: поиск, версии и скачивание с проверкой SHA-512.

use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha512};

use crate::backend::files;
use crate::model::{InstalledMod, Loader};

const API: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = concat!("Tessera/", env!("CARGO_PKG_VERSION"));

/// Адрес можно подменить переменной окружения (удобно для тестов).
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
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<Hit>,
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
}

#[derive(Debug, Deserialize)]
struct Version {
    project_id: String,
    version_number: String,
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
}

#[derive(Debug, Deserialize)]
struct Dependency {
    project_id: Option<String>,
    dependency_type: String,
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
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
    let response = client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| format!("Modrinth: {e}"))?;
    response
        .json()
        .await
        .map_err(|e| format!("Modrinth прислал непонятный ответ: {e}"))
}

#[derive(Debug, Clone)]
pub struct Search {
    pub text: String,
    pub loader: Loader,
    pub mc: String,
    pub category: Option<&'static str>,
    /// downloads, updated или relevance.
    pub index: &'static str,
}

pub async fn search(search: Search) -> Result<Vec<Hit>, String> {
    let mut facets = vec![
        vec!["project_type:mod".to_string()],
        vec![format!("categories:{}", search.loader.slug())],
        vec![format!("versions:{}", search.mc)],
    ];
    if let Some(category) = search.category {
        facets.push(vec![format!("categories:{category}")]);
    }
    let facets = serde_json::to_string(&facets).map_err(|e| e.to_string())?;

    let response: SearchResponse = get(
        &client()?,
        "/search",
        &[
            ("query", search.text),
            ("facets", facets),
            ("index", search.index.to_string()),
            ("limit", "40".to_string()),
        ],
    )
    .await?;
    Ok(response.hits)
}

async fn latest(
    client: &reqwest::Client,
    project: &str,
    loader: Loader,
    mc: &str,
) -> Result<Version, String> {
    let versions: Vec<Version> = get(
        client,
        &format!("/project/{project}/version"),
        &[
            ("loaders", format!("[\"{}\"]", loader.slug())),
            ("game_versions", format!("[\"{mc}\"]")),
        ],
    )
    .await?;
    // API отдаёт версии от новых к старым.
    versions
        .into_iter()
        .next()
        .ok_or_else(|| format!("{project}: нет версии для {} {mc}", loader.label()))
}

/// Номера свежих версий для модов, у которых есть обновление.
pub async fn updates(
    installed: Vec<(String, String)>,
    loader: Loader,
    mc: String,
) -> Vec<(String, String)> {
    let Ok(client) = client() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (slug, version) in installed {
        if let Ok(newest) = latest(&client, &slug, loader, &mc).await
            && newest.version_number != version
        {
            found.push((slug, newest.version_number));
        }
    }
    found
}

async fn download(client: &reqwest::Client, file: &VersionFile, dir: &Path) -> Result<(), String> {
    if !files::safe_file_name(&file.filename) {
        return Err(format!("Подозрительное имя файла: {}", file.filename));
    }
    let bytes = client
        .get(&file.url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    let actual: String = Sha512::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if !actual.eq_ignore_ascii_case(&file.hashes.sha512) {
        return Err(format!("{}: SHA-512 не совпал", file.filename));
    }

    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::write(dir.join(&file.filename), &bytes)
        .await
        .map_err(|e| e.to_string())
}

/// Скачивает мод и его обязательные зависимости в `dir`.
///
/// `present` — slug'и уже скачанных модов, их не трогаем
/// (кроме самих `wanted`: они всегда берутся свежими).
pub async fn install(
    wanted: Vec<String>,
    present: Vec<String>,
    loader: Loader,
    mc: String,
    dir: std::path::PathBuf,
) -> Result<Vec<InstalledMod>, String> {
    let client = client()?;
    let mut queue: Vec<(String, bool)> = wanted.into_iter().map(|slug| (slug, true)).collect();
    let mut seen: Vec<String> = Vec::new();
    let mut result = Vec::new();

    while let Some((key, requested)) = queue.pop() {
        let project: Project = get(&client, &format!("/project/{key}"), &[]).await?;
        if seen.contains(&project.id) || (!requested && present.contains(&project.slug)) {
            continue;
        }
        seen.push(project.id.clone());

        let version = latest(&client, &project.id, loader, &mc).await?;
        debug_assert_eq!(version.project_id, project.id);
        let file = version
            .files
            .iter()
            .find(|f| f.primary)
            .or_else(|| version.files.first())
            .ok_or_else(|| format!("{}: у версии нет файлов", project.title))?;
        download(&client, file, &dir).await?;

        for dependency in &version.dependencies {
            if dependency.dependency_type == "required"
                && let Some(id) = &dependency.project_id
            {
                queue.push((id.clone(), false));
            }
        }

        result.push(InstalledMod {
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
