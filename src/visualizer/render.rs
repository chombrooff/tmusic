use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Paragraph},
};

use crate::app::App;
use crate::visualizer::model::VisualizerMode;

fn style(fg: Color) -> Style { Style::default().fg(fg) }
fn style_bg(fg: Color, bg: Color) -> Style { Style::default().fg(fg).bg(bg) }
fn bold(fg: Color) -> Style { Style::default().fg(fg).add_modifier(ratatui::style::Modifier::BOLD) }
fn rgb(r: u8, g: u8, b: u8) -> Color { Color::Rgb(r, g, b) }

const BLOCK_CHARS: &[char] = &[' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub fn render_panel(frame: &mut Frame, app: &App, area: Rect) {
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
        VisualizerMode::Wave => render_wave(frame, app, inner),
        VisualizerMode::Radial => render_radial(frame, app, inner),
        VisualizerMode::Pulse => render_pulse(frame, app, inner),
        _ => render_bars(frame, app, inner),
    }
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f64) -> (u8, u8, u8) {
    (
        (a.0 as f64 + (b.0 as f64 - a.0 as f64) * t) as u8,
        (a.1 as f64 + (b.1 as f64 - a.1 as f64) * t) as u8,
        (a.2 as f64 + (b.2 as f64 - a.2 as f64) * t) as u8,
    )
}

fn color_themed(height: f64, low: (u8, u8, u8), mid: (u8, u8, u8), high: (u8, u8, u8)) -> (u8, u8, u8) {
    let height = height.clamp(0.0, 1.0);
    if height < 0.35 {
        let t = height / 0.35;
        lerp_rgb(low, mid, t)
    } else if height < 0.65 {
        let t = (height - 0.35) / 0.30;
        lerp_rgb(mid, high, t)
    } else {
        let t = (height - 0.65) / 0.35;
        lerp_rgb(high, (255, 255, 255), t)
    }
}

fn render_bars(frame: &mut Frame, app: &App, area: Rect) {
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

        if left_pad > 0 { line_spans.push(Span::raw(" ".repeat(left_pad))); }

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
                let (r, g, b) = color_themed(cell_frac, t.vis_low, t.vis_mid, t.vis_high);
                ('█', rgb(r, g, b))
            } else if row_from_bottom == full_rows && frac_top > 0.05 {
                let block_idx = (frac_top * 8.0) as usize;
                let block_idx = block_idx.clamp(1, BLOCK_CHARS.len() - 1);
                let cell_frac = (row_from_bottom as f64 + 0.5) / h as f64;
                let (r, g, b) = color_themed(cell_frac.min(height), t.vis_low, t.vis_mid, t.vis_high);
                (BLOCK_CHARS[block_idx], rgb(r, g, b))
            } else {
                let peak_row = (peak_cells - 0.5).floor() as usize;
                if row_from_bottom == peak_row && peak > 0.05 {
                    let (r, g, b) = color_themed(peak, t.vis_low, t.vis_mid, t.vis_high);
                    ('─', rgb(r.saturating_add(40), g.saturating_add(20), b))
                } else if is_mirror && row_frac < 0.15 && height > 0.02 {
                    let glow = (0.15 - row_frac) / 0.15;
                    let (r, g, b) = color_themed(height, t.vis_low, t.vis_mid, t.vis_high);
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

            line_spans.push(Span::styled(bar_content, Style::default().fg(color).bg(t.black)));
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

fn render_wave(frame: &mut Frame, app: &App, area: Rect) {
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
                let (r, g, b) = color_themed(wave_height, t.vis_low, t.vis_mid, t.vis_high);
                ('█', rgb(r, g, b))
            } else if dist < band * 0.6 {
                let (r, g, b) = color_themed(wave_height, t.vis_low, t.vis_mid, t.vis_high);
                ('▓', rgb(r.saturating_sub(30), g.saturating_sub(20), b))
            } else if dist < band {
                let (r, g, b) = color_themed(wave_height, t.vis_low, t.vis_mid, t.vis_high);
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

fn render_radial(frame: &mut Frame, app: &App, area: Rect) {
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
                if diff > std::f64::consts::PI { diff = std::f64::consts::TAU - diff; }
                if diff < min_angle_diff { min_angle_diff = diff; bar_idx = i; }
            }

            let bar_height = heights[bar_idx];
            let bar_len = bar_height * max_r;
            let inner_radius = max_r * 0.20;

            let (ch, color) = if dist >= inner_radius && dist <= bar_len + inner_radius {
                let frac = (dist - inner_radius) / (max_r - inner_radius).max(0.01);
                let (r, g, b) = color_themed(frac.min(bar_height), t.vis_low, t.vis_mid, t.vis_high);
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

fn render_pulse(frame: &mut Frame, app: &App, area: Rect) {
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
                let (r, g, b) = color_themed(pulse, t.vis_low, t.vis_mid, t.vis_high);
                ('●', rgb(r, g, b))
            } else if diff < 1.8 && pulse > 0.3 {
                let (r, g, b) = color_themed(pulse * 0.6, t.vis_low, t.vis_mid, t.vis_high);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lerp_rgb() {
        assert_eq!(lerp_rgb((0, 0, 0), (255, 255, 255), 0.0), (0, 0, 0));
        assert_eq!(lerp_rgb((0, 0, 0), (255, 255, 255), 1.0), (255, 255, 255));
        assert_eq!(lerp_rgb((0, 0, 0), (100, 200, 50), 0.5), (50, 100, 25));
    }

    #[test]
    fn test_color_themed() {
        let (r, g, b) = color_themed(0.0, (0, 255, 0), (255, 255, 0), (255, 0, 0));
        assert_eq!((r, g, b), (0, 255, 0));
        let (r, g, b) = color_themed(1.0, (0, 255, 0), (255, 255, 0), (255, 0, 0));
        assert_eq!((r, g, b), (255, 255, 255));
    }
}
