mod config;
mod cover_art;
mod equalizer;
mod lyrics;
mod mpris;
mod app;
mod browser;
mod library;
mod player;
mod queue;
mod ui;
mod visualizer;
mod playlist;
mod theme;
mod youtube;

use std::os::unix::io::IntoRawFd;
use anyhow::Result;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture,
        Event, KeyCode, KeyEventKind, KeyEvent, KeyModifiers,
        MouseEvent, MouseEventKind, MouseButton,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::Duration};

use crate::app::{App, Page, YouTubeMode};
use crate::config::Config;
use crate::player::PlayStatus;
use crate::visualizer::{Visualizer, VisualizerMode};

fn resolve_visualizer(args_vis: Option<VisualizerMode>, config_vis: &str) -> VisualizerMode {
    args_vis.unwrap_or_else(|| VisualizerMode::from_str(config_vis).unwrap_or(VisualizerMode::Bars))
}

fn parse_args() -> Option<VisualizerMode> {
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--visualizer" {
            if let Some(val) = args.get(i + 1) {
                if let Some(mode) = VisualizerMode::from_str(val) {
                    return Some(mode);
                } else {
                    eprintln!("Unknown visualizer mode '{}'. Use: off | bars | radial | wave | mirror | pulse | dynamic", val);
                    std::process::exit(1);
                }
            } else {
                eprintln!("--visualizer requires a value: off | bars | radial | wave | mirror | pulse | dynamic");
                std::process::exit(1);
            }
        }
        i += 1;
    }
    None
}

fn main() -> Result<()> {
    // Suppress ALSA underrun warnings (harmless)
    let _null_fd = std::fs::File::create("/dev/null")
        .ok()
        .map(|f| f.into_raw_fd())
        .map(|fd| unsafe { libc::dup2(fd, libc::STDERR_FILENO) });

    let config = Config::load();
    let args_vis = parse_args();
    let vis_mode = resolve_visualizer(args_vis, &config.visualizer);
    let visualizer = Visualizer::new(vis_mode)
        .with_sensitivity(config.sensitivity);
    let default_volume = config.default_volume;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend  = CrosstermBackend::new(stdout);
    let mut term = Terminal::new(backend)?;

    let result = run_app(&mut term, visualizer, default_volume, config);

    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    term.show_cursor()?;

    if let Err(e) = result {
        eprintln!("TMusic10 error: {e}");
    }
    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    visualizer: Visualizer,
    default_volume: f32,
    config: Config,
) -> Result<()> {
    let mut app = App::new(visualizer, default_volume, &config)?;

    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    handle_key(&mut app, key);
                }
                Event::Mouse(mouse) => {
                    handle_mouse(&mut app, mouse, terminal);
                }
                _ => {}
            }
        }

        app.tick();

        if !app.running { break; }
    }

    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    // ── Save playlist input mode ────────────────────────────────
    if app.save_input_open {
        match key.code {
            KeyCode::Char(c) => { app.save_input.push(c); }
            KeyCode::Backspace => { app.save_input.pop(); }
            KeyCode::Enter => app.submit_save_input(),
            KeyCode::Esc => app.cancel_save_input(),
            _ => {}
        }
        return;
    }

    // ── YouTube input mode (typing search/URL) ─────────────────────
    if matches!(app.yt_state.mode, YouTubeMode::SearchInput | YouTubeMode::UrlInput) {
        match key.code {
            KeyCode::Char(c) => { app.yt_state.input.push(c); }
            KeyCode::Backspace => { app.yt_state.input.pop(); }
            KeyCode::Enter => if let Err(e) = app.yt_submit_input() {
                app.status_msg = format!("Error: {}", e);
            }
            KeyCode::Esc => app.yt_cancel_input(),
            _ => {}
        }
        return;
    }

    // ── Library refresh (Ctrl+R) ─────────────────────────────────
    if key.code == KeyCode::Char('r') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.refresh_library();
        return;
    }

    // ── EQ page-specific handling ─────────────────────────────────
    if app.page == Page::Eq {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => app.eq_state.selected_band = app.eq_state.selected_band.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                if app.eq_state.selected_band + 1 < crate::equalizer::BAND_COUNT {
                    app.eq_state.selected_band += 1;
                }
            }
            KeyCode::Left | KeyCode::Char('h') => app.eq_adjust_gain(-1.0),
            KeyCode::Right | KeyCode::Char('l') => app.eq_adjust_gain(1.0),
            KeyCode::Char(' ') => app.eq_toggle_enabled(),
            KeyCode::Char('r') | KeyCode::Char('R') => app.eq_reset(),
            KeyCode::Char('e') | KeyCode::Char('E') => app.toggle_eq_page(),
            KeyCode::Esc | KeyCode::Backspace => { let _ = app.go_back(); }
            _ => {}
        }
        return;
    }

    match key.code {
        // ── App ──────────────────────────────────────────────────────
        KeyCode::Char('q') | KeyCode::Char('Q') => app.quit(),
        KeyCode::Char('1') => app.set_page(Page::Playlist),
        KeyCode::Char('2') => app.set_page(Page::Browser),
        KeyCode::Char('3') => app.set_page(Page::YouTube),
        KeyCode::Char('4') => app.set_page(Page::Help),
        KeyCode::Tab       => app.switch_page(),

        // ── Navigation ───────────────────────────────────────────────
        KeyCode::Up   | KeyCode::Char('k') => app.move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::Char('h') => app.move_left(),
        KeyCode::Char('l') => app.move_right(),

        KeyCode::Enter     => if let Err(e) = app.enter() { app.status_msg = format!("Error: {}", e); }
        KeyCode::Backspace | KeyCode::Esc => if let Err(e) = app.go_back() { app.status_msg = format!("Error: {}", e); }

        // ── Cover art (Alt+C) ────────────────────────────────────────
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::ALT) => {
            crate::cover_art::open_cover_external();
        }

        // ── Queue management ────────────────────────────────────────
        KeyCode::Char('a') | KeyCode::Char('A') => app.add_to_queue(),
        KeyCode::Char('d') | KeyCode::Char('D') | KeyCode::Delete    => {
            if app.picker_open {
                app.delete_selected_playlist();
            } else if app.page == Page::YouTube
                && matches!(app.yt_state.mode, YouTubeMode::SearchResults)
            {
                if let Err(e) = app.yt_download_selected() {
                    app.status_msg = format!("Error: {}", e);
                }
            } else {
                app.remove_from_queue();
            }
        }
        KeyCode::Char('c') | KeyCode::Char('C') => app.clear_queue(),

        // ── Playlist save / load ─────────────────────────────────────
        KeyCode::Char('y') | KeyCode::Char('Y') => app.open_save_input(),
        KeyCode::Char('L') => {
            if app.picker_open {
                app.close_picker();
            } else {
                app.open_picker();
            }
        }

        // ── Visualizer cycle / YouTube video ─────────────────────────
        KeyCode::Char('v') | KeyCode::Char('V') => {
            if app.page == Page::YouTube
                && matches!(app.yt_state.mode, YouTubeMode::SearchResults)
            {
                if let Err(e) = app.yt_play_video_selected() {
                    app.status_msg = format!("Error: {}", e);
                }
            } else {
                app.cycle_visualizer();
            }
        }
        KeyCode::Char('t') | KeyCode::Char('T') => app.cycle_theme(),

        // ── EQ toggle ────────────────────────────────────────────────
        KeyCode::Char('e') | KeyCode::Char('E') => app.toggle_eq_page(),

        // ── Playback ─────────────────────────────────────────────────
        KeyCode::Char(' ')        => app.play_or_pause(),
        KeyCode::Char('s') | KeyCode::Char('S') => app.stop(),
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Char('>') => app.next_track(),
        KeyCode::Char('p') | KeyCode::Char('P') | KeyCode::Char('<') => app.prev_track(),

        // ── Seek ─────────────────────────────────────────────────────
        KeyCode::Left  => app.seek_backward(),
        KeyCode::Right => app.seek_forward(),

        // ── Shuffle / Repeat ─────────────────────────────────────────
        KeyCode::Char('z') | KeyCode::Char('Z') => app.toggle_shuffle(),
        KeyCode::Char('r') | KeyCode::Char('R') => app.cycle_repeat(),

        // ── Volume ───────────────────────────────────────────────────
        KeyCode::Char('+') | KeyCode::Char('=') => app.volume_up(),
        KeyCode::Char('-')                       => app.volume_down(),

        _ => {}
    }
}

fn handle_mouse<B: ratatui::backend::Backend>(
    app: &mut App,
    mouse: MouseEvent,
    terminal: &mut Terminal<B>,
) {
    match mouse.kind {
        MouseEventKind::ScrollUp => {
            app.volume_up();
        }
        MouseEventKind::ScrollDown => {
            app.volume_down();
        }
        MouseEventKind::Down(MouseButton::Left) => {
            if app.player.state().status == PlayStatus::Stopped { return; }
            let area = terminal.size().ok();
            if let Some(area) = area {
                let bar_y_start = area.height.saturating_sub(5);
                if mouse.row >= bar_y_start && mouse.row <= area.height.saturating_sub(2) {
                    let inner_x = mouse.column.saturating_sub(1) as f64;
                    let inner_w = area.width.saturating_sub(2) as f64;
                    if inner_w > 0.0 {
                        let ratio = (inner_x / inner_w).clamp(0.0, 1.0);
                        app.seek_ratio(ratio);
                    }
                }
            }
        }
        _ => {}
    }
}
