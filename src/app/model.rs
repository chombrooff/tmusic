use std::sync::{Arc, Mutex};

use crate::mpris::MprisActions;

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Playlist,
    Browser,
    Help,
    YouTube,
    Eq,
}

pub enum MprisCommand {
    PlayPause, Pause, Play, Stop, Next, Previous,
    Seek(i64), SetVolume(f64), SetLoopStatus(String), SetShuffle(bool),
}

pub struct MprisActionHandler {
    pub cmd_queue: Arc<Mutex<Vec<MprisCommand>>>,
}

impl MprisActionHandler {
    pub fn new(cmd_queue: Arc<Mutex<Vec<MprisCommand>>>) -> Self {
        MprisActionHandler { cmd_queue }
    }
}

impl MprisActions for MprisActionHandler {
    fn play_pause(&mut self) { self.cmd_queue.lock().unwrap().push(MprisCommand::PlayPause); }
    fn pause(&mut self) { self.cmd_queue.lock().unwrap().push(MprisCommand::Pause); }
    fn play(&mut self) { self.cmd_queue.lock().unwrap().push(MprisCommand::Play); }
    fn stop(&mut self) { self.cmd_queue.lock().unwrap().push(MprisCommand::Stop); }
    fn next(&mut self) { self.cmd_queue.lock().unwrap().push(MprisCommand::Next); }
    fn previous(&mut self) { self.cmd_queue.lock().unwrap().push(MprisCommand::Previous); }
    fn seek(&mut self, offset: i64) { self.cmd_queue.lock().unwrap().push(MprisCommand::Seek(offset)); }
    fn set_volume(&mut self, vol: f64) { self.cmd_queue.lock().unwrap().push(MprisCommand::SetVolume(vol)); }
    fn set_loop_status(&mut self, status: String) { self.cmd_queue.lock().unwrap().push(MprisCommand::SetLoopStatus(status)); }
    fn set_shuffle(&mut self, shuffle: bool) { self.cmd_queue.lock().unwrap().push(MprisCommand::SetShuffle(shuffle)); }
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
    pub results:   Vec<crate::youtube::YouTubeVideo>,
    pub selected:  usize,
    pub input:     String,
    pub dl_shared: Option<Arc<Mutex<Option<anyhow::Result<crate::youtube::YouTubeDownloadResult>>>>>,
    pub dl_title:  String,
    pub status:    String,
    pub availability: crate::youtube::YouTubeAvailability,
}

pub struct EqState {
    pub selected_band: usize,
}

impl EqState {
    pub fn new() -> Self { EqState { selected_band: 0 } }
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
