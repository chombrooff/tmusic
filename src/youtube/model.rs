use std::path::PathBuf;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct YouTubeVideo {
    pub id: String,
    pub title: String,
    pub duration: Option<f64>,
    pub url: String,
}

impl YouTubeVideo {
    pub fn duration_str(&self) -> String {
        match self.duration {
            Some(secs) if secs > 0.0 => {
                let total = secs as u64;
                let h = total / 3600;
                let m = (total % 3600) / 60;
                let s = total % 60;
                if h > 0 { format!("{}:{:02}:{:02}", h, m, s) }
                else { format!("{:02}:{:02}", m, s) }
            }
            _ => "--:--".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct YouTubeDownloadResult {
    pub title: String,
    pub path: PathBuf,
}

#[derive(Deserialize)]
pub(crate) struct VideoInfo {
    pub id: String,
    pub title: String,
    pub duration: Option<f64>,
    pub webpage_url: String,
}

#[derive(Deserialize)]
pub(crate) struct EntryInfo {
    pub id: String,
    pub title: String,
    pub duration: Option<f64>,
    pub url: String,
}

#[derive(Deserialize)]
pub(crate) struct SearchRoot {
    pub entries: Option<Vec<EntryInfo>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum YouTubeAvailability {
    Ready,
    MissingDependency(String),
    FormatChanged(String),
}

impl YouTubeAvailability {
    pub fn status_message(&self) -> String {
        match self {
            YouTubeAvailability::Ready => String::new(),
            YouTubeAvailability::MissingDependency(m) => format!("  ⚠ {}", m),
            YouTubeAvailability::FormatChanged(m) => format!("  ⚠ {}", m),
        }
    }

    pub fn is_available(&self) -> bool {
        matches!(self, YouTubeAvailability::Ready)
    }
}
