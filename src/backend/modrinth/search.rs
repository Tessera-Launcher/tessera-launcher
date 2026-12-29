use super::compat::{compatible, version_loader};
use super::{Hit, SearchResponse, get};
use crate::backend::net;
use crate::model::{Kind, Loader};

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

#[cfg(test)]
mod tests {
    use super::super::Version;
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
