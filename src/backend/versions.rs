//! Списки версий из официальных источников: Mojang, Fabric и NeoForge.

use serde::Deserialize;

use crate::backend::net;
use crate::model::Loader;

const MOJANG: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC: &str = "https://meta.fabricmc.net/v2/versions/loader";
const NEOFORGE: &str =
    "https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/neoforge";

#[derive(Deserialize)]
struct Manifest {
    versions: Vec<ManifestEntry>,
}

#[derive(Deserialize)]
struct ManifestEntry {
    id: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct FabricEntry {
    loader: FabricLoader,
}

#[derive(Deserialize)]
struct FabricLoader {
    version: String,
    stable: bool,
}

#[derive(Deserialize)]
struct Maven {
    versions: Vec<String>,
}

/// Релизы Minecraft, новые в начале.
pub async fn minecraft() -> Result<Vec<String>, String> {
    let manifest: Manifest = net::json(MOJANG).await?;
    Ok(releases(manifest))
}

fn releases(manifest: Manifest) -> Vec<String> {
    manifest
        .versions
        .into_iter()
        .filter(|v| v.kind == "release")
        .map(|v| v.id)
        .collect()
}

/// Версии загрузчика для этой версии игры. Первой стоит рекомендуемая.
pub async fn loader(loader: Loader, mc: String) -> Result<Vec<String>, String> {
    match loader {
        Loader::Vanilla => Ok(Vec::new()),
        Loader::Fabric => {
            let entries: Vec<FabricEntry> = net::json(&format!("{FABRIC}/{mc}")).await?;
            Ok(fabric(entries))
        }
        Loader::NeoForge => {
            let maven: Maven = net::json(NEOFORGE).await?;
            Ok(neoforge(maven.versions, &mc))
        }
    }
}

fn fabric(entries: Vec<FabricEntry>) -> Vec<String> {
    let mut all: Vec<FabricLoader> = entries.into_iter().map(|e| e.loader).collect();
    // Сортировка устойчивая: внутри групп порядок остаётся «новые сверху».
    all.sort_by_key(|l| !l.stable);
    all.into_iter().map(|l| l.version).collect()
}

/// Начало номера NeoForge для версии игры:
/// `1.21.4` → `21.4.`, `1.21` → `21.0.`, `26.1` → `26.1.0.`.
/// Для 1.20.1 и старше NeoForge публиковался под другим именем.
fn neoforge_prefix(mc: &str) -> Option<String> {
    let mut parts = mc.split('.').map(|p| p.parse::<u32>().ok());
    let first = parts.next()??;
    let second = parts.next()??;
    let third = match parts.next() {
        Some(part) => part?,
        None => 0,
    };
    if first == 1 {
        ((second, third) >= (20, 2)).then(|| format!("{second}.{third}."))
    } else {
        Some(format!("{first}.{second}.{third}."))
    }
}

fn neoforge(versions: Vec<String>, mc: &str) -> Vec<String> {
    let Some(prefix) = neoforge_prefix(mc) else {
        return Vec::new();
    };
    let mut matching: Vec<String> = versions
        .into_iter()
        .filter(|v| v.starts_with(&prefix))
        .collect();
    let key = |v: &str| {
        let stable = !v.contains('-') && !v.contains('+');
        let numbers: Vec<u32> = v
            .split(['.', '-', '+'])
            .filter_map(|p| p.parse().ok())
            .collect();
        (stable, numbers)
    };
    matching.sort_by_key(|v| std::cmp::Reverse(key(v)));
    matching
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_releases() {
        let manifest: Manifest = serde_json::from_str(
            r#"{"versions":[{"id":"26.2","type":"release"},{"id":"26w01a","type":"snapshot"},
            {"id":"1.21.4","type":"release"}]}"#,
        )
        .unwrap();
        assert_eq!(releases(manifest), ["26.2", "1.21.4"]);
    }

    #[test]
    fn stable_fabric_goes_first() {
        let entries: Vec<FabricEntry> = serde_json::from_str(
            r#"[{"loader":{"version":"0.17.0-beta","stable":false}},
            {"loader":{"version":"0.16.10","stable":true}},
            {"loader":{"version":"0.16.9","stable":true}}]"#,
        )
        .unwrap();
        assert_eq!(fabric(entries), ["0.16.10", "0.16.9", "0.17.0-beta"]);
    }

    #[test]
    fn picks_neoforge_for_game_version() {
        let all = ["21.4.9", "21.4.118", "21.4.120-beta", "21.1.72", "26.1.0.3"]
            .map(String::from)
            .to_vec();
        assert_eq!(
            neoforge(all.clone(), "1.21.4"),
            ["21.4.118", "21.4.9", "21.4.120-beta"]
        );
        assert_eq!(neoforge(all.clone(), "26.1"), ["26.1.0.3"]);
        assert!(neoforge(all, "1.20.1").is_empty());
    }
}
