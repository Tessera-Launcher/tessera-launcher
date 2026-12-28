use std::path::PathBuf;

use lighty_launcher::prelude::AppState;

use crate::backend::{files, net};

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
    AppState::data_dir().join("cache").join("icons").join(name)
}

async fn decode(bytes: Vec<u8>) -> Option<Picture> {
    tokio::task::spawn_blocking(move || {
        let image = image::load_from_memory(&bytes).ok()?;
        let image = image.thumbnail(SIDE, SIDE).into_rgba8();
        Some(Picture {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        })
    })
    .await
    .ok()?
}

pub async fn load(url: String) -> Option<Picture> {
    let path = cached(&url);
    if let Ok(bytes) = tokio::fs::read(&path).await
        && let Some(picture) = decode(bytes).await
    {
        return Some(picture);
    }
    let bytes = net::bytes(net::client().ok()?.get(&url)).await.ok()?;
    if bytes.len() > LIMIT {
        return None;
    }
    let picture = decode(bytes.clone()).await?;
    if let Some(dir) = path.parent()
        && tokio::fs::create_dir_all(dir).await.is_ok()
    {
        let _ = tokio::fs::write(&path, bytes).await;
    }
    Some(picture)
}

#[cfg(test)]
mod tests {
    use super::*;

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
