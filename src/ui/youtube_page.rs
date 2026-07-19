use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, List, ListItem, ListState, Paragraph},
};

use crate::app::{App, YouTubeMode, truncate_str};
use crate::ui::components::{bold, bold_bg, style, style_bg, shorten_id};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    match app.yt_state.mode {
        YouTubeMode::Menu => render_menu(frame, app, area),
        YouTubeMode::SearchInput | YouTubeMode::UrlInput => render_input(frame, app, area),
        YouTubeMode::SearchResults => render_results(frame, app, area),
        YouTubeMode::Downloading => render_downloading(frame, app, area),
    }
}

fn render_menu(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let available = app.yt_state.availability.is_available();

    let title = if available { " YouTube " } else { " YouTube ⚠ Tidak Tersedia " };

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
                Span::styled(*title, Style::default().fg(title_col).bg(bg).add_modifier(if is_sel { Modifier::BOLD } else { Modifier::empty() })),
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
            Paragraph::new(Line::from(vec![Span::styled(&app.yt_state.status, style(t.yellow))]))
                .alignment(Alignment::Center),
            status_area,
        );
    }
}

fn render_input(frame: &mut Frame, app: &App, area: Rect) {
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

fn render_results(frame: &mut Frame, app: &App, area: Rect) {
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
            Paragraph::new(vec![Line::from(""), Line::from(Span::styled("  No results found.", style(t.dark_gray)))])
                .block(Block::default()),
            inner,
        );
        return;
    }

    let items: Vec<ListItem> = app.yt_state.results.iter().enumerate()
        .map(|(i, video)| {
            let is_sel = i == app.yt_state.selected;
            let bg = if is_sel { t.sel_bg } else { t.black };
            let num = format!("{:2}.", i + 1);

            ListItem::new(vec![
                Line::from(vec![
                    Span::styled("  ", style_bg(t.white, bg)),
                    Span::styled(if is_sel { "▶ " } else { "  " }, Style::default().fg(t.accent).bg(bg)),
                    Span::styled(num, Style::default().fg(if is_sel { t.accent } else { t.dark_gray }).bg(bg)),
                    Span::styled(truncate_str(&video.title, 50), Style::default().fg(if is_sel { t.white } else { t.accent }).bg(bg)
                        .add_modifier(if is_sel { Modifier::BOLD } else { Modifier::empty() })),
                ]),
                Line::from(vec![
                    Span::styled("       ", style_bg(t.white, bg)),
                    Span::styled(video.duration_str(), style_bg(t.dark_gray, bg)),
                    Span::styled(format!("  {}", shorten_id(&video.id)), style_bg(t.dark_gray, bg)),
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

fn render_downloading(frame: &mut Frame, app: &App, area: Rect) {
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
        Line::from(Span::styled(format!("  {}", msg), Style::default().fg(t.accent).bg(t.black))),
        Line::from(""),
        Line::from(Span::styled("  This may take a moment", style(t.dark_gray))),
    ];

    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Left),
        inner,
    );
}
