use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

const SIZE: u32 = 128;
const MAX_BYTES: u64 = 20 * 1024 * 1024;

pub const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];

pub fn is_picture(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

fn convert(path: &Path) -> Result<Vec<u8>, String> {
    let broken = |_| {
        tr!(
            "Не удалось прочитать картинку. Подойдут PNG, JPG, WEBP или GIF",
            "Couldn't read the picture. PNG, JPG, WEBP or GIF work"
        )
        .to_string()
    };
    let size = fs::metadata(path)
        .map_err(|e| {
            trf!(
                "Не удалось открыть файл: {e}",
                "Couldn't open the file: {e}"
            )
        })?
        .len();
    if size > MAX_BYTES {
        return Err(tr!("Картинка больше 20 МБ", "The picture is larger than 20 MB").into());
    }
    let mut decoder = ImageReader::open(path)
        .and_then(ImageReader::with_guessed_format)
        .map_err(|e| {
            trf!(
                "Не удалось открыть файл: {e}",
                "Couldn't open the file: {e}"
            )
        })?
        .into_decoder()
        .map_err(broken)?;
    let orientation = decoder.orientation().map_err(broken)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(broken)?;
    picture.apply_orientation(orientation);
    let mut bytes = io::Cursor::new(Vec::new());
    picture
        .resize_to_fill(SIZE, SIZE, FilterType::Lanczos3)
        .to_rgba8()
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(broken)?;
    Ok(bytes.into_inner())
}

pub async fn load(path: PathBuf) -> Result<Vec<u8>, String> {
    tokio::task::spawn_blocking(move || convert(&path))
        .await
        .map_err(|e| e.to_string())?
}

pub fn store(dir: &Path, bytes: &[u8]) -> io::Result<String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let name = format!("avatar-{stamp}.png");
    fs::create_dir_all(dir)?;
    fs::write(dir.join(&name), bytes)?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_to_a_square_png() {
        let dir = std::env::temp_dir().join(format!("tessera-avatar-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("wide.JPG");
        image::RgbImage::new(300, 100)
            .save_with_format(&source, ImageFormat::Jpeg)
            .unwrap();
        assert!(is_picture(&source));
        let bytes = convert(&source).unwrap();
        let name = store(&dir, &bytes).unwrap();
        let saved = image::open(dir.join(name)).unwrap();
        assert_eq!((saved.width(), saved.height()), (SIZE, SIZE));
        fs::write(dir.join("bad.png"), b"nope").unwrap();
        assert!(convert(&dir.join("bad.png")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
