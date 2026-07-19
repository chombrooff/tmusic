use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Result;

use crate::browser::Browser;
use crate::config::Config;
use crate::library::MusicLibrary;
use crate::lyrics::Lyrics;
use crate::mpris::MprisServer;
use crate::player::{get_duration_from_path, PlayStatus, Player};
use crate::queue::Queue;
use crate::visualizer::Visualizer;
use crate::playlist::PlaylistManager;
use crate::theme::Theme;
use crate::youtube::{YouTubeBackend, detect_backend};
use crate::app::model::{
    Page, MprisCommand, MprisActionHandler, YouTubeMode, YouTubeState, EqState,
};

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

    pub config: Config,
    pub notif_last_title: String,

    pub eq_state: EqState,

    pub lyrics: Lyrics,
    pub lyrics_path: Option<PathBuf>,

    pub mpris_cmd_queue: Arc<Mutex<Vec<MprisCommand>>>,
    pub _mpris_server: Option<MprisServer>,
}

impl App {
    pub fn new(visualizer: Visualizer, default_volume: f32, config: &Config) -> Result<Self> {
        let (yt_backend, yt_availability) = detect_backend();

        let mut library = MusicLibrary::new();
        library.init()?;

        let lib_stat = library.format_stats();

        let mut player = Player::new()?;
        player.set_volume(default_volume);
        player.set_crossfade(config.crossfade.enabled, config.crossfade.duration_secs);

        let theme = Theme::from_config(&config.theme);

        let mpris_cmd_queue: Arc<Mutex<Vec<MprisCommand>>> = Arc::new(Mutex::new(Vec::new()));
        let mpris_handler = MprisActionHandler::new(mpris_cmd_queue.clone());
        let mpris_server = MprisServer::new(Arc::new(Mutex::new(mpris_handler)));

        Ok(App {
            config:           config.clone(),
            notif_last_title: String::new(),
            page:             Page::Playlist,
            browser:          Browser::new()?,
            queue:            Queue::new(),
            player,
            running:          true,
            status_msg:       format!(
                "TMusic10 ready — Tab: page   Spc: play   Z: shuffle   R: repeat   V: visual   Y: save   L: load   Q: quit    {}",
                lib_stat
            ),
            visualizer,
            library,
            playlist_mgr:     PlaylistManager::new()?,
            theme,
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
            eq_state: EqState::new(),
            lyrics: Lyrics::empty(),
            lyrics_path: None,
            mpris_cmd_queue,
            _mpris_server: Some(mpris_server),
        })
    }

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
            Page::Help | Page::YouTube | Page::Eq => {}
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
        if !self.picker_open || self.picker_playlists.is_empty() { return; }
        let name = self.picker_playlists[self.picker_selected].clone();
        match self.playlist_mgr.delete(&name) {
            Ok(_) => {
                self.picker_playlists.remove(self.picker_selected);
                if self.picker_selected >= self.picker_playlists.len() && !self.picker_playlists.is_empty() {
                    self.picker_selected = self.picker_playlists.len() - 1;
                }
                if self.picker_playlists.is_empty() { self.close_picker(); }
                self.status_msg = format!("✓ Playlist deleted: {}", name);
            }
            Err(e) => self.status_msg = format!("✗ Failed to delete: {}", e),
        }
    }

    pub fn cycle_visualizer(&mut self) {
        let next = self.visualizer.mode.next();
        let label = next.label();
        self.visualizer = Visualizer::new(next)
            .with_sensitivity(self.visualizer.sensitivity);
        self.status_msg = format!("Visualizer: {}", label);
    }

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
        self.status_msg = format!("⏩ {:02}:{:02}",
            self.player.state().elapsed.as_secs() / 60,
            self.player.state().elapsed.as_secs() % 60);
    }

    pub fn seek_backward(&mut self) {
        self.player.seek_backward(5.0);
        self.status_msg = format!("⏪ {:02}:{:02}",
            self.player.state().elapsed.as_secs() / 60,
            self.player.state().elapsed.as_secs() % 60);
    }

    pub fn seek_ratio(&mut self, ratio: f64) {
        self.player.seek_ratio(ratio);
        self.status_msg = format!("⏩ {:02}:{:02}",
            self.player.state().elapsed.as_secs() / 60,
            self.player.state().elapsed.as_secs() % 60);
    }

    pub fn play_current_queue_entry(&mut self) {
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

    pub fn tick(&mut self) {
        self.player.tick();
        self.check_yt_download();
        self.update_notification();
        self.process_mpris_commands();
        self.sync_mpris_state();
        self.update_lyrics();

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

    fn update_notification(&mut self) {
        if !self.config.notifications.enabled { return; }
        let title = self.player.state().current_name.clone();
        if title.is_empty() || title == self.notif_last_title { return; }
        self.notif_last_title = title.clone();
        let artist = &self.player.state().artist;
        let summary = if artist == "Unknown Artist" || artist.is_empty() {
            title
        } else {
            format!("{} — {}", artist, title)
        };
        let _ = std::process::Command::new("notify-send")
            .args(["-a", "TMusic10", "-i", "audio-headphones", &summary])
            .output();
    }
}
