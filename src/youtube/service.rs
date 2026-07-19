use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use anyhow::{Result, anyhow, Context};

use crate::youtube::model::{
    YouTubeVideo, YouTubeAvailability,
    VideoInfo, SearchRoot,
};

pub trait YouTubeBackend: Send + Sync {
    fn search(&self, query: &str, max_results: u32) -> Result<Vec<YouTubeVideo>>;
    fn get_info(&self, url: &str) -> Result<YouTubeVideo>;
    fn download_mp3(&self, url: &str, output_dir: &Path) -> Result<PathBuf>;
    fn play_video(&self, url: &str) -> Result<()>;
}

struct YtDlpBackend;

impl YouTubeBackend for YtDlpBackend {
    fn search(&self, query: &str, max_results: u32) -> Result<Vec<YouTubeVideo>> {
        let search = format!("ytsearch{}:{}", max_results, query);
        let output = Command::new("yt-dlp")
            .args(["--flat-playlist", "-J", "--no-warnings", &search])
            .output()
            .context("yt-dlp not found. Install: sudo apt install yt-dlp")?;
        if !output.status.success() {
            return Err(anyhow!("Search failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()));
        }
        let root: SearchRoot = serde_json::from_str(
            &String::from_utf8_lossy(&output.stdout),
        )?;
        Ok(root.entries.unwrap_or_default().into_iter().map(|e| {
            YouTubeVideo { id: e.id, title: e.title, duration: e.duration, url: e.url }
        }).collect())
    }

    fn get_info(&self, url: &str) -> Result<YouTubeVideo> {
        let output = Command::new("yt-dlp")
            .args(["-j", "--no-warnings", url]).output()?;
        if !output.status.success() {
            return Err(anyhow!("{}", String::from_utf8_lossy(&output.stderr).trim()));
        }
        let info: VideoInfo = serde_json::from_str(
            &String::from_utf8_lossy(&output.stdout),
        )?;
        Ok(YouTubeVideo {
            id: info.id, title: info.title, duration: info.duration, url: info.webpage_url,
        })
    }

    fn download_mp3(&self, url: &str, output_dir: &Path) -> Result<PathBuf> {
        std::fs::create_dir_all(output_dir)?;
        let template = output_dir.join("%(title)s.%(ext)s");
        let output = Command::new("yt-dlp")
            .args([
                "-x", "--audio-format", "mp3",
                "-o", &template.to_string_lossy(),
                "--print", "after_move:filepath",
                "--no-warnings", "--no-playlist",
                "--audio-quality", "0",
                url,
            ])
            .output()?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            if err.contains("ffmpeg") || err.contains("FFmpeg") {
                return Err(anyhow!(
                    "ffmpeg required for MP3 conversion.\nInstall: sudo apt install ffmpeg"));
            }
            return Err(anyhow!("Download failed: {}", err.trim()));
        }
        let path_str = String::from_utf8_lossy(&output.stdout)
            .trim().lines().last().unwrap_or("").trim().to_string();
        let path = PathBuf::from(&path_str);
        if !path.exists() {
            return Err(anyhow!("File not found after download: {}", path_str));
        }
        Ok(path)
    }

    fn play_video(&self, url: &str) -> Result<()> {
        let players: [(&str, &[&str]); 2] = [
            ("mpv", &["--no-terminal", "--keep-open=no", url]),
            ("vlc", &["--play-and-exit", "--no-repeat", url]),
        ];
        for (prog, args) in &players {
            if std::process::Command::new(prog).args(*args).spawn().is_ok() {
                return Ok(());
            }
        }
        Err(anyhow!("No video player found. Install mpv: sudo apt install mpv"))
    }
}

struct UnavailableBackend { reason: String, }

impl YouTubeBackend for UnavailableBackend {
    fn search(&self, _: &str, _: u32) -> Result<Vec<YouTubeVideo>> {
        Err(anyhow!("{}", self.reason))
    }
    fn get_info(&self, _: &str) -> Result<YouTubeVideo> {
        Err(anyhow!("{}", self.reason))
    }
    fn download_mp3(&self, _: &str, _: &Path) -> Result<PathBuf> {
        Err(anyhow!("{}", self.reason))
    }
    fn play_video(&self, _: &str) -> Result<()> {
        Err(anyhow!("{}", self.reason))
    }
}

pub fn detect_backend() -> (Arc<dyn YouTubeBackend>, YouTubeAvailability) {
    match Command::new("yt-dlp").arg("--version").output() {
        Ok(output) if output.status.success() => {}
        _ => {
            let msg = "yt-dlp tidak ditemukan. Install: sudo apt install yt-dlp".to_string();
            return (Arc::new(UnavailableBackend { reason: msg.clone() }),
                YouTubeAvailability::MissingDependency(msg));
        }
    }
    match Command::new("ffmpeg").arg("-version").output() {
        Ok(output) if output.status.success() => {}
        _ => {
            let msg = "ffmpeg tidak ditemukan. Install: sudo apt install ffmpeg".to_string();
            return (Arc::new(UnavailableBackend { reason: msg.clone() }),
                YouTubeAvailability::MissingDependency(msg));
        }
    }
    match test_format_compatibility() {
        Ok(()) => (Arc::new(YtDlpBackend), YouTubeAvailability::Ready),
        Err(e) => {
            let msg = format!("Format yt-dlp berubah ({}). Update: sudo yt-dlp -U", e);
            (Arc::new(UnavailableBackend { reason: msg.clone() }),
                YouTubeAvailability::FormatChanged(msg))
        }
    }
}

fn test_format_compatibility() -> Result<()> {
    let output = Command::new("yt-dlp")
        .args(["--flat-playlist", "-J", "--no-warnings", "ytsearch1:test"])
        .output().context("yt-dlp execution failed")?;
    if !output.status.success() {
        return Err(anyhow!("{}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    let _root: SearchRoot = serde_json::from_str(
        &String::from_utf8_lossy(&output.stdout),
    ).context("yt-dlp JSON output format tidak dikenal — mungkin versi terlalu baru")?;
    Ok(())
}
