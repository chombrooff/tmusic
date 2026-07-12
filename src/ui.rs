use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::app::{App, Page, YouTubeMode, truncate_str};
use crate::browser::BrowserItem;
use crate::player::PlayStatus;
use crate::queue::RepeatMode;
use crate::visualizer::{VisualizerMode, visualizer_color_themed};

fn style(fg: Color) -> Style { Style::default().fg(fg) }
fn style_bg(fg: Color, bg: Color) -> Style { Style::default().fg(fg).bg(bg) }
fn bold(fg: Color) -> Style { Style::default().fg(fg).add_modifier(Modifier::BOLD) }
fn bold_bg(fg: Color, bg: Color) -> Style {
    Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD)
}
fn dim_style() -> Style { Style::default().fg(Color::DarkGray) }
fn rgb(r: u8, g: u8, b: u8) -> Color { Color::Rgb(r, g, b) }

const BLOCK_CHARS: &[char] = &[' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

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

    render_tab_bar(frame, app, chunks[0]);
    render_body(frame, app, chunks[1]);
    render_player_bar(frame, app, chunks[2]);
    render_hints(frame, app, chunks[3]);

    if app.picker_open {
        render_picker_overlay(frame, app, area);
    }

    if app.save_input_open {
        render_save_input_overlay(frame, app, area);
    }
}

// ── Tab bar ───────────────────────────────────────────────────────────────────
fn render_tab_bar(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let vol = (app.player.state().volume * 100.0).round() as u32;

    let (t1, t2, t3, t4) = match app.page {
        Page::Playlist => (bold_bg(t.black, t.accent), style(t.dark_gray),        style(t.dark_gray),        style(t.dark_gray)),
        Page::Browser  => (style(t.dark_gray),          bold_bg(t.black, t.accent), style(t.dark_gray),        style(t.dark_gray)),
        Page::YouTube  => (style(t.dark_gray),          style(t.dark_gray),        bold_bg(t.black, t.accent), style(t.dark_gray)),
        Page::Help     => (style(t.dark_gray),          style(t.dark_gray),        style(t.dark_gray),        bold_bg(t.black, t.accent)),
    };

    let shuf_icon = if app.queue.shuffle { "🔀" } else { "  " };
    let rep_icon  = app.queue.repeat.label();

    let (vis_label, vis_col) = match &app.visualizer.mode {
        VisualizerMode::Off              => ("", t.dark_gray),
        VisualizerMode::Bars             => (" 📊 Bars ", t.light_green),
        VisualizerMode::Radial           => (" ◎ Radial ", t.magenta),
        VisualizerMode::Wave             => (" 〰 Wave ", t.blue),
        VisualizerMode::MirrorBars       => (" 🪞 Mirror ", t.light_green),
        VisualizerMode::Pulse            => (" ◉ Pulse ", t.magenta),
        VisualizerMode::DynamicFrequency => (" 📈 Dynamic ", t.blue),
    };
    let vis_sep = match app.visualizer.mode {
        VisualizerMode::Off => Span::styled("", dim_style()),
        _                   => Span::styled("│", dim_style()),
    };

    let line = Line::from(vec![
        Span::styled("  ♪ TMusic10  ", bold(t.accent)),
        Span::styled("│", dim_style()),
        Span::styled(" 1 Playlist ", t1),
        Span::styled("│", dim_style()),
        Span::styled(" 2 Browser  ", t2),
        Span::styled("│", dim_style()),
        Span::styled(" 3 YouTube  ", t3),
        Span::styled("│", dim_style()),
        Span::styled(" 4 Help     ", t4),
        Span::styled("│", dim_style()),
        Span::styled(format!("  {} {} ", shuf_icon, rep_icon), style(t.magenta)),
        Span::styled("│", dim_style()),
        Span::styled(format!(" Vol: {:3}%  ", vol), style(t.gray)),
        Span::styled("│", dim_style()),
        Span::styled(format!(" Queue: {} ", app.queue.len()), style(t.gray)),
        vis_sep,
        Span::styled(vis_label, bold(vis_col)),
        Span::styled(" V:cycle-vis ", style(t.dark_gray)),
    ]);

    frame.render_widget(
        Paragraph::new(line).style(style_bg(t.white, t.black)),
        area,
    );
}

// ── Body ──────────────────────────────────────────────────────────────────────
fn render_body(frame: &mut Frame, app: &App, area: Rect) {
    match app.page {
        Page::Playlist => render_playlist_page(frame, app, area),
        Page::Browser  => render_browser_page(frame, app, area),
        Page::YouTube  => render_youtube_page(frame, app, area),
        Page::Help     => render_help_page(frame, app, area),
    }
}

// ══════════════════════════════════════════════════════════════════════════════
// PAGE 3: HELP
// ══════════════════════════════════════════════════════════════════════════════
fn render_help_page(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;

    let left_block = Block::default()
        .title(Span::styled(" ⌨ Navigation ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let left_items: Vec<ListItem> = vec![
        help_item("↑ / k", "Move up", false, t),
        help_item("↓ / j", "Move down", false, t),
        help_item("Enter", "Open folder / Play / Confirm", false, t),
        help_item("Backspace / Esc", "Go back / Collapse / Cancel", false, t),
        help_item("Tab", "Cycle pages", false, t),
        help_item("1 / 2 / 3 / 4", "Go to Playlist / Browser / Help / YouTube", false, t),
        help_item("", "", false, t),
        help_item("Q", "Quit TMusic10", true, t),
    ];

    let list1 = List::new(left_items).block(left_block).highlight_style(Style::default());

    let right_block = Block::default()
        .title(Span::styled(" 🎵 Playback ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let right_items: Vec<ListItem> = vec![
        help_item("Space", "Play / Pause", false, t),
        help_item("S", "Stop", false, t),
        help_item("← / →", "Seek backward / forward 5s", false, t),
        help_item("N / >", "Next track", false, t),
        help_item("P / <", "Previous track", false, t),
        help_item("+ / =", "Volume up (+5%)", false, t),
        help_item("-", "Volume down (-5%)", false, t),
        help_item("Scroll up/down", "Volume up / down (mouse)", false, t),
        help_item("Click progress bar", "Seek to position (mouse)", false, t),
        help_item("", "", false, t),
        help_item("V", "Cycle visualizer mode", true, t),
        help_item("Z", "Toggle shuffle", true, t),
        help_item("R", "Cycle repeat (Off→All→One)", true, t),
        help_item("T", "Cycle color theme", true, t),
    ];

    let list2 = List::new(right_items).block(right_block).highlight_style(Style::default());

    let bottom_block = Block::default()
        .title(Span::styled(" 📋 Queue & Playlist ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let bottom_items: Vec<ListItem> = vec![
        help_item("A (Browser)", "Add file/folder to queue", false, t),
        help_item("D / Del", "Remove from queue / YouTube download", false, t),
        help_item("C", "Clear entire queue", false, t),
        help_item("Y", "Save queue as playlist", false, t),
        help_item("L", "Open playlist loader", false, t),
        help_item("D (picker)", "Delete selected playlist", false, t),
        help_item("Enter (Playlist)", "Jump to selected track", false, t),
    ];

    let list3 = List::new(bottom_items).block(bottom_block).highlight_style(Style::default());

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(area);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    frame.render_widget(list1, top[0]);
    frame.render_widget(list2, top[1]);
    frame.render_widget(list3, chunks[1]);
}

fn help_item<'a>(key: &'a str, desc: &'a str, sep: bool, t: &crate::theme::Theme) -> ListItem<'a> {
    let content = if sep {
        vec![Line::from(Span::styled("", Style::default()))]
    } else if key.is_empty() && desc.is_empty() {
        vec![Line::from(Span::raw(""))]
    } else {
        vec![Line::from(vec![
            Span::styled(format!("  {:20}", key), bold(t.accent)),
            Span::styled(desc, style(t.white)),
        ])]
    };
    ListItem::new(content).style(style_bg(t.white, t.black))
}

// ══════════════════════════════════════════════════════════════════════════════
// PAGE 1: PLAYLIST
// ══════════════════════════════════════════════════════════════════════════════
fn render_playlist_page(frame: &mut Frame, app: &App, area: Rect) {
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    render_now_playing_panel(frame, app, panes[0]);
    render_queue_list(frame, app, panes[1]);
}

fn render_now_playing_panel(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let ps = app.player.state();

    let split = [Constraint::Ratio(5, 10), Constraint::Ratio(5, 10)];

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(split)
        .split(area);

    render_visualizer_panel(frame, app, inner_chunks[0]);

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

    let info_lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled("  ", style(t.white)),
            Span::styled(status_str, bold(status_col)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Track  ", bold(t.accent)),
            Span::styled(truncate_str(&display_name, 28), bold(t.white)),
        ]),
        Line::from(vec![
            Span::styled("  Artist ", bold(t.accent)),
            Span::styled(truncate_str(&artist, 28), style(t.white)),
        ]),
        Line::from(vec![
            Span::styled("  Album  ", bold(t.accent)),
            Span::styled(truncate_str(&album, 28), style(t.white)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Time   ", bold(t.accent)),
            Span::styled(&elapsed_str, style(t.white)),
            Span::styled(" / ", style(t.dark_gray)),
            Span::styled(&total_str, style(t.dark_gray)),
        ]),
        Line::from(vec![
            Span::styled("  Track  ", bold(t.accent)),
            Span::styled(&queue_pos, style(t.white)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Shuffle", bold(t.magenta)),
            Span::styled(format!("  {}", shuffle_str), style(t.white)),
        ]),
        Line::from(vec![
            Span::styled("  Repeat ", bold(t.magenta)),
            Span::styled(format!("  {}", repeat_str), style(t.white)),
        ]),
        Line::from(vec![
            Span::styled("  Visual ", bold(t.accent)),
            Span::styled(format!("  {}", vis_mode_str), style(t.gray)),
        ]),
    ];

    frame.render_widget(
        Paragraph::new(info_lines).wrap(Wrap { trim: true }),
        inner,
    );
}

fn render_visualizer_panel(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let block = Block::default()
        .title(Span::styled(
            match app.visualizer.mode {
                VisualizerMode::Off              => " ◼ Visualizer ",
                VisualizerMode::Bars             => " ▇ Bars ",
                VisualizerMode::Radial           => " ◎ Radial ",
                VisualizerMode::Wave             => " 〰 Wave ",
                VisualizerMode::MirrorBars       => " 🪞 Mirror Bars ",
                VisualizerMode::Pulse            => " ◉ Pulse ",
                VisualizerMode::DynamicFrequency => " 📈 Dynamic Frequency ",
            },
            bold(t.accent),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 2 || inner.width < 4 { return; }

    match app.visualizer.mode {
        VisualizerMode::Off => {
            frame.render_widget(
                Paragraph::new(vec![
                    Line::from(""),
                    Line::from(Span::styled("  Press V to enable visualizer", style(t.dark_gray))),
                ])
                .alignment(Alignment::Center),
                inner,
            );
        }
        VisualizerMode::Wave => {
            render_wave_visualizer(frame, app, inner);
        }
        VisualizerMode::Radial => {
            render_radial_visualizer(frame, app, inner);
        }
        VisualizerMode::Pulse => {
            render_pulse_visualizer(frame, app, inner);
        }
        _ => {
            render_bars_visualizer(frame, app, inner);
        }
    }
}

// ── Bars (glava-style) ─────────────────────────────────────────────────────
fn render_bars_visualizer(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let heights   = app.visualizer.bar_heights();
    let peaks     = app.visualizer.peak_heights();
    let num_bars  = heights.len();
    let h         = area.height as usize;
    let w         = area.width as usize;

    if num_bars == 0 || h == 0 || w == 0 { return; }

    let is_mirror  = app.visualizer.mode == VisualizerMode::MirrorBars;
    let disp_bars  = num_bars;
    let bar_w      = (w / disp_bars).max(1);
    let total_w    = bar_w * disp_bars;
    let left_pad   = w.saturating_sub(total_w) / 2;

    // Pre-compute which bar index each display column maps to
    let display_map: Vec<usize> = if is_mirror {
        (0..num_bars).map(|i| {
            if i < num_bars / 2 { num_bars / 2 - 1 - i } else { i - num_bars / 2 }
        }).collect()
    } else {
        (0..num_bars).collect()
    };

    for row in 0..h {
        let mut line_spans: Vec<Span> = Vec::new();
        let row_frac = row as f64 / (h - 1).max(1) as f64;

        if left_pad > 0 {
            line_spans.push(Span::raw(" ".repeat(left_pad)));
        }

        for &bar_i in &display_map {
            let height   = heights[bar_i];
            let peak     = peaks[bar_i];
            let height_cells = height * h as f64;
            let peak_cells   = peak   * h as f64;
            let full_rows    = height_cells.floor() as usize;
            let frac_top     = height_cells.fract();
            let row_from_bottom = (h - 1) - row;

            let (ch, color) = if row_from_bottom < full_rows {
                let cell_frac = (row_from_bottom as f64 + 0.5) / h as f64;
                let (r, g, b) = visualizer_color_themed(cell_frac, t.vis_low, t.vis_mid, t.vis_high);
                ('█', rgb(r, g, b))
            } else if row_from_bottom == full_rows && frac_top > 0.05 {
                let block_idx = (frac_top * 8.0) as usize;
                let block_idx = block_idx.clamp(1, BLOCK_CHARS.len() - 1);
                let cell_frac = (row_from_bottom as f64 + 0.5) / h as f64;
                let (r, g, b) = visualizer_color_themed(cell_frac.min(height), t.vis_low, t.vis_mid, t.vis_high);
                (BLOCK_CHARS[block_idx], rgb(r, g, b))
            } else {
                let peak_row = (peak_cells - 0.5).floor() as usize;
                if row_from_bottom == peak_row && peak > 0.05 {
                    let (r, g, b) = visualizer_color_themed(peak, t.vis_low, t.vis_mid, t.vis_high);
                    ('─', rgb(r.saturating_add(40), g.saturating_add(20), b))
                } else if is_mirror && row_frac < 0.15 && height > 0.02 {
                    let glow = (0.15 - row_frac) / 0.15;
                    let (r, g, b) = visualizer_color_themed(height, t.vis_low, t.vis_mid, t.vis_high);
                    let dim = |c: u8| ((c as f64 * 0.15 + 255.0 * 0.85 * glow).min(255.0)) as u8;
                    ('░', rgb(dim(r), dim(g), dim(b)))
                } else {
                    (' ', t.black)
                }
            };

            let bar_content = if bar_w > 1 {
                format!("{}{}", ch, " ".repeat(bar_w - 1))
            } else {
                ch.to_string()
            };

            line_spans.push(Span::styled(
                bar_content,
                Style::default().fg(color).bg(t.black),
            ));
        }

        let y = area.y + row as u16;
        if y < area.y + area.height {
            frame.render_widget(
                Paragraph::new(Line::from(line_spans)).style(style_bg(t.white, t.black)),
                Rect { x: area.x, y, width: area.width, height: 1 },
            );
        }
    }
}

// ── Wave ──────────────────────────────────────────────────────────────────────
fn render_wave_visualizer(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let w = area.width as usize;
    let h = area.height as usize;
    if w == 0 || h == 0 { return; }

    let secs  = app.player.state().elapsed.as_secs_f64();
    let waves = app.visualizer.wave_points(secs, w);

    for row in 0..h {
        let row_frac = row as f64 / (h as f64 - 1.0).max(1.0);
        let mut line_spans: Vec<Span> = Vec::new();

        for col in 0..w {
            let wave_height = waves.get(col).copied().unwrap_or(0.5);
            let band = 0.12;
            let dist = (wave_height - (1.0 - row_frac)).abs();

            let (ch, color) = if dist < band * 0.3 {
                let (r, g, b) = visualizer_color_themed(wave_height, t.vis_low, t.vis_mid, t.vis_high);
                ('█', rgb(r, g, b))
            } else if dist < band * 0.6 {
                let (r, g, b) = visualizer_color_themed(wave_height, t.vis_low, t.vis_mid, t.vis_high);
                ('▓', rgb(r.saturating_sub(30), g.saturating_sub(20), b))
            } else if dist < band {
                let (r, g, b) = visualizer_color_themed(wave_height, t.vis_low, t.vis_mid, t.vis_high);
                ('░', rgb(r.saturating_sub(60), g.saturating_sub(40), b))
            } else {
                (' ', t.black)
            };

            line_spans.push(Span::styled(ch.to_string(), Style::default().fg(color).bg(t.black)));
        }

        let y = area.y + row as u16;
        if y < area.y + area.height {
            frame.render_widget(
                Paragraph::new(Line::from(line_spans)).style(style_bg(t.white, t.black)),
                Rect { x: area.x, y, width: area.width, height: 1 },
            );
        }
    }
}

// ── Radial (Circle) ───────────────────────────────────────────────────────────
fn render_radial_visualizer(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let w = area.width as usize;
    let h = area.height as usize;
    if w < 6 || h < 4 { return; }

    let heights = app.visualizer.bar_heights();
    let num_bars = heights.len();
    let cx = (w as f64 - 1.0) / 2.0;
    let cy = (h as f64 - 1.0) / 2.0;
    let max_r = cx.min(cy) * 0.9;

    let bar_angles: Vec<f64> = (0..num_bars)
        .map(|i| i as f64 / num_bars as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2)
        .collect();

    for row in 0..h {
        let mut line_spans: Vec<Span> = Vec::new();
        let dy = row as f64 - cy;

        for col in 0..w {
            let dx = col as f64 - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx);

            let mut bar_idx = 0;
            let mut min_angle_diff = std::f64::consts::TAU;
            for (i, &ba) in bar_angles.iter().enumerate() {
                let mut diff = (angle - ba).abs();
                if diff > std::f64::consts::PI {
                    diff = std::f64::consts::TAU - diff;
                }
                if diff < min_angle_diff {
                    min_angle_diff = diff;
                    bar_idx = i;
                }
            }

            let bar_height = heights[bar_idx];
            let bar_len = bar_height * max_r;
            let inner_radius = max_r * 0.20;

            let (ch, color) = if dist >= inner_radius && dist <= bar_len + inner_radius {
                let frac = (dist - inner_radius) / (max_r - inner_radius).max(0.01);
                let (r, g, b) = visualizer_color_themed(frac.min(bar_height), t.vis_low, t.vis_mid, t.vis_high);
                ('●', rgb(r, g, b))
            } else if (dist < max_r + 1.0 && dist > max_r * 0.85) || (dist > inner_radius - 1.0 && dist < inner_radius + 1.0) {
                ('·', Color::Rgb(30, 30, 40))
            } else {
                (' ', t.black)
            };

            line_spans.push(Span::styled(ch.to_string(), Style::default().fg(color).bg(t.black)));
        }

        let y = area.y + row as u16;
        if y < area.y + area.height {
            frame.render_widget(
                Paragraph::new(Line::from(line_spans)).style(style_bg(t.white, t.black)),
                Rect { x: area.x, y, width: area.width, height: 1 },
            );
        }
    }
}

// ── Pulse ──────────────────────────────────────────────────────────────────────
fn render_pulse_visualizer(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let w = area.width as usize;
    let h = area.height as usize;
    if w < 6 || h < 4 { return; }

    let pulse = app.visualizer.pulse_value;
    let cx = (w as f64 - 1.0) / 2.0;
    let cy = (h as f64 - 1.0) / 2.0;
    let max_r = cx.min(cy) * 0.8;
    let pulse_r = max_r * (0.3 + pulse * 0.7);

    for row in 0..h {
        let mut line_spans: Vec<Span> = Vec::new();
        let dy = row as f64 - cy;

        for col in 0..w {
            let dx = col as f64 - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            let diff = (dist - pulse_r).abs();

            let (ch, color) = if diff < 0.8 {
                let (r, g, b) = visualizer_color_themed(pulse, t.vis_low, t.vis_mid, t.vis_high);
                ('●', rgb(r, g, b))
            } else if diff < 1.8 && pulse > 0.3 {
                let (r, g, b) = visualizer_color_themed(pulse * 0.6, t.vis_low, t.vis_mid, t.vis_high);
                ('·', rgb(r, g, b))
            } else if dist < max_r * 0.15 {
                ('·', Color::Rgb(60, 60, 80))
            } else {
                (' ', t.black)
            };

            line_spans.push(Span::styled(ch.to_string(), Style::default().fg(color).bg(t.black)));
        }

        let y = area.y + row as u16;
        if y < area.y + area.height {
            frame.render_widget(
                Paragraph::new(Line::from(line_spans)).style(style_bg(t.white, t.black)),
                Rect { x: area.x, y, width: area.width, height: 1 },
            );
        }
    }
}

// ── Queue list ────────────────────────────────────────────────────────────────
fn render_queue_list(frame: &mut Frame, app: &App, area: Rect) {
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
                Span::styled(
                    format!("{:3}.  ", order_pos),
                    Style::default().fg(num_col).bg(bg_col),
                ),
                Span::styled(
                    truncate_str(&strip_ext(&entry.name), 40),
                    Style::default().fg(name_col).bg(bg_col)
                        .add_modifier(if is_playing { Modifier::BOLD } else { Modifier::empty() }),
                ),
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

// ══════════════════════════════════════════════════════════════════════════════
// PAGE 2: BROWSER
// ══════════════════════════════════════════════════════════════════════════════
fn render_browser_page(frame: &mut Frame, app: &App, area: Rect) {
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

// ══════════════════════════════════════════════════════════════════════════════
// PLAYLIST PICKER OVERLAY
// ══════════════════════════════════════════════════════════════════════════════
fn render_picker_overlay(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let overlay_w = 48.min(area.width.saturating_sub(4));
    let overlay_h = (app.picker_playlists.len() as u16 + 4).min(area.height.saturating_sub(4));
    if overlay_w < 20 || overlay_h < 4 { return; }

    let x = area.x + (area.width.saturating_sub(overlay_w)) / 2;
    let y = area.y + (area.height.saturating_sub(overlay_h)) / 2;
    let overlay_area = Rect { x, y, width: overlay_w, height: overlay_h };

    frame.render_widget(Clear, overlay_area);

    let block = Block::default()
        .title(Span::styled(" 📂 Load Playlist ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let items: Vec<ListItem> = app.picker_playlists.iter().enumerate()
        .map(|(i, name)| {
            let bg = if i == app.picker_selected { t.hl_bg } else { t.black };
            ListItem::new(Line::from(vec![
                Span::styled("  ", style_bg(t.white, bg)),
                Span::styled(if i == app.picker_selected { "▸ " } else { "  " }, Style::default().fg(t.accent).bg(bg)),
                Span::styled(name, Style::default().fg(t.white).bg(bg)
                    .add_modifier(if i == app.picker_selected { Modifier::BOLD } else { Modifier::empty() })),
            ]))
            .style(style_bg(t.white, bg))
        })
        .collect();

    frame.render_widget(List::new(items).block(block), overlay_area);
}

// ══════════════════════════════════════════════════════════════════════════════
// SAVE PLAYLIST INPUT OVERLAY
// ══════════════════════════════════════════════════════════════════════════════
fn render_save_input_overlay(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let overlay_w = 52.min(area.width.saturating_sub(4));
    let overlay_h = 7;
    if overlay_w < 20 { return; }

    let x = area.x + (area.width.saturating_sub(overlay_w)) / 2;
    let y = area.y + (area.height.saturating_sub(overlay_h)) / 2;
    let overlay_area = Rect { x, y, width: overlay_w, height: overlay_h };

    frame.render_widget(Clear, overlay_area);

    let block = Block::default()
        .title(Span::styled(" 💾 Save Playlist ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));

    let inner = block.inner(overlay_area);
    frame.render_widget(block, overlay_area);

    let input_display = if app.save_input.is_empty() {
        String::from("(type playlist name...)")
    } else {
        app.save_input.clone()
    };

    let lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Name: ", bold(t.accent)),
            Span::styled(input_display, bold(t.white)),
            Span::styled(" ▏", style(t.accent)),
        ]),
        Line::from(""),
        Line::from(Span::styled("  Enter to save  •  Esc to cancel", style(t.dark_gray))),
    ];

    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Left),
        inner,
    );
}

// ══════════════════════════════════════════════════════════════════════════════
// PLAYER BAR (bottom)
// ══════════════════════════════════════════════════════════════════════════════
fn render_player_bar(frame: &mut Frame, app: &App, area: Rect) {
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

// ── Hints bar ────────────────────────────────────────────────────────────────
fn render_hints(frame: &mut Frame, app: &App, area: Rect) {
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

// ══════════════════════════════════════════════════════════════════════════════
// PAGE 4: YOUTUBE
// ══════════════════════════════════════════════════════════════════════════════
fn render_youtube_page(frame: &mut Frame, app: &App, area: Rect) {
    match app.yt_state.mode {
        YouTubeMode::Menu => render_yt_menu(frame, app, area),
        YouTubeMode::SearchInput | YouTubeMode::UrlInput => render_yt_input(frame, app, area),
        YouTubeMode::SearchResults => render_yt_results(frame, app, area),
        YouTubeMode::Downloading => render_yt_downloading(frame, app, area),
    }
}

fn render_yt_menu(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let available = app.yt_state.availability.is_available();

    let title = if available {
        " YouTube "
    } else {
        " YouTube ⚠ Tidak Tersedia "
    };

    let block = Block::default()
        .title(Span::styled(title, bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let items: Vec<ListItem> = [
        ("🔍", "Search YouTube",       "Search and play YouTube videos"),
        ("🔗", "Enter URL",             "Paste a YouTube URL to play"),
        ("📂", "Downloads folder",      "View saved YouTube downloads"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (icon, title, desc))| {
        let is_sel = i == app.yt_state.selected;
        let bg = if is_sel { t.sel_bg } else { t.black };
        let (icon_col, title_col, desc_col) = if available {
            (t.yellow, if is_sel { t.white } else { t.accent }, t.dark_gray)
        } else {
            (t.dark_gray, t.dark_gray, t.dark_gray)
        };
        ListItem::new(vec![
            Line::from(vec![
                Span::styled("  ", style_bg(t.white, bg)),
                Span::styled(format!("{}  ", icon), Style::default().fg(icon_col).bg(bg)),
                Span::styled(
                    *title,
                    Style::default()
                        .fg(title_col)
                        .bg(bg)
                        .add_modifier(if is_sel { Modifier::BOLD } else { Modifier::empty() }),
                ),
            ]),
            Line::from(vec![
                Span::styled("      ", style_bg(t.white, bg)),
                Span::styled(*desc, style_bg(desc_col, bg)),
            ]),
        ])
        .style(style_bg(t.white, bg))
    })
    .collect();

    let mut state = ListState::default();
    state.select(Some(app.yt_state.selected));
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::default())
            .highlight_style(bold_bg(t.white, t.hl_bg)),
        inner,
        &mut state,
    );

    if !app.yt_state.status.is_empty() {
        let status_area = Rect {
            x: inner.x,
            y: inner.y + inner.height.saturating_sub(3),
            width: inner.width,
            height: 1,
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![Span::styled(
                &app.yt_state.status,
                style(t.yellow),
            )]))
            .alignment(Alignment::Center),
            status_area,
        );
    }
}

fn render_yt_input(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let label = match app.yt_state.mode {
        YouTubeMode::SearchInput => "🔍 YouTube Search",
        YouTubeMode::UrlInput => "🔗 YouTube URL",
        _ => "YouTube",
    };
    let block = Block::default()
        .title(Span::styled(label, bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let (label_text, placeholder) = match app.yt_state.mode {
        YouTubeMode::SearchInput => ("  Search: ", "(song/artist name...)"),
        YouTubeMode::UrlInput => ("  URL: ", "(paste YouTube URL...)"),
        _ => ("  Input: ", "(type here...)"),
    };

    let input_display = if app.yt_state.input.is_empty() {
        String::from(placeholder)
    } else {
        app.yt_state.input.clone()
    };

    let lines = vec![
        Line::from(vec![
            Span::styled(label_text, bold(t.accent)),
            Span::styled(input_display, bold(t.white)),
            Span::styled(" ▏", style(t.accent)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            match app.yt_state.mode {
                YouTubeMode::SearchInput => "  Press Enter to search  •  Esc to cancel",
                YouTubeMode::UrlInput => "  Press Enter to play  •  Esc to cancel",
                _ => "",
            },
            style(t.dark_gray),
        )),
    ];

    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Left),
        inner,
    );
}

fn render_yt_results(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let block = Block::default()
        .title(Span::styled(" Search Results ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.yt_state.results.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled("  No results found.", style(t.dark_gray))),
            ])
            .block(Block::default()),
            inner,
        );
        return;
    }

    let items: Vec<ListItem> = app
        .yt_state
        .results
        .iter()
        .enumerate()
        .map(|(i, video)| {
            let is_sel = i == app.yt_state.selected;
            let bg = if is_sel { t.sel_bg } else { t.black };
            let num = format!("{:2}.", i + 1);

            ListItem::new(vec![
                Line::from(vec![
                    Span::styled("  ", style_bg(t.white, bg)),
                    Span::styled(
                        if is_sel { "▶ " } else { "  " },
                        Style::default().fg(t.accent).bg(bg),
                    ),
                    Span::styled(
                        num,
                        Style::default().fg(if is_sel { t.accent } else { t.dark_gray }).bg(bg),
                    ),
                    Span::styled(
                        truncate_str(&video.title, 50),
                        Style::default()
                            .fg(if is_sel { t.white } else { t.accent })
                            .bg(bg)
                            .add_modifier(if is_sel { Modifier::BOLD } else { Modifier::empty() }),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("       ", style_bg(t.white, bg)),
                    Span::styled(video.duration_str(), style_bg(t.dark_gray, bg)),
                    Span::styled(
                        format!("  {}", shorten_id(&video.id)),
                        style_bg(t.dark_gray, bg),
                    ),
                ]),
            ])
            .style(style_bg(t.white, bg))
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.yt_state.selected));
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::default())
            .highlight_style(bold_bg(t.white, t.hl_bg)),
        inner,
        &mut state,
    );
}

fn render_yt_downloading(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let block = Block::default()
        .title(Span::styled(" ⬇ Downloading ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let msg = if app.yt_state.dl_title.len() > 50 {
        format!("{}...", &app.yt_state.dl_title[..47])
    } else {
        app.yt_state.dl_title.clone()
    };

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled("  ⬇ Downloading audio...", bold(t.yellow))),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", msg),
            Style::default().fg(t.accent).bg(t.black),
        )),
        Line::from(""),
        Line::from(Span::styled("  This may take a moment", style(t.dark_gray))),
    ];

    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Left),
        inner,
    );
}

fn shorten_id(id: &str) -> String {
    if id.len() > 11 {
        format!("{}..", &id[..11])
    } else {
        id.to_string()
    }
}

fn strip_ext(name: &str) -> String {
    for ext in &[".mp3", ".flac", ".wav", ".ogg", ".m4a", ".MP3", ".FLAC", ".WAV", ".OGG", ".M4A"] {
        if let Some(stripped) = name.strip_suffix(ext) {
            return stripped.to_string();
        }
    }
    name.to_string()
}
