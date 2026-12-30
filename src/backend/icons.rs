use std::path::PathBuf;

use crate::backend::{files, folders, net};

const SIDE: u32 = 224;
const LIMIT: usize = 4 << 20;

#[derive(Debug, Clone)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn cached(url: &str) -> PathBuf {
    let mut name = files::sha512(url.as_bytes());
    name.truncate(32);
    folders::icons().join(name)
}

async fn decode(bytes: Vec<u8>) -> Option<Picture> {
    tokio::task::spawn_blocking(move || {
        let image = image::load_from_memory(&bytes).ok()?;
        let image = if image.width().max(image.height()) > SIDE {
            image.thumbnail(SIDE, SIDE)
        } else {
            image
        }
        .into_rgba8();
        Some(Picture {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        })
    })
    .await
    .ok()?
}

pub fn avatar_url(uuid: &str) -> String {
    format!("https://minotar.net/helm/{}/64.png", uuid.replace('-', ""))
}

async fn stored(url: &str) -> Option<Picture> {
    decode(tokio::fs::read(cached(url)).await.ok()?).await
}

async fn download(url: &str) -> Option<Picture> {
    let bytes = net::bytes(net::client().ok()?.get(url)).await.ok()?;
    if bytes.len() > LIMIT {
        return None;
    }
    let picture = decode(bytes.clone()).await?;
    let path = cached(url);
    if let Some(dir) = path.parent()
        && tokio::fs::create_dir_all(dir).await.is_ok()
    {
        let _ = tokio::fs::write(&path, bytes).await;
    }
    Some(picture)
}

pub async fn server(address: &str, favicon: Option<Vec<u8>>) -> Option<Picture> {
    let key = format!("server:{address}");
    if let Some(bytes) = favicon.filter(|bytes| bytes.len() <= LIMIT)
        && let Some(picture) = decode(bytes.clone()).await
    {
        let path = cached(&key);
        if let Some(dir) = path.parent()
            && tokio::fs::create_dir_all(dir).await.is_ok()
        {
            let _ = tokio::fs::write(&path, bytes).await;
        }
        return Some(picture);
    }
    stored(&key).await
}

pub async fn load(url: String) -> Option<Picture> {
    match stored(&url).await {
        Some(picture) => Some(picture),
        None => download(&url).await,
    }
}

pub async fn refresh(url: String) -> Option<Picture> {
    match download(&url).await {
        Some(picture) => Some(picture),
        None => stored(&url).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_avatar_url_from_uuid() {
        assert_eq!(
            avatar_url("069a79f4-44e9-4726-a5be-fca90e38aaf5"),
            "https://minotar.net/helm/069a79f444e94726a5befca90e38aaf5/64.png"
        );
    }

    #[tokio::test]
    async fn decodes_modrinth_formats() {
        for format in [image::ImageFormat::Png, image::ImageFormat::WebP] {
            let mut bytes = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(512, 256, image::Rgba([1, 2, 3, 255]))
                .write_to(&mut bytes, format)
                .unwrap();
            let picture = decode(bytes.into_inner()).await.unwrap();
            assert_eq!((picture.width, picture.height), (224, 112));
            assert_eq!(picture.rgba.len(), 224 * 112 * 4);
        }
        assert!(decode(b"not an image".to_vec()).await.is_none());
    }
}
