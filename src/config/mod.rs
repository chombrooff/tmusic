pub mod model;
pub mod parser;

pub use model::Config;

impl Config {
    pub fn load() -> Self {
        let config_path = config_file_path();
        if !config_path.exists() {
            let cfg = Config::default();
            if let Err(e) = cfg.save() {
                eprintln!("Failed to create default config: {}", e);
            }
            return cfg;
        }
        match std::fs::read_to_string(&config_path) {
            Ok(content) => match toml::from_str(&content) {
                Ok(cfg) => cfg,
                Err(e) => {
                    eprintln!("Config parse error (using defaults): {}", e);
                    Config::default()
                }
            },
            Err(e) => {
                eprintln!("Config read error (using defaults): {}", e);
                Config::default()
            }
        }
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = config_file_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = format!(
            "# TMusic10 Configuration\n\
             theme = {:?}\n\
             default_volume = {}\n\
             visualizer = {:?}\n\
             sensitivity = {}\n\n\
             [notifications]\n\
             enabled = {}\n\n\
             [crossfade]\n\
             enabled = {}\n\
             duration_secs = {}\n\n\
             [keybindings]\n\
             play_pause = {:?}\n\
             stop = {:?}\n\
             next = {:?}\n\
             prev = {:?}\n\
             volume_up = {:?}\n\
             volume_down = {:?}\n\
             seek_forward = {:?}\n\
             seek_backward = {:?}\n\
             toggle_shuffle = {:?}\n\
             cycle_repeat = {:?}\n\
             cycle_visualizer = {:?}\n\
             cycle_theme = {:?}\n\
             add_to_queue = {:?}\n\
             remove_from_queue = {:?}\n\
             clear_queue = {:?}\n\
             save_playlist = {:?}\n\
             load_playlist = {:?}\n\
             page_playlist = {:?}\n\
             page_browser = {:?}\n\
             page_youtube = {:?}\n\
             page_help = {:?}\n\
             tab_page = {:?}\n\
             quit = {:?}\n\
             open_cover = {:?}\n\
             toggle_eq = {:?}\n",
            self.theme, self.default_volume, self.visualizer, self.sensitivity,
            self.notifications.enabled, self.crossfade.enabled, self.crossfade.duration_secs,
            self.keybindings.play_pause, self.keybindings.stop,
            self.keybindings.next, self.keybindings.prev,
            self.keybindings.volume_up, self.keybindings.volume_down,
            self.keybindings.seek_forward, self.keybindings.seek_backward,
            self.keybindings.toggle_shuffle, self.keybindings.cycle_repeat,
            self.keybindings.cycle_visualizer, self.keybindings.cycle_theme,
            self.keybindings.add_to_queue, self.keybindings.remove_from_queue,
            self.keybindings.clear_queue, self.keybindings.save_playlist,
            self.keybindings.load_playlist, self.keybindings.page_playlist,
            self.keybindings.page_browser, self.keybindings.page_youtube,
            self.keybindings.page_help, self.keybindings.tab_page,
            self.keybindings.quit, self.keybindings.open_cover,
            self.keybindings.toggle_eq,
        );
        std::fs::write(&path, content)
    }
}

fn config_file_path() -> std::path::PathBuf {
    model::config_dir().join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parser::parse_keybinding;
    use crossterm::event::KeyModifiers;

    #[test]
    fn test_default_values() {
        let cfg = Config::default();
        assert_eq!(cfg.theme, "default");
        assert!((cfg.default_volume - 1.0).abs() < f32::EPSILON);
        assert_eq!(cfg.visualizer, "bars");
        assert!(cfg.notifications.enabled);
        assert!(!cfg.crossfade.enabled);
        assert!((cfg.crossfade.duration_secs - 3.0).abs() < 0.001);
    }

    #[test]
    fn test_save_and_load() {
        let dir = std::env::temp_dir().join("tmusic10_test_config_unit");
        let prev_home = std::env::var("HOME").ok();
        std::env::set_var("HOME", &dir);
        let cfg = Config::default();
        cfg.save().unwrap();
        let loaded = Config::load();
        assert_eq!(loaded.theme, cfg.theme);
        std::fs::remove_dir_all(&dir).ok();
        if let Some(h) = prev_home { std::env::set_var("HOME", h); }
    }

    #[test]
    fn test_load_nonexistent_returns_default() {
        let dir = std::env::temp_dir().join("tmusic10_test_config_nonexist");
        let prev_home = std::env::var("HOME").ok();
        std::env::set_var("HOME", &dir);
        let cfg = Config::load();
        assert_eq!(cfg.theme, "default");
        std::env::remove_var("HOME");
        let cfg2 = Config::load();
        assert_eq!(cfg2.theme, "default");
        std::fs::remove_dir_all(&dir).ok();
        if let Some(h) = prev_home { std::env::set_var("HOME", h); }
    }

    #[test]
    fn test_parse_keybinding_simple() {
        let binds = parse_keybinding("Space");
        assert_eq!(binds.len(), 1);
        assert_eq!(binds[0].0, crossterm::event::KeyCode::Char(' '));
        assert_eq!(binds[0].1, KeyModifiers::NONE);
    }

    #[test]
    fn test_parse_keybinding_alt() {
        let binds = parse_keybinding("Alt+C");
        assert_eq!(binds.len(), 1);
        assert_eq!(binds[0].0, crossterm::event::KeyCode::Char('C'));
        assert_eq!(binds[0].1, KeyModifiers::ALT);
    }

    #[test]
    fn test_parse_keybinding_multi() {
        let binds = parse_keybinding("n,N,>");
        assert_eq!(binds.len(), 3);
        assert_eq!(binds[0].0, crossterm::event::KeyCode::Char('n'));
        assert_eq!(binds[1].0, crossterm::event::KeyCode::Char('N'));
        assert_eq!(binds[2].0, crossterm::event::KeyCode::Char('>'));
    }
}
