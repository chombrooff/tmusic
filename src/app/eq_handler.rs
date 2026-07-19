use crate::app::model::Page;
use crate::app::service::App;
use crate::equalizer::{EQ_BANDS, BAND_COUNT};

impl App {
    pub fn toggle_eq_page(&mut self) {
        if self.page == Page::Eq {
            self.set_page(Page::Playlist);
        } else {
            self.set_page(Page::Eq);
        }
    }

    pub fn eq_toggle_enabled(&mut self) {
        self.player.eq_mut().toggle();
        let state = if self.player.eq().is_enabled() { "ON" } else { "OFF" };
        self.status_msg = format!("Equalizer: {}", state);
    }

    pub fn eq_reset(&mut self) {
        self.player.eq_mut().reset();
        self.status_msg = "Equalizer reset to flat".to_string();
    }

    pub fn eq_adjust_gain(&mut self, delta: f64) {
        let band = self.eq_state.selected_band;
        if band < BAND_COUNT {
            let current = self.player.eq().get_gain(band);
            let new_val = (current + delta).clamp(-12.0, 12.0);
            self.player.eq_mut().set_gain(band, new_val);
            let (_freq, label) = EQ_BANDS[band];
            let db = if new_val >= 0.0 { format!("+{:.1}", new_val) } else { format!("{:.1}", new_val) };
            self.status_msg = format!("EQ {}: {} dB", label, db);
        }
    }
}
