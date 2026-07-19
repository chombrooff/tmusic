use anyhow::Result;

use crate::app::model::Page;
use crate::app::service::App;
use crate::player::get_duration_from_path;

impl App {
    pub fn switch_page(&mut self) {
        self.page = match self.page {
            Page::Playlist => Page::Browser,
            Page::Browser  => Page::YouTube,
            Page::YouTube  => Page::Help,
            Page::Help     => Page::Playlist,
            Page::Eq       => Page::Playlist,
        };
    }

    pub fn set_page(&mut self, p: Page) { self.page = p; }

    pub fn move_up(&mut self) {
        if self.picker_open {
            if self.picker_selected > 0 { self.picker_selected -= 1; }
            return;
        }
        match self.page {
            Page::Playlist => self.queue.move_up(),
            Page::Browser  => self.browser.move_up(),
            Page::YouTube => {
                if (self.yt_state.mode == crate::app::model::YouTubeMode::Menu
                    || self.yt_state.mode == crate::app::model::YouTubeMode::SearchResults)
                    && self.yt_state.selected > 0 {
                        self.yt_state.selected -= 1;
                    }
            }
            Page::Help | Page::Eq => {}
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
                    crate::app::model::YouTubeMode::Menu => 2,
                    crate::app::model::YouTubeMode::SearchResults => {
                        self.yt_state.results.len().saturating_sub(1)
                    }
                    _ => 0,
                };
                if self.yt_state.selected < max { self.yt_state.selected += 1; }
            }
            Page::Help | Page::Eq => {}
        }
    }

    pub fn move_left(&mut self)  {
        if self.page == Page::Eq {
            let band = self.eq_state.selected_band;
            if band > 0 { self.eq_state.selected_band = band - 1; }
        }
    }

    pub fn move_right(&mut self) {
        if self.page == Page::Eq {
            let band = self.eq_state.selected_band;
            if band + 1 < crate::equalizer::BAND_COUNT { self.eq_state.selected_band = band + 1; }
        }
    }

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
                }
            }
            Page::Playlist => {
                self.queue.jump_to_selected();
                self.play_current_queue_entry();
            }
            Page::YouTube => self.yt_enter()?,
            Page::Help | Page::Eq => {}
        }
        Ok(())
    }

    pub fn go_back(&mut self) -> Result<()> {
        if self.page == Page::Eq {
            self.set_page(Page::Playlist);
            return Ok(());
        }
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
}
