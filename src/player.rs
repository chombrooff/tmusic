use std::collections::VecDeque;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use id3::TagLike;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

// ── Sample interceptor for real-time audio visualization ────────────────

pub const SAMPLE_RING_CAPACITY: usize = 8192;

struct SampleSource<S> {
    inner: S,
    ring: Arc<Mutex<VecDeque<f32>>>,
    max_samples: usize,
}

impl<S> Iterator for SampleSource<S>
where
    S: Source<Item = i16>,
{
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let sample = self.inner.next()?;
        if let Ok(mut ring) = self.ring.try_lock() {
            let f = sample as f32 / 32768.0;
            ring.push_back(f);
            while ring.len() > self.max_samples {
                ring.pop_front();
            }
        }
        Some(sample)
    }
}

impl<S> Source for SampleSource<S>
where
    S: Source<Item = i16>,
{
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }
    fn channels(&self) -> u16 {
        self.inner.channels()
    }
    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlayStatus {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub status:         PlayStatus,
    pub current_path:   Option<PathBuf>,
    pub current_name:   String,
    pub artist:         String,
    pub album:          String,
    pub elapsed:        Duration,
    pub total_duration: Option<Duration>,
    pub volume:         f32,
    pub track_ended:    bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        PlayerState {
            status:         PlayStatus::Stopped,
            current_path:   None,
            current_name:   String::new(),
            artist:         String::new(),
            album:          String::new(),
            elapsed:        Duration::ZERO,
            total_duration: None,
            volume:         1.0,
            track_ended:    false,
        }
    }
}

pub struct Player {
    _stream:        OutputStream,
    _stream_handle: OutputStreamHandle,
    sink:           Option<Sink>,
    state:          PlayerState,
    play_started:   Option<Instant>,
    pause_elapsed:  Duration,
    // Audio capture for visualizer
    sample_ring:        Option<Arc<Mutex<VecDeque<f32>>>>,
    capture_sample_rate: u32,
    capture_channels:    u16,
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
        })
    }

    pub fn play(&mut self, path: &Path, name: &str) -> Result<()> {
        self.sink = None;

        let file = File::open(path)
            .with_context(|| format!("Cannot open file: {}", path.display()))?;
        let source = Decoder::new(BufReader::new(file))
            .with_context(|| format!("Cannot decode audio: {}", path.display()))?;

        let total_duration = source.total_duration();
        self.capture_sample_rate = source.sample_rate();
        self.capture_channels = source.channels();

        let ring = Arc::new(Mutex::new(VecDeque::with_capacity(SAMPLE_RING_CAPACITY)));
        let ring_clone = ring.clone();
        let intercepted = SampleSource {
            inner: source,
            ring: ring_clone,
            max_samples: SAMPLE_RING_CAPACITY,
        };

        let sink = Sink::try_new(&self._stream_handle)
            .context("Failed to create audio sink")?;

        sink.set_volume(self.state.volume);
        sink.append(intercepted);

        self.sample_ring = Some(ring);

        let (artist, album) = read_audio_metadata(path);

        self.sink          = Some(sink);
        self.play_started  = Some(Instant::now());
        self.pause_elapsed = Duration::ZERO;

        self.state.status         = PlayStatus::Playing;
        self.state.current_path   = Some(path.to_path_buf());
        self.state.current_name   = name.to_string();
        self.state.artist         = artist;
        self.state.album          = album;
        self.state.elapsed        = Duration::ZERO;
        self.state.total_duration = total_duration;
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
        self.sink          = None;
        self.play_started  = None;
        self.pause_elapsed = Duration::ZERO;
        self.sample_ring   = None;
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

        if self.state.status == PlayStatus::Playing {
            if let Some(started) = self.play_started {
                self.state.elapsed = self.pause_elapsed + started.elapsed();
            }
            if let Some(sink) = &self.sink {
                if sink.empty() {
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

    /// Get the latest audio samples from the ring buffer (for visualizer)
    pub fn get_audio_samples(&self, max: usize) -> Vec<f32> {
        self.sample_ring.as_ref().map_or(Vec::new(), |ring| {
            if let Ok(buf) = ring.lock() {
                let len = buf.len();
                let start = len.saturating_sub(max);
                buf.iter().skip(start).take(max).copied().collect()
            } else {
                Vec::new()
            }
        })
    }

    pub fn get_sample_rate(&self) -> u32 { self.capture_sample_rate }
    pub fn get_channels(&self) -> u16    { self.capture_channels }

    pub fn state(&self) -> &PlayerState { &self.state }
}

fn read_audio_metadata(path: &Path) -> (String, String) {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "mp3" => {
            if let Ok(tag) = id3::Tag::read_from_path(path) {
                (
                    tag.artist().unwrap_or("Unknown Artist").to_string(),
                    tag.album().unwrap_or("Unknown Album").to_string(),
                )
            } else {
                ("Unknown Artist".to_string(), "Unknown Album".to_string())
            }
        }
        "flac" => {
            if let Ok(tag) = metaflac::Tag::read_from_path(path) {
                (
                    tag.get_vorbis("ARTIST")
                        .and_then(|mut v| v.next())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "Unknown Artist".to_string()),
                    tag.get_vorbis("ALBUM")
                        .and_then(|mut v| v.next())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "Unknown Album".to_string()),
                )
            } else {
                ("Unknown Artist".to_string(), "Unknown Album".to_string())
            }
        }
        _ => ("Unknown Artist".to_string(), "Unknown Album".to_string()),
    }
}

pub fn get_duration_from_path(path: &Path) -> Option<Duration> {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "mp3" {
        if let Ok(tag) = id3::Tag::read_from_path(path) {
            return tag.duration().map(|d| Duration::from_secs(d as u64));
        }
    }
    None
}
