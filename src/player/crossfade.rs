use std::time::{Duration, Instant};

use rodio::{Decoder, Sink};
use std::fs::File;
use std::io::BufReader;

use crate::cover_art;
use crate::player::decoder;
use crate::player::service::Player;

pub fn start(player: &mut Player, path: &std::path::Path, name: &str) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return,
    };
    let source = match Decoder::new(BufReader::new(file)) {
        Ok(s) => s,
        Err(_) => return,
    };

    let sink = match Sink::try_new(&player._stream_handle) {
        Ok(s) => s,
        Err(_) => return,
    };
    sink.set_volume(0.0);
    sink.append(source);

    player.crossfade_sink = Some(sink);
    player.crossfade_path = Some(path.to_path_buf());
    player.crossfade_name = name.to_string();
    player.crossfade_active = true;
    player.crossfade_start = Some(Instant::now());
}

pub fn tick(player: &mut Player) {
    if let (Some(cf_start), Some(_total), Some(sink)) =
        (player.crossfade_start, player.state.total_duration, &player.sink)
    {
        let elapsed = cf_start.elapsed().as_secs_f64();
        let progress = (elapsed / player.crossfade_duration).min(1.0);

        let current_vol = player.state.volume * (1.0 - progress as f32);
        sink.set_volume(current_vol);

        if let Some(cf_sink) = &player.crossfade_sink {
            cf_sink.set_volume(player.state.volume * progress as f32);
        }

        if progress >= 1.0 {
            finish(player);
        }
    }
}

pub fn finish(player: &mut Player) {
    if let Some(sink) = &player.sink { sink.stop(); }
    player.sink = player.crossfade_sink.take();
    player.crossfade_active = false;
    player.crossfade_start = None;

    if let Some(path) = player.crossfade_path.take() {
        let name = std::mem::take(&mut player.crossfade_name);
        let (artist, album) = decoder::read_audio_metadata(&path);
        cover_art::extract_cover(&path);

        player.state.current_path = Some(path);
        player.state.current_name = name;
        player.state.artist = artist;
        player.state.album = album;
        player.state.elapsed = Duration::ZERO;
        player.pause_elapsed = Duration::ZERO;
        player.play_started = Some(Instant::now());
    }

    if let Some(sink) = &player.sink {
        sink.set_volume(player.state.volume);
    }
}

#[cfg(test)]
mod tests {
    use crate::player::service::Player;
    use crate::player::PlayStatus;

    #[test]
    fn test_player_crossfade_config() {
        let mut player = Player::new().unwrap();
        player.set_crossfade(true, 3.0);
        assert_eq!(player.state().status, PlayStatus::Stopped);
    }
}
