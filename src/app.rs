use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::Result;

use crate::browser::Browser;
use crate::library::MusicLibrary;
use crate::player::{get_duration_from_path, PlayStatus, Player};
use crate::queue::Queue;
use crate::visualizer::Visualizer;
use crate::playlist::PlaylistManager;
use crate::theme::Theme;
use crate::youtube::{YouTubeBackend, YouTubeAvailability, YouTubeVideo, YouTubeDownloadResult, detect_backend};

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Playlist,
    Browser,
    Help,
    YouTube,
}

#[derive(Debug, Clone, PartialEq)]
pub enum YouTubeMode {
    Menu,
    SearchInput,
    SearchResults,
    UrlInput,
    Downloading,
}

pub struct YouTubeState {
    pub mode:      YouTubeMode,
    pub results:   Vec<YouTubeVideo>,
    pub selected:  usize,
    pub input:     String,
    pub dl_shared: Option<Arc<Mutex<Option<Result<YouTubeDownloadResult>>>>>,
    pub dl_title:  String,
    pub status:    String,
    pub availability: YouTubeAvailability,
}

pub struct App {
    pub page:             Page,
    pub browser:          Browser,
    pub queue:            Queue,
    pub player:           Player,
    pub running:          bool,
    pub status_msg:       String,
    pub visualizer:       Visualizer,
    pub playlist_mgr:     PlaylistManager,
    pub theme:            Theme,
    pub yt_state:         YouTubeState,
    pub yt_backend:       Arc<dyn YouTubeBackend>,

    pub library:          MusicLibrary,

    pub picker_open:      bool,
    pub picker_playlists: Vec<String>,
    pub picker_selected:  usize,

    pub save_input_open:  bool,
    pub save_input:       String,
}

impl App {
    pub fn new(visualizer: Visualizer) -> Result<Self> {
        let (yt_backend, yt_availability) = detect_backend();

        let mut library = MusicLibrary::new();
        library.init()?;

        let lib_stat = library.format_stats();

        Ok(App {
            page:             Page::Playlist,
            browser:          Browser::new()?,
            queue:            Queue::new(),
            player:           Player::new()?,
            running:          true,
            status_msg:       format!(
                "TMusic10 ready — Tab: page   Spc: play   Z: shuffle   R: repeat   V: visual   Y: save   L: load   Q: quit    {}",
                lib_stat
            ),
            visualizer,
            library,
            playlist_mgr:     PlaylistManager::new()?,
            theme:            Theme::default(),
            picker_open:      false,
            picker_playlists: Vec::new(),
            picker_selected:  0,
            save_input_open:  false,
            save_input:       String::new(),
            yt_backend,
            yt_state:         YouTubeState {
                mode:      YouTubeMode::Menu,
                results:   Vec::new(),
                selected:  0,
                input:     String::new(),
                dl_shared: None,
                dl_title:  String::new(),
                status:    yt_availability.status_message(),
                availability: yt_availability,
            },
        })
    }

    // ── Page ─────────────────────────────────────────────────────────────────

    pub fn switch_page(&mut self) {
        self.page = match self.page {
            Page::Playlist => Page::Browser,
            Page::Browser  => Page::YouTube,
            Page::YouTube  => Page::Help,
            Page::Help     => Page::Playlist,
        };
    }

    pub fn set_page(&mut self, p: Page) {
        self.page = p;
    }

    // ── Navigation ────────────────────────────────────────────────────────────

    pub fn move_up(&mut self) {
        if self.picker_open {
            if self.picker_selected > 0 {
                self.picker_selected -= 1;
            }
            return;
        }
        match self.page {
            Page::Playlist => self.queue.move_up(),
            Page::Browser  => self.browser.move_up(),
            Page::YouTube => {
                if (self.yt_state.mode == YouTubeMode::Menu
                    || self.yt_state.mode == YouTubeMode::SearchResults)
                    && self.yt_state.selected > 0 {
                        self.yt_state.selected -= 1;
                    }
            }
            Page::Help => {}
        }
    }

    pub fn move_down(&mut self) {
        if self.picker_open {
            if self.picker_selected + 1 < self.picker_playlists.len() {
                self.picker_selected += 1;
            }
            return;
        }
        match self.page {
            Page::Playlist => self.queue.move_down(),
            Page::Browser  => self.browser.move_down(),
            Page::YouTube => {
                let max = match self.yt_state.mode {
                    YouTubeMode::Menu => 2,
                    YouTubeMode::SearchResults => {
                        self.yt_state.results.len().saturating_sub(1)
                    }
                    _ => 0,
                };
                if self.yt_state.selected < max {
                    self.yt_state.selected += 1;
                }
            }
            Page::Help => {}
        }
    }

    pub fn move_left(&mut self)  {}
    pub fn move_right(&mut self) {}

    pub fn enter(&mut self) -> Result<()> {
        if self.picker_open {
            let name = self.picker_playlists[self.picker_selected].clone();
            self.load_playlist(&name);
            self.close_picker();
            return Ok(());
        }
        match self.page {
            Page::Browser => {
                if let Some(file) = self.browser.enter()? {
                    let name = file.name.clone();
                    let path = file.path.clone();
                    let dur = get_duration_from_path(&path);
                    self.queue.add_with_duration(name.clone(), path.clone(), dur);
                    let pos = self.queue.entries.len() - 1;
                    self.queue.play_pos = self.queue.play_order
                        .iter().position(|&i| i == pos).unwrap_or(0);
                    self.queue.selected_index = pos;
                    self.play_current_queue_entry();
                    self.set_page(Page::Playlist);
                } else {
                    let dir = match self.browser.items.get(self.browser.selected) {
                        Some(crate::browser::BrowserItem::Folder(f)) => {
                            format!("📁 {}", f.name)
                        }
                        _ => String::new(),
                    };
                    if !dir.is_empty() {
                        self.status_msg = dir;
                    }
                }
            }
            Page::Playlist => {
                self.queue.jump_to_selected();
                self.play_current_queue_entry();
            }
            Page::YouTube => self.yt_enter()?,
            Page::Help => {}
        }
        Ok(())
    }

    pub fn go_back(&mut self) -> Result<()> {
        if self.picker_open {
            self.close_picker();
            return Ok(());
        }
        match self.page {
            Page::Browser => self.browser.go_back()?,
            Page::YouTube => self.yt_back(),
            _ => {}
        }
        Ok(())
    }

    // ── Queue management ────────────────────────────────────────────────────

    pub fn add_to_queue(&mut self) {
        match self.page {
            Page::Browser => {
                let items = self.browser.all_files_in_selected_folder();
                if items.is_empty() {
                    self.status_msg = String::from("No audio files here");
                    return;
                }
                let count = items.len();
                let first_name = items[0].name.clone();
                let entries: Vec<(String, PathBuf, Option<std::time::Duration>)> = items
                    .into_iter()
                    .map(|f| {
                        let dur = get_duration_from_path(&f.path);
                        (f.name, f.path, dur)
                    })
                    .collect();
                self.queue.add_many_with_duration(entries);
                if count == 1 {
                    self.status_msg = format!("Added: {}", first_name);
                } else {
                    self.status_msg = format!("Added {} tracks to queue", count);
                }
            }
            Page::Playlist => {
                self.status_msg = String::from("Switch to Browser (Tab) to add songs");
            }
            Page::Help | Page::YouTube => {}
        }
    }

    pub fn remove_from_queue(&mut self) {
        if self.page == Page::Playlist {
            let was_playing = self.queue.current_entry_index() == Some(self.queue.selected_index);
            self.queue.remove_selected();
            if was_playing && !self.queue.is_empty() {
                self.play_current_queue_entry();
            } else if self.queue.is_empty() {
                self.player.stop();
            }
            self.status_msg = String::from("Removed from queue");
        }
    }

    pub fn clear_queue(&mut self) {
        self.queue.clear();
        self.player.stop();
        self.status_msg = String::from("Queue cleared");
    }

    // ── Playlist persistence ────────────────────────────────────────────────

    pub fn open_save_input(&mut self) {
        if self.queue.is_empty() {
            self.status_msg = String::from("Queue is empty, nothing to save");
            return;
        }
        self.save_input_open = true;
        self.save_input.clear();
        self.status_msg = String::from("Enter playlist name, Enter to save, Esc to cancel");
    }

    pub fn submit_save_input(&mut self) {
        let name = self.save_input.trim().to_string();
        if name.is_empty() {
            self.status_msg = String::from("Playlist name cannot be empty");
            return;
        }
        match self.playlist_mgr.save(&name, &self.queue.entries) {
            Ok(_)  => self.status_msg = format!("✓ Playlist saved: {}", name),
            Err(e) => self.status_msg = format!("✗ Failed to save: {}", e),
        }
        self.save_input_open = false;
        self.save_input.clear();
    }

    pub fn cancel_save_input(&mut self) {
        self.save_input_open = false;
        self.save_input.clear();
        self.status_msg = String::from("Save cancelled");
    }

    pub fn load_playlist(&mut self, name: &str) {
        match self.playlist_mgr.load(name) {
            Ok(entries) => {
                self.queue.clear();
                for entry in entries {
                    let dur = get_duration_from_path(&entry.path);
                    self.queue.add_with_duration(entry.name, entry.path, dur);
                }
                self.status_msg = format!("✓ Playlist loaded: {}", name);
            }
            Err(e) => self.status_msg = format!("✗ Failed to load: {}", e),
        }
    }

    pub fn open_picker(&mut self) {
        match self.playlist_mgr.list_playlists() {
            Ok(list) => {
                if list.is_empty() {
                    self.status_msg = String::from("No saved playlists found — press Y to save first");
                    return;
                }
                self.picker_playlists = list;
                self.picker_selected = 0;
                self.picker_open = true;
                self.status_msg = String::from("↑↓ select  Enter load  D delete  Esc cancel");
            }
            Err(e) => {
                self.status_msg = format!("✗ Failed to list playlists: {}", e);
            }
        }
    }

    pub fn close_picker(&mut self) {
        self.picker_open = false;
        self.picker_playlists.clear();
        self.picker_selected = 0;
    }

    pub fn delete_selected_playlist(&mut self) {
        if !self.picker_open || self.picker_playlists.is_empty() {
            return;
        }
        let name = self.picker_playlists[self.picker_selected].clone();
        match self.playlist_mgr.delete(&name) {
            Ok(_) => {
                self.picker_playlists.remove(self.picker_selected);
                if self.picker_selected >= self.picker_playlists.len() && !self.picker_playlists.is_empty() {
                    self.picker_selected = self.picker_playlists.len() - 1;
                }
                if self.picker_playlists.is_empty() {
                    self.close_picker();
                }
                self.status_msg = format!("✓ Playlist deleted: {}", name);
            }
            Err(e) => {
                self.status_msg = format!("✗ Failed to delete: {}", e);
            }
        }
    }

    // ── Visualizer ───────────────────────────────────────────────────────────

    pub fn cycle_visualizer(&mut self) {
        let next = self.visualizer.mode.next();
        let label = next.label();
        self.visualizer = Visualizer::new(next)
            .with_sensitivity(self.visualizer.sensitivity);
        self.status_msg = format!("Visualizer: {}", label);
    }

    // ── Shuffle / Repeat ────────────────────────────────────────────────────

    pub fn toggle_shuffle(&mut self) {
        self.queue.toggle_shuffle();
        let state = if self.queue.shuffle { "ON" } else { "OFF" };
        self.status_msg = format!("Shuffle: {}", state);
    }

    pub fn cycle_repeat(&mut self) {
        self.queue.cycle_repeat();
        let mode = match &self.queue.repeat {
            crate::queue::RepeatMode::Off => "Off",
            crate::queue::RepeatMode::All => "All",
            crate::queue::RepeatMode::One => "One",
        };
        self.status_msg = format!("Repeat: {}", mode);
    }

    // ── Playback ─────────────────────────────────────────────────────────────

    pub fn play_or_pause(&mut self) {
        if self.queue.is_empty() {
            self.status_msg = String::from("Queue is empty — add songs from Browser (Tab)");
            return;
        }

        let current_path = self.player.state().current_path.clone();
        let status       = self.player.state().status.clone();
        let sel_path     = self.queue.selected_entry().map(|e| e.path.clone());
        let playing_same = current_path.as_ref() == sel_path.as_ref()
            && status != PlayStatus::Stopped;

        if playing_same {
            self.player.toggle_pause();
            let name = self.player.state().current_name.clone();
            self.status_msg = match self.player.state().status {
                PlayStatus::Playing => format!("▶  {}", name),
                PlayStatus::Paused  => format!("⏸  {}", name),
                PlayStatus::Stopped => String::new(),
            };
        } else {
            self.queue.jump_to_selected();
            self.play_current_queue_entry();
        }
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.status_msg = String::from("Stopped");
    }

    pub fn next_track(&mut self) {
        if self.queue.is_empty() {
            self.status_msg = String::from("Queue is empty");
            return;
        }
        if self.queue.next() {
            self.play_current_queue_entry();
        } else {
            self.player.stop();
            self.status_msg = String::from("End of queue");
        }
    }

    pub fn prev_track(&mut self) {
        if self.queue.is_empty() {
            self.status_msg = String::from("Queue is empty");
            return;
        }
        self.queue.prev();
        self.play_current_queue_entry();
    }

    pub fn volume_up(&mut self) {
        self.player.volume_up();
        let vol = (self.player.state().volume * 100.0).round() as u32;
        self.status_msg = format!("Volume: {}%", vol);
    }

    pub fn volume_down(&mut self) {
        self.player.volume_down();
        let vol = (self.player.state().volume * 100.0).round() as u32;
        self.status_msg = format!("Volume: {}%", vol);
    }

    pub fn seek_forward(&mut self) {
        self.player.seek_forward(5.0);
        self.status_msg = format!(
            "⏩ {:02}:{:02}",
            self.player.state().elapsed.as_secs() / 60,
            self.player.state().elapsed.as_secs() % 60
        );
    }

    pub fn seek_backward(&mut self) {
        self.player.seek_backward(5.0);
        self.status_msg = format!(
            "⏪ {:02}:{:02}",
            self.player.state().elapsed.as_secs() / 60,
            self.player.state().elapsed.as_secs() % 60
        );
    }

    pub fn seek_ratio(&mut self, ratio: f64) {
        self.player.seek_ratio(ratio);
        self.status_msg = format!(
            "⏩ {:02}:{:02}",
            self.player.state().elapsed.as_secs() / 60,
            self.player.state().elapsed.as_secs() % 60
        );
    }

    fn play_current_queue_entry(&mut self) {
        if let Some(entry) = self.queue.current_entry() {
            let path = entry.path.clone();
            let name = entry.name.clone();
            if let Some(idx) = self.queue.current_entry_index() {
                self.queue.selected_index = idx;
            }
            match self.player.play(&path, &name) {
                Ok(_)  => self.status_msg = format!("▶  {}", name),
                Err(e) => self.status_msg = format!("Error: {}", e),
            }
        }
    }

    /// Called every tick
    pub fn tick(&mut self) {
        self.player.tick();
        self.check_yt_download();

        let is_playing = self.player.state().status == PlayStatus::Playing;
        let elapsed    = self.player.state().elapsed;

        let (samples, sample_rate, channels) = if is_playing {
            let fft_size = 1024;
            let s = self.player.get_audio_samples(fft_size);
            if !s.is_empty() {
                (Some(s), self.player.get_sample_rate(), self.player.get_channels())
            } else {
                (None, 44100, 2)
            }
        } else {
            (None, 44100, 2)
        };

        self.visualizer.update(elapsed, is_playing, samples.as_deref(), sample_rate, channels);

        self.library.poll();

        if self.player.state().track_ended {
            self.auto_next();
        }
    }

    fn auto_next(&mut self) {
        if self.queue.is_empty() {
            self.status_msg = String::from("Playback finished");
            return;
        }
        if self.queue.next() {
            self.play_current_queue_entry();
        } else {
            self.status_msg = String::from("Queue finished");
        }
    }

    pub fn refresh_library(&mut self) {
        self.library.scan_in_progress = true;
        self.status_msg = "Rescanning library...".to_string();
        if let Err(e) = self.library.refresh() {
            self.status_msg = format!("Library scan error: {}", e);
            self.library.scan_in_progress = false;
            return;
        }
        self.status_msg = format!("Library refreshed: {}", self.library.format_stats());
    }

    pub fn cycle_theme(&mut self) {
        let next = self.theme.next();
        self.theme = next;
        self.status_msg = format!("Theme: {}", self.theme.name);
    }

    pub fn quit(&mut self) {
        self.player.stop();
        self.running = false;
    }

    // ═════════════════════════════════════════════════════════════════════════
    // YOUTUBE
    // ═════════════════════════════════════════════════════════════════════════

    pub fn yt_submit_input(&mut self) -> Result<()> {
        let input = self.yt_state.input.clone();
        if input.is_empty() {
            return Ok(());
        }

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

    fn yt_enter(&mut self) -> Result<()> {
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

    fn yt_back(&mut self) {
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
        if idx >= self.yt_state.results.len() {
            return Ok(());
        }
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
        if idx >= self.yt_state.results.len() {
            return Ok(());
        }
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
        if idx >= self.yt_state.results.len() {
            return Ok(());
        }
        let video = self.yt_state.results[idx].clone();
        let url = video.url.clone();

        match self.yt_backend.play_video(&url) {
            Ok(_) => self.status_msg = format!("🎬 Opening video: {}", truncate_str(&video.title, 40)),
            Err(e) => self.status_msg = format!("Video error: {}", e),
        }
        Ok(())
    }

    fn check_yt_download(&mut self) {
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

pub fn truncate_str(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            chars[..max.saturating_sub(1)].iter().collect::<String>()
        )
    }
}
