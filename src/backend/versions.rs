use std::collections::HashSet;

use serde::Deserialize;

use crate::backend::net;
use crate::model::Loader;

const MOJANG: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC: &str = "https://meta.fabricmc.net/v2/versions/loader";
const FABRIC_GAMES: &str = "https://meta.fabricmc.net/v2/versions/game";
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
struct FabricGame {
    version: String,
}

#[derive(Deserialize)]
struct Maven {
    versions: Vec<String>,
}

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

pub async fn supported(loader: Loader, releases: Vec<String>) -> Result<Vec<String>, String> {
    match loader {
        Loader::Vanilla => Ok(releases),
        Loader::Fabric => {
            let games: Vec<FabricGame> = net::json(FABRIC_GAMES).await?;
            let games: HashSet<String> = games.into_iter().map(|g| g.version).collect();
            Ok(releases
                .into_iter()
                .filter(|mc| games.contains(mc))
                .collect())
        }
        Loader::NeoForge => {
            let maven: Maven = net::json(NEOFORGE).await?;
            Ok(with_neoforge(&maven.versions, releases))
        }
    }
}

fn with_neoforge(versions: &[String], releases: Vec<String>) -> Vec<String> {
    releases
        .into_iter()
        .filter(|mc| !neoforge(versions.to_vec(), mc).is_empty())
        .collect()
}

pub async fn loader(loader: Loader, mc: String) -> Result<Vec<String>, String> {
    match loader {
        Loader::Vanilla => Ok(Vec::new()),
        Loader::Fabric => {
            let entries: Vec<FabricEntry> = net::json(&format!("{FABRIC}/{mc}")).await?;
            Ok(fabric(entries, &mc))
        }
        Loader::NeoForge => {
            let maven: Maven = net::json(NEOFORGE).await?;
            Ok(neoforge(maven.versions, &mc))
        }
    }
}

fn numbers(version: &str) -> Vec<u32> {
    version
        .split(['.', '-', '+'])
        .filter_map(|p| p.parse().ok())
        .collect()
}

fn fabric(entries: Vec<FabricEntry>, mc: &str) -> Vec<String> {
    let unobfuscated = numbers(mc).first().is_some_and(|major| *major >= 26);
    let mut all: Vec<FabricLoader> = entries
        .into_iter()
        .map(|e| e.loader)
        .filter(|l| !unobfuscated || numbers(&l.version) >= vec![0, 18, 4])
        .collect();
    all.sort_by_key(|l| !l.stable);
    all.into_iter().map(|l| l.version).collect()
}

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
        .filter(|v| v.starts_with(&prefix) && !v.contains('+'))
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
        assert_eq!(
            fabric(entries, "1.21.4"),
            ["0.16.10", "0.16.9", "0.17.0-beta"]
        );
    }

    #[test]
    fn hides_old_fabric_for_new_games() {
        let entries: Vec<FabricEntry> = serde_json::from_str(
            r#"[{"loader":{"version":"0.19.5","stable":true}},
            {"loader":{"version":"0.18.4","stable":false}},
            {"loader":{"version":"0.16.10","stable":false}}]"#,
        )
        .unwrap();
        assert_eq!(fabric(entries, "26.4.1"), ["0.19.5", "0.18.4"]);
    }

    #[test]
    fn lists_only_games_with_neoforge() {
        let all = ["21.4.118", "26.1.0.3", "26.3.0.0-alpha.1+snapshot-1"].map(String::from);
        let releases = ["26.3", "26.1", "1.21.4", "1.20.1"].map(String::from);
        assert_eq!(with_neoforge(&all, releases.to_vec()), ["26.1", "1.21.4"]);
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
