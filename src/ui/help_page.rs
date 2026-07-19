use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::Span,
    widgets::{Block, Borders, BorderType, List, ListItem},
};

use crate::app::App;
use crate::ui::components::{bold, style, style_bg, help_item};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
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
        help_item("E", "Toggle Equalizer page", true, t),
        help_item("Alt+C", "Open cover art (external)", true, t),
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
        help_item("Enter (EQ)", "Toggle EQ on/off", false, t),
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
