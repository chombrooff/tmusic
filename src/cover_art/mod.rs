pub mod extractor;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static COVER_AVAILABLE: AtomicBool = AtomicBool::new(false);
static COVER_DATA: Mutex<Option<(Vec<u8>, String)>> = Mutex::new(None);

pub fn has_cover() -> bool {
    COVER_AVAILABLE.load(Ordering::Relaxed)
}

pub fn extract_cover(path: &Path) {
    COVER_AVAILABLE.store(false, Ordering::Relaxed);
    let ext = path.extension()
        .and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let data = match ext.as_str() {
        "mp3" | "ogg" | "wav" | "m4a" => extractor::extract_id3_picture(path),
        "flac" => extractor::extract_flac_picture(path),
        _ => None,
    };
    if let Some((image_data, mime)) = data {
        let cache_dir = cache_dir();
        let _ = std::fs::create_dir_all(&cache_dir);
        let ext = mime_to_ext(&mime);
        let cover_path = cache_dir.join("cover").with_extension(ext);
        if std::fs::write(&cover_path, &image_data).is_ok() {
            COVER_AVAILABLE.store(true, Ordering::Relaxed);
            if let Ok(mut d) = COVER_DATA.lock() { *d = Some((image_data, mime)); }
        }
    }
}

pub fn open_cover_external() {
    let cover_path = cache_dir().join("cover.jpg");
    if !cover_path.exists() {
        let cover_png = cache_dir().join("cover.png");
        if !cover_png.exists() { return; }
    }
    let path = if cover_path.exists() { cover_path } else { cache_dir().join("cover.png") };
    let _ = std::process::Command::new("sh")
        .args(["-c", &format!("xdg-open '{}' &>/dev/null &", path.display())])
        .output();
}

pub fn render_inline_cover() -> Option<String> {
    let data = COVER_DATA.lock().ok()?;
    let (img_data, _mime) = data.as_ref()?;
    if img_data.is_empty() { return None; }
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD.encode(img_data);
    let chunk_size = 4096;
    let mut result = String::new();
    for (i, chunk) in b64.as_bytes().chunks(chunk_size).enumerate() {
        let payload = std::str::from_utf8(chunk).ok()?;
        let is_last = i * chunk_size + chunk.len() >= b64.len();
        let m = if is_last { "0" } else { "1" };
        use std::fmt::Write;
        write!(result, "\x1b_Ga=T,f=100,F=100,m={m};{}\x1b\\", payload).ok()?;
    }
    Some(result)
}

fn cache_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home).join(".cache").join("tmusic10")
}

fn mime_to_ext(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/bmp" => "bmp",
        _ => "jpg",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn test_has_cover_default_false() {
        assert!(!has_cover());
    }

    #[test]
    fn test_mime_to_ext_mapping() {
        assert_eq!(mime_to_ext("image/jpeg"), "jpg");
        assert_eq!(mime_to_ext("image/png"), "png");
        assert_eq!(mime_to_ext("image/gif"), "gif");
        assert_eq!(mime_to_ext("image/webp"), "webp");
        assert_eq!(mime_to_ext("image/bmp"), "bmp");
        assert_eq!(mime_to_ext("image/tiff"), "jpg");
    }

    #[test]
    fn test_open_cover_no_crash_when_no_cover() {
        COVER_AVAILABLE.store(false, Ordering::Relaxed);
        open_cover_external();
    }
}
