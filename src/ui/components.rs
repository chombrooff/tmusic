use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::ListItem,
};

pub fn style(fg: Color) -> Style { Style::default().fg(fg) }
pub fn style_bg(fg: Color, bg: Color) -> Style { Style::default().fg(fg).bg(bg) }
pub fn bold(fg: Color) -> Style { Style::default().fg(fg).add_modifier(Modifier::BOLD) }
pub fn bold_bg(fg: Color, bg: Color) -> Style {
    Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD)
}
pub fn dim_style() -> Style { Style::default().fg(Color::DarkGray) }

pub fn strip_ext(name: &str) -> String {
    for ext in &[".mp3", ".flac", ".wav", ".ogg", ".m4a", ".MP3", ".FLAC", ".WAV", ".OGG", ".M4A"] {
        if let Some(stripped) = name.strip_suffix(ext) {
            return stripped.to_string();
        }
    }
    name.to_string()
}

pub fn shorten_id(id: &str) -> String {
    if id.len() > 11 {
        format!("{}..", &id[..11])
    } else {
        id.to_string()
    }
}

pub fn help_item<'a>(key: &'a str, desc: &'a str, sep: bool, t: &crate::theme::Theme) -> ListItem<'a> {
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
