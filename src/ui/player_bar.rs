use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Gauge, Paragraph},
};

use crate::app::{App, Page, YouTubeMode};
use crate::player::PlayStatus;
use crate::ui::components::{bold, dim_style, style, style_bg, strip_ext};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let ps = app.player.state();

    let (status_icon, bar_col) = match ps.status {
        PlayStatus::Playing => ("▶ ", t.light_green),
        PlayStatus::Paused  => ("⏸ ", t.light_yellow),
        PlayStatus::Stopped => ("■ ", t.dark_gray),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(style(bar_col))
        .style(style_bg(t.white, t.black));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(inner);

    let track_name = if ps.current_name.is_empty() {
        "No track loaded".to_string()
    } else {
        strip_ext(&ps.current_name)
    };

    let elapsed     = ps.elapsed;
    let elapsed_str = format!("{:02}:{:02}", elapsed.as_secs() / 60, elapsed.as_secs() % 60);

    let total_str = match ps.total_duration {
        Some(d) => format!("{:02}:{:02}", d.as_secs() / 60, d.as_secs() % 60),
        None => "--:--".to_string(),
    };

    let vol  = (ps.volume * 100.0).round() as u32;
    let shuf = if app.queue.shuffle { " 🔀" } else { "" };
    let rep  = app.queue.repeat.label();
    let rep  = if rep.trim().is_empty() { String::new() } else { format!(" {}", rep) };

    let pos_str = if !app.queue.is_empty() {
        format!(" [{}/{}]", app.queue.play_pos + 1, app.queue.len())
    } else {
        String::new()
    };

    let top_row = Line::from(vec![
        Span::styled(format!(" {}", status_icon), bold(bar_col)),
        Span::styled(&track_name, bold(t.white)),
        Span::styled(&pos_str, style(t.dark_gray)),
        Span::styled("  ", style(t.white)),
        Span::styled(&elapsed_str, style(t.gray)),
        Span::styled(" / ", style(t.dark_gray)),
        Span::styled(&total_str, style(t.dark_gray)),
        Span::styled(shuf, style(t.magenta)),
        Span::styled(&rep,  style(t.magenta)),
        Span::styled(format!("  🔊 {}%", vol), style(t.gray)),
    ]);

    frame.render_widget(Paragraph::new(top_row), rows[0]);

    let ratio = if ps.status != PlayStatus::Stopped {
        match ps.total_duration {
            Some(total) if total.as_secs_f64() > 0.0 => {
                (ps.elapsed.as_secs_f64() / total.as_secs_f64()).min(1.0)
            }
            _ => (ps.elapsed.as_secs_f64() % 300.0 / 300.0).min(1.0)
        }
    } else {
        0.0
    };

    frame.render_widget(
        Gauge::default()
            .gauge_style(style_bg(bar_col, t.black))
            .ratio(ratio)
            .label(""),
        rows[1],
    );
}

pub fn render_hints(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let hints = match app.page {
        Page::Playlist => " Spc:play  ←→:seek  S:stop  N:next  P:prev  +:vol  D:remove  C:clear  Z:shuf  R:repeat  T:theme  V:visual  Y:save  L:load  Tab:page  Q:quit",
        Page::Browser  => " Enter:open/play  A:add  Bksp:collapse  ↑↓:navigate  Tab:page  Q:quit",
        Page::YouTube  => {
            if !app.yt_state.availability.is_available() && app.yt_state.mode == YouTubeMode::Menu {
                " YouTube tidak tersedia — Tab:page  Q:quit"
            } else {
                match app.yt_state.mode {
                    YouTubeMode::Menu => " Enter:select  Tab:page  Q:quit",
                    YouTubeMode::SearchInput | YouTubeMode::UrlInput => " Type & Enter:submit  Esc:cancel",
                    YouTubeMode::SearchResults => " Enter:play  D:save  V:video  Esc:back  Tab:page  Q:quit",
                    YouTubeMode::Downloading => " Downloading... please wait",
                }
            }
        },
        Page::Help     => " 1/2/3/4:page  Tab:cycle  Q:quit",
        Page::Eq       => " ↑↓:band  ←→:gain  Space:toggle  R:reset  E/Esc:close  Q:quit",
    };

    let msg = if app.save_input_open {
        " Type name, Enter save, Esc cancel".to_string()
    } else if app.picker_open {
        " ↑↓ select  Enter load  D delete  Esc cancel".to_string()
    } else {
        format!(" {}", &app.status_msg)
    };

    let line = Line::from(vec![
        Span::styled(msg, bold(t.accent)),
        Span::styled(" │ ", dim_style()),
        Span::styled(hints, style(t.dark_gray)),
    ]);

    frame.render_widget(
        Paragraph::new(line).style(style_bg(t.white, t.black)),
        area,
    );
}
