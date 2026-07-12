//! playlist.rs — Playlist persistence (save/load to file)

use std::fs;
use std::path::PathBuf;
use anyhow::{Context, Result};
use crate::queue::QueueEntry;

pub struct PlaylistManager {
    playlist_dir: PathBuf,
}

impl PlaylistManager {
    pub fn new() -> Result<Self> {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        let playlist_dir = PathBuf::from(home).join("Music").join("playlists");
        
        // Create playlist directory if it doesn't exist
        if !playlist_dir.exists() {
            fs::create_dir_all(&playlist_dir)
                .context("Failed to create playlist directory")?;
        }
        
        Ok(PlaylistManager { playlist_dir })
    }

    /// Save playlist to file (simple CSV format)
    /// Format: name|path (one per line)
    pub fn save(&self, name: &str, entries: &[QueueEntry]) -> Result<()> {
        let filename = format!("{}.m3u", name);
        let filepath = self.playlist_dir.join(&filename);

        let content = entries.iter()
            .map(|e| format!("{}|{}", e.name, e.path.display()))
            .collect::<Vec<_>>()
            .join("\n");

        fs::write(&filepath, content)
            .with_context(|| format!("Failed to save playlist: {}", filename))?;

        Ok(())
    }

    /// Load playlist from file
    pub fn load(&self, name: &str) -> Result<Vec<QueueEntry>> {
        let filename = format!("{}.m3u", name);
        let filepath = self.playlist_dir.join(&filename);

        if !filepath.exists() {
            anyhow::bail!("Playlist not found: {}", name);
        }

        let content = fs::read_to_string(&filepath)
            .with_context(|| format!("Failed to read playlist: {}", filename))?;

        let entries: Vec<QueueEntry> = content.lines()
            .filter(|line| !line.trim().is_empty())
            .filter_map(|line| {
                let (name, path) = if let Some((n, p)) = line.split_once('|') {
                    (n.to_string(), PathBuf::from(p))
                } else {
                    (line.to_string(), PathBuf::from(line))
                };
                if path.exists() {
                    Some(QueueEntry { name, path, duration: None })
                } else {
                    None
                }
            })
            .collect();

        let missing = content.lines()
            .filter(|line| !line.trim().is_empty())
            .filter(|line| {
                let path = if let Some((_, p)) = line.split_once('|') {
                    PathBuf::from(p)
                } else {
                    PathBuf::from(line)
                };
                !path.exists()
            })
            .count();

        if missing > 0 {
            eprintln!(
                "Warning: skipped {} missing file(s) when loading playlist '{}'",
                missing, name
            );
        }

        Ok(entries)
    }

    /// List all saved playlists
    pub fn list_playlists(&self) -> Result<Vec<String>> {
        let mut playlists = Vec::new();
        
        if let Ok(entries) = fs::read_dir(&self.playlist_dir) {
            for entry in entries.flatten() {
                if let Some(filename) = entry.file_name().to_str() {
                    if filename.ends_with(".m3u") {
                        let name = filename.trim_end_matches(".m3u").to_string();
                        playlists.push(name);
                    }
                }
            }
        }
        
        playlists.sort();
        Ok(playlists)
    }

    /// Delete a playlist
    pub fn delete(&self, name: &str) -> Result<()> {
        let filename = format!("{}.m3u", name);
        let filepath = self.playlist_dir.join(&filename);

        if !filepath.exists() {
            anyhow::bail!("Playlist not found: {}", name);
        }

        fs::remove_file(&filepath)
            .with_context(|| format!("Failed to delete playlist: {}", name))?;

        Ok(())
    }

}
