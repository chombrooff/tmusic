use crate::app::model::MprisCommand;
use crate::app::service::App;
use crate::mpris::MprisState;
use crate::player::PlayStatus;

impl App {
    pub fn process_mpris_commands(&mut self) {
        let commands = self.mpris_cmd_queue.lock().unwrap().drain(..).collect::<Vec<_>>();
        for cmd in commands {
            match cmd {
                MprisCommand::PlayPause => self.play_or_pause(),
                MprisCommand::Pause => if self.player.state().status == PlayStatus::Playing { self.play_or_pause(); }
                MprisCommand::Play => {
                    if self.player.state().status == PlayStatus::Paused { self.play_or_pause(); }
                    else if self.player.state().status == PlayStatus::Stopped && !self.queue.is_empty() {
                        self.play_current_queue_entry();
                    }
                }
                MprisCommand::Stop => self.stop(),
                MprisCommand::Next => self.next_track(),
                MprisCommand::Previous => self.prev_track(),
                MprisCommand::Seek(offset) => {
                    let secs = offset as f64 / 1_000_000.0;
                    if secs >= 0.0 { self.player.seek_forward(secs); }
                    else { self.player.seek_backward(-secs); }
                }
                MprisCommand::SetVolume(vol) => self.player.set_volume(vol as f32),
                MprisCommand::SetLoopStatus(status) => {
                    match status.as_str() {
                        "None" => { while self.queue.repeat != crate::queue::RepeatMode::Off { self.queue.cycle_repeat(); } }
                        "Playlist" => { while self.queue.repeat != crate::queue::RepeatMode::All { self.queue.cycle_repeat(); } }
                        "Track" => { while self.queue.repeat != crate::queue::RepeatMode::One { self.queue.cycle_repeat(); } }
                        _ => {}
                    }
                }
                MprisCommand::SetShuffle(shuffle) => {
                    if shuffle != self.queue.shuffle { self.queue.toggle_shuffle(); }
                }
            }
        }
    }

    pub fn sync_mpris_state(&mut self) {
        if let Some(server) = &self._mpris_server {
            let ps = self.player.state();
            let status = match ps.status {
                PlayStatus::Playing => "Playing",
                PlayStatus::Paused => "Paused",
                PlayStatus::Stopped => "Stopped",
            };
            let loop_status = match &self.queue.repeat {
                crate::queue::RepeatMode::Off => "None",
                crate::queue::RepeatMode::All => "Playlist",
                crate::queue::RepeatMode::One => "Track",
            };
            let mpris_state = MprisState {
                status: status.to_string(),
                title: ps.current_name.clone(),
                artist: ps.artist.clone(),
                album: ps.album.clone(),
                length: ps.total_duration.unwrap_or_default(),
                position: ps.elapsed,
                volume: ps.volume as f64,
                shuffle: self.queue.shuffle,
                loop_status: loop_status.to_string(),
            };
            server.update_state(mpris_state);
        }
    }
}
