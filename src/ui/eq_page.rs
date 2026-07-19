use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Paragraph},
};

use crate::app::App;
use crate::equalizer::{EQ_BANDS, BAND_COUNT};
use crate::ui::components::{bold, style, style_bg};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let eq = app.player.eq();

    let block = Block::default()
        .title(Span::styled(" Equalizer ", bold(t.yellow)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(t.accent))
        .style(style_bg(t.white, t.black));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled("  Status: ", bold(t.accent)),
        Span::styled(if eq.is_enabled() { "ON" } else { "OFF" }, bold(if eq.is_enabled() { t.light_green } else { t.dark_gray })),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("  Band      Freq    Gain      Bar", bold(t.accent)),
    ]));
    lines.push(Line::from(Span::styled(
        "  ──────────────────────────────────────────────", style(t.dark_gray)),
    ));

    let bar_width = 30u16;
    for i in 0..BAND_COUNT {
        let (_freq, label) = EQ_BANDS[i];
        let gain = eq.get_gain(i);
        let is_sel = i == app.eq_state.selected_band;

        let sel_mark = if is_sel { "▸ " } else { "  " };
        let num = format!("{:2}", i + 1);
        let freq_str = format!("{:>4} Hz", EQ_BANDS[i].0 as u32);
        let gain_str = if gain >= 0.0 { format!("+{:4.1}", gain) } else { format!("{:5.1}", gain) };

        let filled = ((gain + 12.0) / 24.0 * bar_width as f64) as usize;
        let filled = filled.clamp(0, bar_width as usize);
        let empty = bar_width as usize - filled;

        let bar: String = std::iter::repeat_n('█', filled)
            .chain(std::iter::repeat_n('░', empty))
            .collect();

        let bg = if is_sel { t.sel_bg } else { t.black };
        let name_col = if is_sel { t.white } else { t.accent };

        lines.push(Line::from(vec![
            Span::styled(sel_mark, style_bg(t.white, bg)),
            Span::styled(num, style_bg(if is_sel { t.accent } else { t.dark_gray }, bg)),
            Span::styled(" ", style_bg(t.white, bg)),
            Span::styled(label, Style::default().fg(name_col).bg(bg).add_modifier(
                if is_sel { Modifier::BOLD } else { Modifier::empty() }
            )),
            Span::styled(format!(" {:>4} ", freq_str), style_bg(t.dark_gray, bg)),
            Span::styled(gain_str, Style::default().fg(
                if gain > 1.0 { t.light_green } else if gain < -1.0 { t.light_yellow } else { t.gray }
            ).bg(bg)),
            Span::styled(" ", style_bg(t.white, bg)),
            Span::styled(bar, Style::default().fg(
                if gain > 0.0 { t.light_green } else if gain < 0.0 { t.light_yellow } else { t.gray }
            ).bg(bg)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("  Space: toggle  ", style(t.dark_gray)),
        Span::styled("↑↓: select  ", style(t.dark_gray)),
        Span::styled("←→: gain  ", style(t.dark_gray)),
        Span::styled("R: reset  ", style(t.dark_gray)),
        Span::styled("E/Esc: close", style(t.dark_gray)),
    ]));

    frame.render_widget(
        Paragraph::new(lines).style(style_bg(t.white, t.black)),
        inner,
    );
}
