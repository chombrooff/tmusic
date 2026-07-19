use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, List, ListItem, ListState, Paragraph},
};

use crate::app::App;
use crate::browser::BrowserItem;
use crate::player::PlayStatus;
use crate::ui::components::{bold, bold_bg, style, style_bg, strip_ext};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;

    let lib_stats = format!(
        " 📁 Library: {} tracks • {} artists • {} albums ",
        app.library.track_count(),
        app.library.artist_count(),
        app.library.album_count(),
    );

    let block = Block::default()
        .title(Span::styled(lib_stats, bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    if app.browser.items.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled("  No music found in ~/Music", style(t.dark_gray))),
                Line::from(""),
                Line::from(Span::styled("  Add audio files (mp3, flac, wav, ogg, m4a)", style(t.dark_gray))),
            ])
            .block(block),
            area,
        );
        return;
    }

    let items: Vec<ListItem> = app.browser.items.iter().enumerate()
        .map(|(i, item)| {
            let depth  = item.depth();
            let indent = "  ".repeat(depth + 1);
            let is_sel = i == app.browser.selected;
            let bg_col = if is_sel { t.sel_bg } else { t.black };

            match item {
                BrowserItem::Folder(f) => {
                    let arrow = if f.expanded { "▾ " } else { "▸ " };
                    let count_str = if f.file_count > 0 {
                        format!(" ({} tracks)", f.file_count)
                    } else { String::new() };
                    let (name_col, arrow_col) = if is_sel { (t.white, t.accent) } else { (t.yellow, t.dark_gray) };

                    ListItem::new(Line::from(vec![
                        Span::styled(indent.clone(), style_bg(t.white, bg_col)),
                        Span::styled(arrow, bold(arrow_col)),
                        Span::styled("📁 ", style_bg(t.yellow, bg_col)),
                        Span::styled(&f.name, Style::default().fg(name_col).bg(bg_col).add_modifier(Modifier::BOLD)),
                        Span::styled(count_str, style_bg(t.dark_gray, bg_col)),
                    ]))
                    .style(style_bg(t.white, bg_col))
                }
                BrowserItem::File(f, _) => {
                    let ext = f.path.extension()
                        .and_then(|e| e.to_str()).unwrap_or("").to_uppercase();
                    let in_queue = app.queue.entries.iter().any(|e| e.path == f.path);
                    let now_playing = app.player.state().current_path.as_deref() == Some(f.path.as_path());

                    let (icon, name_col) = if now_playing {
                        match app.player.state().status {
                            PlayStatus::Playing => ("▶ ", t.light_green),
                            PlayStatus::Paused  => ("⏸ ", t.light_yellow),
                            PlayStatus::Stopped => ("♪ ", t.white),
                        }
                    } else if in_queue {
                        ("+ ", t.green)
                    } else {
                        ("  ", t.white)
                    };

                    let ext_col = match ext.as_str() {
                        "MP3"  => t.accent, "FLAC" => t.magenta,
                        "WAV"  => t.blue,  "OGG"  => t.green,
                        "M4A"  => t.yellow, _      => t.dark_gray,
                    };

                    ListItem::new(Line::from(vec![
                        Span::styled(indent.clone(), style_bg(t.white, bg_col)),
                        Span::styled(icon, bold(name_col)),
                        Span::styled(format!("{:4} ", ext), style_bg(ext_col, bg_col)),
                        Span::styled(strip_ext(&f.name), Style::default().fg(name_col).bg(bg_col)
                            .add_modifier(if now_playing { Modifier::BOLD } else { Modifier::empty() })),
                    ]))
                    .style(style_bg(t.white, bg_col))
                }
            }
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.browser.selected));

    frame.render_stateful_widget(
        List::new(items)
            .block(block)
            .highlight_style(bold_bg(t.white, t.hl_bg))
            .highlight_symbol(""),
        area,
        &mut state,
    );
}
