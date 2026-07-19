use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::{App, Page};
use crate::ui::components::{bold, bold_bg, dim_style, style, style_bg};
use crate::visualizer::VisualizerMode;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let vol = (app.player.state().volume * 100.0).round() as u32;

    let (t1, t2, t3, t4) = match app.page {
        Page::Playlist => (bold_bg(t.black, t.accent), style(t.dark_gray),        style(t.dark_gray),        style(t.dark_gray)),
        Page::Browser  => (style(t.dark_gray),          bold_bg(t.black, t.accent), style(t.dark_gray),        style(t.dark_gray)),
        Page::YouTube  => (style(t.dark_gray),          style(t.dark_gray),        bold_bg(t.black, t.accent), style(t.dark_gray)),
        Page::Help     => (style(t.dark_gray),          style(t.dark_gray),        style(t.dark_gray),        bold_bg(t.black, t.accent)),
        Page::Eq       => (style(t.dark_gray),          style(t.dark_gray),        style(t.dark_gray),        style(t.dark_gray)),
    };
    let eq_label = match app.page {
        Page::Eq => Span::styled(" E:EQ ", bold_bg(t.black, t.accent)),
        _        => Span::styled(" E:EQ  ", style(t.dark_gray)),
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
        eq_label,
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
