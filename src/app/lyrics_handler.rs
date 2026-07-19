use crate::app::service::App;
use crate::lyrics::{self as lyrics_mod, Lyrics};

impl App {
    pub fn update_lyrics(&mut self) {
        if let Some(path) = &self.player.state().current_path {
            let needs_reload = self.lyrics_path.as_ref() != Some(path);
            if needs_reload {
                self.lyrics_path = Some(path.clone());
                self.lyrics = lyrics_mod::find_lrc_file(path)
                    .and_then(|p| lyrics_mod::parse_lrc(&p).ok())
                    .unwrap_or_else(Lyrics::empty);
            }
        }
    }
}
