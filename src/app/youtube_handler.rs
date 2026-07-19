use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::Result;

use crate::app::model::{Page, YouTubeMode};
use crate::app::service::App;
use crate::app::model::truncate_str;
use crate::player::get_duration_from_path;
use crate::youtube::YouTubeDownloadResult;

impl App {
    pub fn yt_submit_input(&mut self) -> Result<()> {
        let input = self.yt_state.input.clone();
        if input.is_empty() { return Ok(()); }

        match self.yt_state.mode {
            YouTubeMode::SearchInput => {
                self.yt_state.input.clear();
                self.status_msg = "🔍 Searching YouTube...".to_string();
                match self.yt_backend.search(&input, 10) {
                    Ok(results) => {
                        self.yt_state.results = results;
                        self.yt_state.selected = 0;
                        if self.yt_state.results.is_empty() {
                            self.status_msg = "No results found".to_string();
                        } else {
                            self.yt_state.mode = YouTubeMode::SearchResults;
                            self.status_msg = format!(
                                "Found {} results — Enter:play  D:download  V:video", self.yt_state.results.len()
                            );
                        }
                    }
                    Err(e) => self.status_msg = format!("Search error: {}", e),
                }
            }
            YouTubeMode::UrlInput => {
                self.yt_state.input.clear();
                self.yt_state.status = "⬇ Fetching video info...".to_string();
                let temp_dir = std::env::temp_dir().join("tmusic10-youtube");
                let _ = std::fs::create_dir_all(&temp_dir);
                let shared = Arc::new(Mutex::new(None));
                let shared_clone = shared.clone();
                let url = input;
                self.yt_state.dl_shared = Some(shared);
                self.yt_state.mode = YouTubeMode::Downloading;
                self.yt_state.dl_title = url.clone();
                self.status_msg = "⬇ Fetching YouTube video...".to_string();
                let backend = self.yt_backend.clone();
                thread::spawn(move || {
                    let result = match backend.get_info(&url) {
                        Ok(video) => {
                            let title = video.title.clone();
                            backend.download_mp3(&url, &temp_dir)
                                .map(|path| YouTubeDownloadResult { title, path })
                        }
                        Err(e) => Err(e),
                    };
                    *shared_clone.lock().unwrap() = Some(result);
                });
            }
            _ => {}
        }
        Ok(())
    }

    pub fn yt_cancel_input(&mut self) {
        self.yt_state.mode = YouTubeMode::Menu;
        self.yt_state.input.clear();
    }

    pub fn yt_enter(&mut self) -> Result<()> {
        match self.yt_state.mode {
            YouTubeMode::Menu => match self.yt_state.selected {
                0 => {
                    if !self.yt_state.availability.is_available() {
                        self.status_msg = self.yt_state.status.clone();
                        return Ok(());
                    }
                    self.yt_state.mode = YouTubeMode::SearchInput;
                    self.yt_state.input.clear();
                    self.status_msg = "Type a search query, Enter to search".to_string();
                }
                1 => {
                    if !self.yt_state.availability.is_available() {
                        self.status_msg = self.yt_state.status.clone();
                        return Ok(());
                    }
                    self.yt_state.mode = YouTubeMode::UrlInput;
                    self.yt_state.input.clear();
                    self.status_msg = "Paste a YouTube URL, Enter to play".to_string();
                }
                2 => {
                    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                    let dir = PathBuf::from(home).join("Music").join("YouTube");
                    if dir.exists() {
                        let count = std::fs::read_dir(&dir)
                            .map(|e| e.flatten().count()).unwrap_or(0);
                        self.status_msg = format!("📂 YouTube Downloads: {} files in {}", count, dir.display());
                    } else {
                        self.status_msg = "No YouTube downloads yet. Press D on a search result to save.".to_string();
                    }
                }
                _ => {}
            },
            YouTubeMode::SearchResults => self.yt_play_selected()?,
            _ => {}
        }
        Ok(())
    }

    pub fn yt_back(&mut self) {
        match self.yt_state.mode {
            YouTubeMode::SearchInput | YouTubeMode::UrlInput => {
                self.yt_state.mode = YouTubeMode::Menu;
                self.yt_state.input.clear();
            }
            YouTubeMode::SearchResults => {
                self.yt_state.mode = YouTubeMode::Menu;
                self.yt_state.results.clear();
                self.yt_state.selected = 0;
            }
            _ => {}
        }
    }

    fn yt_play_selected(&mut self) -> Result<()> {
        let idx = self.yt_state.selected;
        if idx >= self.yt_state.results.len() { return Ok(()); }
        let video = self.yt_state.results[idx].clone();
        let temp_dir = std::env::temp_dir().join("tmusic10-youtube");
        let _ = std::fs::create_dir_all(&temp_dir);
        let shared = Arc::new(Mutex::new(None));
        let shared_clone = shared.clone();
        let url = video.url.clone();
        let title = video.title.clone();

        self.yt_state.dl_shared = Some(shared);
        self.yt_state.dl_title = title.clone();
        self.yt_state.mode = YouTubeMode::Downloading;
        self.status_msg = format!("⬇ {} ...", truncate_str(&title, 45));

        let backend = self.yt_backend.clone();
        thread::spawn(move || {
            let result = backend.download_mp3(&url, &temp_dir)
                .map(|path| YouTubeDownloadResult { title, path });
            *shared_clone.lock().unwrap() = Some(result);
        });
        Ok(())
    }

    pub fn yt_download_selected(&mut self) -> Result<()> {
        let idx = self.yt_state.selected;
        if idx >= self.yt_state.results.len() { return Ok(()); }
        let video = self.yt_state.results[idx].clone();
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        let music_dir = PathBuf::from(home).join("Music").join("YouTube");
        let _ = std::fs::create_dir_all(&music_dir);
        let shared = Arc::new(Mutex::new(None));
        let shared_clone = shared.clone();
        let url = video.url.clone();
        let title = video.title.clone();

        self.yt_state.dl_shared = Some(shared);
        self.yt_state.dl_title = title.clone();
        self.yt_state.mode = YouTubeMode::Downloading;
        self.status_msg = format!("⬇ Saving: {} ...", truncate_str(&title, 40));

        let backend = self.yt_backend.clone();
        thread::spawn(move || {
            let result = backend.download_mp3(&url, &music_dir)
                .map(|path| YouTubeDownloadResult { title, path });
            *shared_clone.lock().unwrap() = Some(result);
        });
        Ok(())
    }

    pub fn yt_play_video_selected(&mut self) -> Result<()> {
        let idx = self.yt_state.selected;
        if idx >= self.yt_state.results.len() { return Ok(()); }
        let video = self.yt_state.results[idx].clone();
        let url = video.url.clone();
        match self.yt_backend.play_video(&url) {
            Ok(_) => self.status_msg = format!("🎬 Opening video: {}", truncate_str(&video.title, 40)),
            Err(e) => self.status_msg = format!("Video error: {}", e),
        }
        Ok(())
    }

    pub fn check_yt_download(&mut self) {
        let result = self.yt_state.dl_shared.as_ref().and_then(|shared| {
            shared.lock().ok().and_then(|mut guard| guard.take())
        });
        if let Some(result) = result {
            self.yt_state.dl_shared = None;
            self.yt_state.mode = YouTubeMode::Menu;
            match result {
                Ok(dl) => {
                    let name = dl.title.clone();
                    let dur = get_duration_from_path(&dl.path);
                    self.queue.add_with_duration(name.clone(), dl.path, dur);
                    self.status_msg = format!("▶ YouTube: {}", name);
                    let pos = self.queue.entries.len() - 1;
                    self.queue.play_pos = self.queue.play_order
                        .iter().position(|&i| i == pos).unwrap_or(0);
                    self.queue.selected_index = pos;
                    self.play_current_queue_entry();
                    self.page = Page::Playlist;
                }
                Err(e) => {
                    self.status_msg = format!("Download failed: {}", e);
                }
            }
        }
    }
}
