mod compat;
mod identify;
mod install;
mod search;

use serde::Deserialize;

use crate::backend::net;

pub use compat::updates;
pub use identify::Located;
pub use identify::icon_urls;
pub use identify::identify;
pub use identify::locate;
pub use install::download_pack;
pub use install::install;
pub use search::Found;
pub use search::Search;
pub use search::search;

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
    serde_json::from_slice(&body).map_err(|e| {
        trf!(
            "Modrinth прислал непонятный ответ: {e}",
            "Modrinth sent an unreadable reply: {e}"
        )
    })
}
