use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::app::{App, truncate_str};
use crate::player::PlayStatus;
use crate::queue::RepeatMode;
use crate::ui::components::{bold, bold_bg, style, style_bg, strip_ext};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    render_now_playing(frame, app, panes[0]);
    render_queue(frame, app, panes[1]);
}

fn render_now_playing(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let ps = app.player.state();

    let split = [Constraint::Ratio(5, 10), Constraint::Ratio(5, 10)];

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(split)
        .split(area);

    crate::visualizer::render_visualizer_panel(frame, app, inner_chunks[0]);

    let info_block = Block::default()
        .title(Span::styled(" ♪ Now Playing ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let inner = info_block.inner(inner_chunks[1]);
    frame.render_widget(info_block, inner_chunks[1]);

    let track_name = if ps.current_name.is_empty() {
        "— No track loaded —".to_string()
    } else {
        ps.current_name.clone()
    };

    let display_name = strip_ext(&track_name);

    let artist = if ps.artist.is_empty() {
        "Unknown Artist".to_string()
    } else {
        ps.artist.clone()
    };

    let album = if ps.album.is_empty() {
        "Unknown Album".to_string()
    } else {
        ps.album.clone()
    };

    let (status_str, status_col) = match ps.status {
        PlayStatus::Playing => ("▶  Playing", t.light_green),
        PlayStatus::Paused  => ("⏸  Paused",  t.light_yellow),
        PlayStatus::Stopped => ("■  Stopped", t.dark_gray),
    };

    let elapsed = ps.elapsed;
    let elapsed_str = format!("{:02}:{:02}", elapsed.as_secs() / 60, elapsed.as_secs() % 60);

    let total_str = match ps.total_duration {
        Some(d) => format!("{:02}:{:02}", d.as_secs() / 60, d.as_secs() % 60),
        None => "??:??".to_string(),
    };

    let queue_pos = if !app.queue.is_empty() {
        format!("{} / {}", app.queue.play_pos + 1, app.queue.len())
    } else {
        "—".to_string()
    };

    let shuffle_str = if app.queue.shuffle { "🔀 On" } else { "Off" };
    let repeat_str  = match app.queue.repeat {
        RepeatMode::Off => "Off",
        RepeatMode::All => "🔁 All",
        RepeatMode::One => "🔂 One",
    };

    let vis_mode_str = app.visualizer.mode.label();

    let mut info_lines: Vec<Line> = vec![
        Line::from(vec![Span::styled("  ", style(t.white)), Span::styled(status_str, bold(status_col))]),
        Line::from(""),
        Line::from(vec![Span::styled("  Track  ", bold(t.accent)), Span::styled(truncate_str(&display_name, 28), bold(t.white))]),
        Line::from(vec![Span::styled("  Artist ", bold(t.accent)), Span::styled(truncate_str(&artist, 28), style(t.white))]),
        Line::from(vec![Span::styled("  Album  ", bold(t.accent)), Span::styled(truncate_str(&album, 28), style(t.white))]),
        Line::from(""),
        Line::from(vec![Span::styled("  Time   ", bold(t.accent)), Span::styled(&elapsed_str, style(t.white)), Span::styled(" / ", style(t.dark_gray)), Span::styled(&total_str, style(t.dark_gray))]),
        Line::from(vec![Span::styled("  Track  ", bold(t.accent)), Span::styled(&queue_pos, style(t.white))]),
        Line::from(""),
        Line::from(vec![Span::styled("  Shuffle", bold(t.magenta)), Span::styled(format!("  {}", shuffle_str), style(t.white))]),
        Line::from(vec![Span::styled("  Repeat ", bold(t.magenta)), Span::styled(format!("  {}", repeat_str), style(t.white))]),
        Line::from(vec![Span::styled("  Visual ", bold(t.accent)), Span::styled(format!("  {}", vis_mode_str), style(t.gray))]),
        Line::from(vec![Span::styled("  Cover  ", bold(t.accent)), Span::styled(if crate::cover_art::has_cover() { "  Available (Alt+C to open)" } else { "  —" }, style(t.gray))]),
    ];

    if !app.lyrics.is_empty() {
        let elapsed = ps.elapsed;
        if let Some(line) = app.lyrics.current_line(elapsed) {
            info_lines.push(Line::from(""));
            info_lines.push(Line::from(vec![
                Span::styled("  Lyrics ", bold(t.yellow)),
                Span::styled(truncate_str(&line.text, 28), style(t.white)),
            ]));
        }
    }

    frame.render_widget(
        Paragraph::new(info_lines).wrap(Wrap { trim: true }),
        inner,
    );
}

fn render_queue(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let now_idx = app.queue.current_entry_index();

    let track_count = app.queue.len();
    let duration_str = if track_count > 0 {
        app.queue.format_total_duration()
    } else {
        String::new()
    };

    let title = if track_count > 0 && !duration_str.is_empty() {
        format!(" ☰ Playlist ({} • {}) ", track_count, duration_str)
    } else if track_count > 0 {
        format!(" ☰ Playlist ({} tracks) ", track_count)
    } else {
        " ☰ Playlist (empty) ".to_string()
    };

    let block = Block::default()
        .title(Span::styled(title, bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    if app.queue.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled("  Playlist is empty.", style(t.dark_gray))),
                Line::from(""),
                Line::from(Span::styled("  Press Tab → go to Browser", style(t.dark_gray))),
                Line::from(Span::styled("  Navigate to a folder/file", style(t.dark_gray))),
                Line::from(Span::styled("  Press A to add, or Enter to play", style(t.dark_gray))),
            ])
            .block(block),
            area,
        );
        return;
    }

    let items: Vec<ListItem> = app.queue.entries.iter().enumerate()
        .map(|(i, entry)| {
            let is_playing = now_idx == Some(i);
            let (icon, name_col) = if is_playing {
                match app.player.state().status {
                    PlayStatus::Playing => ("▶ ", t.light_green),
                    PlayStatus::Paused  => ("⏸ ", t.light_yellow),
                    PlayStatus::Stopped => ("  ", t.white),
                }
            } else {
                ("  ", t.white)
            };

            let order_pos = app.queue.play_order.iter().position(|&x| x == i)
                .map(|p| p + 1).unwrap_or(i + 1);
            let num_col = if is_playing { t.accent } else { t.dark_gray };
            let bg_col  = if i == app.queue.selected_index { t.sel_bg } else { t.black };

            ListItem::new(Line::from(vec![
                Span::styled(icon, bold(name_col)),
                Span::styled(format!("{:3}.  ", order_pos), Style::default().fg(num_col).bg(bg_col)),
                Span::styled(truncate_str(&strip_ext(&entry.name), 40), Style::default().fg(name_col).bg(bg_col)
                    .add_modifier(if is_playing { Modifier::BOLD } else { Modifier::empty() })),
            ]))
            .style(style_bg(t.white, bg_col))
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.queue.selected_index));

    frame.render_stateful_widget(
        List::new(items)
            .block(block)
            .highlight_style(bold_bg(t.white, t.hl_bg))
            .highlight_symbol(""),
        area,
        &mut state,
    );
}
