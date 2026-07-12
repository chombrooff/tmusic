use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

use anyhow::Result;
use id3::TagLike;
use serde::{Deserialize, Serialize};

use crate::browser::is_audio_file;

const LIBRARY_CACHE_FILE: &str = "library.json";
const POLL_INTERVAL_SECS: u64 = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackEntry {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub track_number: Option<u32>,
    pub year: Option<i32>,
    pub duration_secs: Option<u64>,
    pub last_modified: u64,
}

pub struct MusicLibrary {
    pub tracks: Vec<TrackEntry>,
    pub scan_status: String,
    pub scan_in_progress: bool,

    library_path: PathBuf,
    music_dirs: Vec<PathBuf>,
    file_index: HashMap<PathBuf, usize>,

    last_poll: Instant,
    poll_interval: Duration,
}

impl MusicLibrary {
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        let cache_dir = PathBuf::from(&home).join(".cache").join("tmusic10");
        let library_path = cache_dir.join(LIBRARY_CACHE_FILE);

        let music_dirs = vec![PathBuf::from(&home).join("Music")];

        MusicLibrary {
            tracks: Vec::new(),
            scan_status: String::new(),
            scan_in_progress: false,
            library_path,
            music_dirs,
            file_index: HashMap::new(),
            last_poll: Instant::now(),
            poll_interval: Duration::from_secs(POLL_INTERVAL_SECS),
        }
    }

    pub fn init(&mut self) -> Result<()> {
        self.load_cache().ok();
        self.rebuild_index();

        if !self.tracks.is_empty() {
            self.scan_status = format!("Library: {} tracks", self.tracks.len());
        } else {
            self.scan_status = "Scanning library...".to_string();
            self.full_scan()?;
        }

        self.last_poll = Instant::now();
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<()> {
        self.scan_status = "Scanning library...".to_string();
        self.scan_in_progress = true;
        self.full_scan()?;
        self.scan_in_progress = false;
        self.save_cache()?;
        Ok(())
    }

    pub fn poll(&mut self) {
        if self.last_poll.elapsed() < self.poll_interval {
            return;
        }
        self.last_poll = Instant::now();

        let current_files = self.collect_all_audio_files();

        let current_paths: HashSet<PathBuf> = current_files.keys().cloned().collect();
        let known_paths: HashSet<PathBuf> = self.file_index.keys().cloned().collect();

        let to_add: Vec<&PathBuf> = current_paths.difference(&known_paths).collect();
        let to_remove: Vec<&PathBuf> = known_paths.difference(&current_paths).collect();
        let to_update: Vec<&PathBuf> = current_paths.intersection(&known_paths)
            .filter(|p| {
                if let Some(&mtime) = current_files.get(*p) {
                    if let Some(&idx) = self.file_index.get(*p) {
                        return mtime != self.tracks[idx].last_modified;
                    }
                }
                false
            })
            .collect();

        let changed = !to_add.is_empty() || !to_remove.is_empty() || !to_update.is_empty();
        if !changed {
            return;
        }

        self.scan_status = "Updating library...".to_string();

        for path in &to_add {
            if is_audio_file(path) {
                let entry = read_track_metadata(path);
                self.add_track(entry);
            }
        }

        for path in &to_remove {
            self.remove_track(path);
        }

        for path in &to_update {
            if let Some(&mtime) = current_files.get(*path) {
                if let Some(&idx) = self.file_index.get(*path) {
                    let entry = read_track_metadata(path);
                    self.tracks[idx] = entry;
                    if let Some(mtime_entry) = self.tracks.get_mut(idx) {
                        mtime_entry.last_modified = mtime;
                    }
                }
            }
        }

        self.save_cache().ok();

        let stat = self.format_stats();
        self.scan_status = format!("Library updated: {}", stat);
    }

    fn full_scan(&mut self) -> Result<()> {
        let mut new_tracks = Vec::new();
        let mut seen_paths = HashSet::new();

        for dir in &self.music_dirs {
            if dir.exists() {
                scan_directory_recursive(dir, &mut new_tracks, &mut seen_paths)?;
            }
        }

        self.tracks = new_tracks;
        self.rebuild_index();
        self.save_cache()?;
        self.scan_in_progress = false;

        if self.tracks.is_empty() {
            self.scan_status = "No music files found".to_string();
        } else {
            self.scan_status = format!("Library: {}", self.format_stats());
        }

        Ok(())
    }

    fn collect_all_audio_files(&self) -> HashMap<PathBuf, u64> {
        let mut files = HashMap::new();
        for dir in &self.music_dirs {
            if dir.exists() {
                collect_audio_files_recursive(dir, &mut files);
            }
        }
        files
    }

    fn add_track(&mut self, entry: TrackEntry) {
        let path = entry.path.clone();
        self.tracks.push(entry);
        self.file_index.insert(path, self.tracks.len() - 1);
    }

    fn remove_track(&mut self, path: &Path) {
        if self.file_index.remove(path).is_some() {
            self.tracks.retain(|t| t.path != path);
            self.rebuild_index();
        }
    }

    fn rebuild_index(&mut self) {
        self.file_index.clear();
        for (i, track) in self.tracks.iter().enumerate() {
            self.file_index.insert(track.path.clone(), i);
        }
    }

    fn load_cache(&mut self) -> Result<()> {
        if !self.library_path.exists() {
            return Ok(());
        }
        let content = std::fs::read_to_string(&self.library_path)?;
        let tracks: Vec<TrackEntry> = serde_json::from_str(&content)?;
        self.tracks = tracks;
        self.rebuild_index();
        self.tracks.retain(|t| t.path.exists());
        self.rebuild_index();
        Ok(())
    }

    fn save_cache(&self) -> Result<()> {
        if let Some(parent) = self.library_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&self.tracks)?;
        std::fs::write(&self.library_path, content)?;
        Ok(())
    }

    // ── Statistics ──────────────────────────────────────────

    pub fn track_count(&self) -> usize {
        self.tracks.len()
    }

    pub fn artist_count(&self) -> usize {
        self.tracks.iter().map(|t| t.artist.as_str()).collect::<HashSet<_>>().len()
    }

    pub fn album_count(&self) -> usize {
        self.tracks.iter().map(|t| t.album.as_str()).collect::<HashSet<_>>().len()
    }

    pub fn total_duration(&self) -> Duration {
        let secs: u64 = self.tracks.iter().filter_map(|t| t.duration_secs).sum();
        Duration::from_secs(secs)
    }

    pub fn format_duration(&self) -> String {
        let total = self.total_duration();
        let secs = total.as_secs();
        let days = secs / 86400;
        let hours = (secs % 86400) / 3600;
        let mins = (secs % 3600) / 60;
        let s = secs % 60;
        if days > 0 {
            format!("{}d {:02}h {:02}m {:02}s", days, hours, mins, s)
        } else if hours > 0 {
            format!("{:02}h {:02}m {:02}s", hours, mins, s)
        } else if mins > 0 {
            format!("{:02}m {:02}s", mins, s)
        } else {
            format!("{:02}s", s)
        }
    }

    pub fn format_stats(&self) -> String {
        format!(
            "{} tracks • {} artists • {} albums • {}",
            self.track_count(),
            self.artist_count(),
            self.album_count(),
            self.format_duration(),
        )
    }
}

fn read_track_metadata(path: &Path) -> TrackEntry {
    let name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    let title = strip_ext(&name);

    let mut artist = "Unknown Artist".to_string();
    let mut album = "Unknown Album".to_string();
    let mut genre = String::new();
    let mut track_number = None;
    let mut year = None;
    let mut duration_secs = None;

    let ext = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "mp3" => {
            if let Ok(tag) = id3::Tag::read_from_path(path) {
                artist = tag.artist().unwrap_or("Unknown Artist").to_string();
                album = tag.album().unwrap_or("Unknown Album").to_string();
                genre = tag.genre().unwrap_or("").to_string();
                track_number = tag.track();
                year = tag.year();
                duration_secs = tag.duration().map(|d| d as u64);
            }
        }
        "flac" => {
            if let Ok(tag) = metaflac::Tag::read_from_path(path) {
                artist = tag.get_vorbis("ARTIST")
                    .and_then(|mut v| v.next())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "Unknown Artist".to_string());
                album = tag.get_vorbis("ALBUM")
                    .and_then(|mut v| v.next())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "Unknown Album".to_string());
                genre = tag.get_vorbis("GENRE")
                    .and_then(|mut v| v.next())
                    .map(|s| s.to_string())
                    .unwrap_or_default();
                track_number = tag.get_vorbis("TRACKNUMBER")
                    .and_then(|mut v| v.next())
                    .and_then(|s| s.parse().ok());
                duration_secs = tag.get_vorbis("DURATION")
                    .and_then(|mut v| v.next())
                    .and_then(|s| s.parse().ok());
            }
        }
        _ => {}
    }

    let last_modified = path.metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    TrackEntry {
        path: path.to_path_buf(),
        title,
        artist,
        album,
        genre,
        track_number,
        year,
        duration_secs,
        last_modified,
    }
}

fn scan_directory_recursive(
    dir: &Path,
    tracks: &mut Vec<TrackEntry>,
    seen: &mut HashSet<PathBuf>,
) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }

    let mut entries: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    let mut dirs = Vec::new();

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        } else if is_audio_file(&path)
            && seen.insert(path.clone()) {
                let track = read_track_metadata(&path);
                tracks.push(track);
            }
    }

    for subdir in dirs {
        scan_directory_recursive(&subdir, tracks, seen)?;
    }

    Ok(())
}

fn collect_audio_files_recursive(dir: &Path, files: &mut HashMap<PathBuf, u64>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut dirs = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if is_audio_file(&path) {
                let mtime = path.metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                files.insert(path, mtime);
            }
        }
        for subdir in dirs {
            collect_audio_files_recursive(&subdir, files);
        }
    }
}

fn strip_ext(name: &str) -> String {
    for ext in &[".mp3", ".flac", ".wav", ".ogg", ".m4a", ".MP3", ".FLAC", ".WAV", ".OGG", ".M4A"] {
        if let Some(stripped) = name.strip_suffix(ext) {
            return stripped.to_string();
        }
    }
    name.to_string()
}
