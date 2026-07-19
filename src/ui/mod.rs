pub mod components;
pub mod tab_bar;
pub mod player_bar;
pub mod overlays;
pub mod help_page;
pub mod eq_page;
pub mod playlist_page;
pub mod browser_page;
pub mod youtube_page;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
};

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(4),
            Constraint::Length(1),
        ])
        .split(area);

    tab_bar::render(frame, app, chunks[0]);
    render_body(frame, app, chunks[1]);
    player_bar::render(frame, app, chunks[2]);
    player_bar::render_hints(frame, app, chunks[3]);

    if app.picker_open {
        overlays::render_picker(frame, app, area);
    }

    if app.save_input_open {
        overlays::render_save_input(frame, app, area);
    }
}

fn render_body(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    match app.page {
        crate::app::Page::Playlist => playlist_page::render(frame, app, area),
        crate::app::Page::Browser  => browser_page::render(frame, app, area),
        crate::app::Page::YouTube  => youtube_page::render(frame, app, area),
        crate::app::Page::Help     => help_page::render(frame, app, area),
        crate::app::Page::Eq       => eq_page::render(frame, app, area),
    }
}
