use std::collections::VecDeque;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use id3::TagLike;
use rodio::{Decoder, Source};

use crate::player::model::SAMPLE_RING_CAPACITY;

pub struct SampleSource<S> {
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
    fn current_frame_len(&self) -> Option<usize> { self.inner.current_frame_len() }
    fn channels(&self) -> u16 { self.inner.channels() }
    fn sample_rate(&self) -> u32 { self.inner.sample_rate() }
    fn total_duration(&self) -> Option<Duration> { self.inner.total_duration() }
}

pub struct DecodedAudio {
    pub source:     SampleSource<Decoder<BufReader<File>>>,
    pub duration:   Option<Duration>,
    pub ring:       Arc<Mutex<VecDeque<f32>>>,
    pub sample_rate: u32,
    pub channels:   u16,
}

pub fn decode_file(path: &Path) -> Result<DecodedAudio, anyhow::Error> {
    use anyhow::Context;

    let file = File::open(path)
        .with_context(|| format!("Cannot open file: {}", path.display()))?;
    let decoder = Decoder::new(BufReader::new(file))
        .with_context(|| format!("Cannot decode audio: {}", path.display()))?;

    let duration = decoder.total_duration();
    let sample_rate = decoder.sample_rate();
    let channels = decoder.channels();

    let ring = Arc::new(Mutex::new(VecDeque::with_capacity(SAMPLE_RING_CAPACITY)));
    let ring_clone = ring.clone();
    let source = SampleSource {
        inner: decoder,
        ring: ring_clone,
        max_samples: SAMPLE_RING_CAPACITY,
    };

    Ok(DecodedAudio { source, duration, ring, sample_rate, channels })
}

pub fn read_audio_metadata(path: &Path) -> (String, String) {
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
        "ogg" | "wav" | "m4a" => {
            if let Ok(tag) = id3::Tag::read_from_path(path) {
                (
                    tag.artist().unwrap_or("Unknown Artist").to_string(),
                    tag.album().unwrap_or("Unknown Album").to_string(),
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

    match ext.as_str() {
        "mp3" | "ogg" | "wav" | "m4a" => {
            if let Ok(tag) = id3::Tag::read_from_path(path) {
                return tag.duration().map(|d| Duration::from_secs(d as u64));
            }
        }
        "flac" => {
            if let Ok(tag) = metaflac::Tag::read_from_path(path) {
                return tag.get_vorbis("DURATION")
                    .and_then(|mut v| v.next())
                    .and_then(|s| s.parse::<f64>().ok())
                    .map(Duration::from_secs_f64);
            }
        }
        _ => {}
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_unknown_format() {
        let path = Path::new("/nonexistent/file.xyz");
        let (artist, album) = read_audio_metadata(path);
        assert_eq!(artist, "Unknown Artist");
        assert_eq!(album, "Unknown Album");
    }

    #[test]
    fn test_get_duration_nonexistent() {
        let path = Path::new("/nonexistent/file.mp3");
        assert!(get_duration_from_path(path).is_none());
    }

    #[test]
    fn test_generate_wav() {
        let path = std::env::temp_dir().join("tmusic10_test_gen.wav");
        let sample_rate = 44100u32;
        let num_channels: u16 = 1;
        let bits_per_sample: u16 = 16;
        let num_samples = 4410;
        let block_align = num_channels * (bits_per_sample / 8);
        let data_size = num_samples * block_align as usize;
        let file_size = 36 + data_size;

        let mut bytes: Vec<u8> = Vec::new();
        bytes.extend(b"RIFF");
        bytes.extend(&(file_size as u32).to_le_bytes());
        bytes.extend(b"WAVE");
        bytes.extend(b"fmt ");
        bytes.extend(&16u32.to_le_bytes());
        bytes.extend(&1u16.to_le_bytes());
        bytes.extend(&num_channels.to_le_bytes());
        bytes.extend(&sample_rate.to_le_bytes());
        bytes.extend(&(sample_rate * num_channels as u32 * (bits_per_sample / 8) as u32).to_le_bytes());
        bytes.extend(&block_align.to_le_bytes());
        bytes.extend(&bits_per_sample.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(&(data_size as u32).to_le_bytes());
        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let sample = (t * 440.0 * 2.0 * std::f64::consts::PI).sin();
            let amp = (sample * 0.5 * 32767.0) as i16;
            bytes.extend(&amp.to_le_bytes());
        }

        std::fs::write(&path, &bytes).unwrap();
        assert!(path.exists());
        assert!(path.metadata().unwrap().len() > 44);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn test_metadata_mp3_with_id3() {
        use std::io::Write;
        let dir = std::env::temp_dir().join("tmusic10_test_mp3_meta");
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join("test.mp3");
        let artist = "Test Artist";
        let album = "Test Album";

        let mut id3_tag = id3::Tag::new();
        id3_tag.set_artist(artist);
        id3_tag.set_album(album);

        let _ = std::fs::write(&path, b"");
        let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        id3_tag.write_to(&mut file, id3::Version::Id3v24).unwrap();
        let mut mp3_data = vec![0xff, 0xfb, 0x90, 0x00];
        mp3_data.extend(vec![0u8; 100]);
        file.write_all(&mp3_data).ok();
        drop(file);

        let (parsed_artist, parsed_album) = read_audio_metadata(&path);
        assert_eq!(parsed_artist, artist);
        assert_eq!(parsed_album, album);

        std::fs::remove_dir_all(&dir).ok();
    }
}
