use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Clear, List, ListItem, Paragraph},
};

use crate::app::App;
use crate::ui::components::{bold, style, style_bg};

pub fn render_picker(frame: &mut Frame, app: &App, area: Rect) {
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

pub fn render_save_input(frame: &mut Frame, app: &App, area: Rect) {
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
