use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use rodio::{OutputStream, OutputStreamHandle, Sink};

use crate::cover_art;
use crate::equalizer::Equalizer;
use crate::player::crossfade;
use crate::player::decoder::{self, DecodedAudio};
use crate::player::model::{PlayStatus, PlayerState};

pub struct Player {
    _stream:        OutputStream,
    pub(crate) _stream_handle: OutputStreamHandle,
    pub(crate) sink:           Option<Sink>,
    pub(crate) state:          PlayerState,
    pub(crate) play_started:   Option<Instant>,
    pub(crate) pause_elapsed:  Duration,

    sample_ring:        Option<Arc<Mutex<std::collections::VecDeque<f32>>>>,
    capture_sample_rate: u32,
    capture_channels:    u16,

    eq: Equalizer,

    pub(crate) crossfade_enabled: bool,
    pub(crate) crossfade_duration: f64,
    pub(crate) crossfade_sink: Option<Sink>,
    pub(crate) crossfade_path: Option<PathBuf>,
    pub(crate) crossfade_name: String,
    pub(crate) crossfade_active: bool,
    pub(crate) crossfade_start: Option<Instant>,
}

impl Player {
    pub fn new() -> Result<Self> {
        let (stream, stream_handle) =
            OutputStream::try_default().context("Failed to open audio output device")?;
        Ok(Player {
            _stream:            stream,
            _stream_handle:     stream_handle,
            sink:               None,
            state:              PlayerState::default(),
            play_started:       None,
            pause_elapsed:      Duration::ZERO,
            sample_ring:        None,
            capture_sample_rate: 44100,
            capture_channels:     2,
            eq:                  Equalizer::new(44100.0),
            crossfade_enabled:   false,
            crossfade_duration:  3.0,
            crossfade_sink:      None,
            crossfade_path:      None,
            crossfade_name:      String::new(),
            crossfade_active:    false,
            crossfade_start:     None,
        })
    }

    pub fn play(&mut self, path: &Path, name: &str) -> Result<()> {
        if self.crossfade_enabled && self.state.status == PlayStatus::Playing {
            crossfade::start(self, path, name);
            return Ok(());
        }
        self.play_immediate(path, name)
    }

    pub(crate) fn play_immediate(&mut self, path: &Path, name: &str) -> Result<()> {
        self.sink = None;
        self.crossfade_sink = None;
        self.crossfade_active = false;
        self.crossfade_start = None;

        let DecodedAudio { source, duration, ring, sample_rate, channels } =
            decoder::decode_file(path)?;

        self.capture_sample_rate = sample_rate;
        self.capture_channels = channels;
        self.eq.set_sample_rate(sample_rate as f64);

        let sink = Sink::try_new(&self._stream_handle)
            .context("Failed to create audio sink")?;
        sink.set_volume(self.state.volume);
        sink.append(source);

        self.sample_ring = Some(ring);
        let (artist, album) = decoder::read_audio_metadata(path);
        cover_art::extract_cover(path);

        self.sink          = Some(sink);
        self.play_started  = Some(Instant::now());
        self.pause_elapsed = Duration::ZERO;

        self.state.status         = PlayStatus::Playing;
        self.state.current_path   = Some(path.to_path_buf());
        self.state.current_name   = name.to_string();
        self.state.artist         = artist;
        self.state.album          = album;
        self.state.elapsed        = Duration::ZERO;
        self.state.total_duration = duration;
        self.state.track_ended    = false;

        Ok(())
    }

    pub fn toggle_pause(&mut self) {
        if let Some(sink) = &self.sink {
            match self.state.status {
                PlayStatus::Playing => {
                    sink.pause();
                    if let Some(started) = self.play_started {
                        self.pause_elapsed += started.elapsed();
                    }
                    self.play_started = None;
                    self.state.status = PlayStatus::Paused;
                }
                PlayStatus::Paused => {
                    sink.play();
                    self.play_started = Some(Instant::now());
                    self.state.status = PlayStatus::Playing;
                }
                PlayStatus::Stopped => {}
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = &self.sink { sink.stop(); }
        if let Some(sink) = &self.crossfade_sink { sink.stop(); }
        self.sink              = None;
        self.crossfade_sink    = None;
        self.crossfade_active  = false;
        self.play_started      = None;
        self.pause_elapsed     = Duration::ZERO;
        self.sample_ring       = None;
        self.state.status         = PlayStatus::Stopped;
        self.state.elapsed        = Duration::ZERO;
        self.state.total_duration = None;
        self.state.current_name   = String::new();
        self.state.artist         = String::new();
        self.state.album          = String::new();
        self.state.track_ended    = false;
    }

    pub fn seek_forward(&mut self, secs: f64) {
        if self.state.status == PlayStatus::Stopped { return; }
        let current = self.state.elapsed.as_secs_f64();
        let target = current + secs;
        if let Some(total) = self.state.total_duration {
            self.seek_to(Duration::from_secs_f64(target.min(total.as_secs_f64())));
        } else {
            self.seek_to(Duration::from_secs_f64(target));
        }
    }

    pub fn seek_backward(&mut self, secs: f64) {
        if self.state.status == PlayStatus::Stopped { return; }
        let current = self.state.elapsed.as_secs_f64();
        let target = (current - secs).max(0.0);
        self.seek_to(Duration::from_secs_f64(target));
    }

    pub fn seek_to(&mut self, pos: Duration) {
        if let Some(sink) = &self.sink {
            if sink.try_seek(pos).is_ok() {
                self.state.elapsed = pos;
                self.play_started = Some(Instant::now());
                self.pause_elapsed = pos;
            }
        }
    }

    pub fn seek_ratio(&mut self, ratio: f64) {
        let ratio = ratio.clamp(0.0, 1.0);
        if let Some(total) = self.state.total_duration {
            let pos = total.mul_f64(ratio);
            self.seek_to(pos);
        }
    }

    pub fn set_volume(&mut self, v: f32) {
        let v = v.clamp(0.0, 2.0);
        self.state.volume = v;
        if let Some(sink) = &self.sink { sink.set_volume(v); }
    }

    pub fn volume_up(&mut self)   { self.set_volume(self.state.volume + 0.05); }
    pub fn volume_down(&mut self) { self.set_volume(self.state.volume - 0.05); }

    pub fn tick(&mut self) {
        self.state.track_ended = false;

        if self.crossfade_active {
            crossfade::tick(self);
        }

        if self.state.status == PlayStatus::Playing {
            if let Some(started) = self.play_started {
                self.state.elapsed = self.pause_elapsed + started.elapsed();
            }
            if let Some(sink) = &self.sink {
                if sink.empty() {
                    if self.crossfade_active && self.crossfade_sink.is_some() {
                        crossfade::finish(self);
                    } else {
                        self.state.status       = PlayStatus::Stopped;
                        self.state.track_ended  = true;
                        self.state.elapsed      = self.state.total_duration.unwrap_or(self.state.elapsed);
                        self.sink              = None;
                        self.play_started      = None;
                        self.pause_elapsed     = Duration::ZERO;
                    }
                }
            }
        }
    }

    pub fn get_audio_samples(&self, max: usize) -> Vec<f32> {
        let mut samples = self.sample_ring.as_ref().map_or(Vec::new(), |ring| {
            if let Ok(buf) = ring.lock() {
                let len = buf.len();
                let start = len.saturating_sub(max);
                buf.iter().skip(start).take(max).copied().collect()
            } else {
                Vec::new()
            }
        });
        if !samples.is_empty() {
            let mut eq = self.eq.clone();
            eq.process_samples(&mut samples);
        }
        samples
    }

    pub fn eq_mut(&mut self) -> &mut Equalizer { &mut self.eq }
    pub fn eq(&self) -> &Equalizer { &self.eq }

    pub fn get_sample_rate(&self) -> u32 { self.capture_sample_rate }
    pub fn get_channels(&self) -> u16    { self.capture_channels }
    pub fn state(&self) -> &PlayerState { &self.state }

    pub fn set_crossfade(&mut self, enabled: bool, duration_secs: f64) {
        self.crossfade_enabled = enabled;
        self.crossfade_duration = duration_secs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_volume_clamping() {
        let (_stream, handle) = rodio::OutputStream::try_default().unwrap();
        let sink = rodio::Sink::try_new(&handle).unwrap();
        sink.set_volume(0.5);
        assert!((sink.volume() - 0.5).abs() < f32::EPSILON);
        sink.set_volume(2.0);
        assert!((sink.volume() - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_player_volume_methods() {
        let mut player = Player::new().unwrap();
        assert!((player.state().volume - 1.0).abs() < f32::EPSILON);
        player.set_volume(0.5);
        assert!((player.state().volume - 0.5).abs() < f32::EPSILON);
        player.volume_up();
        assert!((player.state().volume - 0.55).abs() < f32::EPSILON);
        player.volume_down();
        assert!((player.state().volume - 0.50).abs() < f32::EPSILON);
        player.set_volume(3.0);
        assert!((player.state().volume - 2.0).abs() < f32::EPSILON);
    }
}
