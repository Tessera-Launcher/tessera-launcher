use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use super::{Hit, Version, get};
use crate::backend::{files, net};
use crate::model::{Kind, Loader};

pub(super) fn version_loader(kind: Kind, loader: Loader) -> &'static str {
    match kind {
        Kind::Mod | Kind::Modpack => loader.slug(),
        Kind::ResourcePack => "minecraft",
        Kind::Shader => "iris",
        Kind::DataPack => "datapack",
    }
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

pub(super) async fn compatible(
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

pub(super) async fn latest(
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
    newest(versions).ok_or_else(|| {
        trf!(
            "{project}: нет версии для Minecraft {mc}",
            "{project}: no version for Minecraft {mc}"
        )
    })
}

pub(super) fn newest(mut versions: Vec<Version>) -> Option<Version> {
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
