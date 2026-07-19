use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_volume")]
    pub default_volume: f32,
    #[serde(default = "default_visualizer")]
    pub visualizer: String,
    #[serde(default = "default_sensitivity")]
    pub sensitivity: f64,
    #[serde(default)]
    pub notifications: NotificationsConfig,
    #[serde(default)]
    pub crossfade: CrossfadeConfig,
    #[serde(default)]
    pub keybindings: KeybindingsConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NotificationsConfig {
    #[serde(default = "default_notif_enabled")]
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CrossfadeConfig {
    #[serde(default = "default_crossfade_enabled")]
    pub enabled: bool,
    #[serde(default = "default_crossfade_duration")]
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeybindingsConfig {
    #[serde(default = "default_kb_play_pause")]
    pub play_pause: String,
    #[serde(default = "default_kb_stop")]
    pub stop: String,
    #[serde(default = "default_kb_next")]
    pub next: String,
    #[serde(default = "default_kb_prev")]
    pub prev: String,
    #[serde(default = "default_kb_vol_up")]
    pub volume_up: String,
    #[serde(default = "default_kb_vol_down")]
    pub volume_down: String,
    #[serde(default = "default_kb_seek_fwd")]
    pub seek_forward: String,
    #[serde(default = "default_kb_seek_bwd")]
    pub seek_backward: String,
    #[serde(default = "default_kb_shuffle")]
    pub toggle_shuffle: String,
    #[serde(default = "default_kb_repeat")]
    pub cycle_repeat: String,
    #[serde(default = "default_kb_visual")]
    pub cycle_visualizer: String,
    #[serde(default = "default_kb_theme")]
    pub cycle_theme: String,
    #[serde(default = "default_kb_queue_add")]
    pub add_to_queue: String,
    #[serde(default = "default_kb_queue_remove")]
    pub remove_from_queue: String,
    #[serde(default = "default_kb_queue_clear")]
    pub clear_queue: String,
    #[serde(default = "default_kb_save")]
    pub save_playlist: String,
    #[serde(default = "default_kb_load")]
    pub load_playlist: String,
    #[serde(default = "default_kb_page1")]
    pub page_playlist: String,
    #[serde(default = "default_kb_page2")]
    pub page_browser: String,
    #[serde(default = "default_kb_page3")]
    pub page_youtube: String,
    #[serde(default = "default_kb_page4")]
    pub page_help: String,
    #[serde(default = "default_kb_tab")]
    pub tab_page: String,
    #[serde(default = "default_kb_quit")]
    pub quit: String,
    #[serde(default = "default_kb_cover")]
    pub open_cover: String,
    #[serde(default = "default_kb_eq")]
    pub toggle_eq: String,
}

fn default_theme() -> String { "default".to_string() }
fn default_volume() -> f32 { 1.0 }
fn default_visualizer() -> String { "bars".to_string() }
fn default_sensitivity() -> f64 { 1.0 }
fn default_notif_enabled() -> bool { true }
fn default_crossfade_enabled() -> bool { false }
fn default_crossfade_duration() -> f64 { 3.0 }

fn default_kb_play_pause() -> String { "Space".to_string() }
fn default_kb_stop() -> String { "s,S".to_string() }
fn default_kb_next() -> String { "n,N,>".to_string() }
fn default_kb_prev() -> String { "p,P,<".to_string() }
fn default_kb_vol_up() -> String { "+,=".to_string() }
fn default_kb_vol_down() -> String { "-".to_string() }
fn default_kb_seek_fwd() -> String { "Right".to_string() }
fn default_kb_seek_bwd() -> String { "Left".to_string() }
fn default_kb_shuffle() -> String { "z,Z".to_string() }
fn default_kb_repeat() -> String { "r,R".to_string() }
fn default_kb_visual() -> String { "v,V".to_string() }
fn default_kb_theme() -> String { "t,T".to_string() }
fn default_kb_queue_add() -> String { "a,A".to_string() }
fn default_kb_queue_remove() -> String { "d,D,Delete".to_string() }
fn default_kb_queue_clear() -> String { "c,C".to_string() }
fn default_kb_save() -> String { "y,Y".to_string() }
fn default_kb_load() -> String { "L".to_string() }
fn default_kb_page1() -> String { "1".to_string() }
fn default_kb_page2() -> String { "2".to_string() }
fn default_kb_page3() -> String { "3".to_string() }
fn default_kb_page4() -> String { "4".to_string() }
fn default_kb_tab() -> String { "Tab".to_string() }
fn default_kb_quit() -> String { "q,Q".to_string() }
fn default_kb_cover() -> String { "Alt+C".to_string() }
fn default_kb_eq() -> String { "E".to_string() }

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: default_theme(),
            default_volume: default_volume(),
            visualizer: default_visualizer(),
            sensitivity: default_sensitivity(),
            notifications: NotificationsConfig::default(),
            crossfade: CrossfadeConfig::default(),
            keybindings: KeybindingsConfig::default(),
        }
    }
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        NotificationsConfig { enabled: default_notif_enabled() }
    }
}

impl Default for CrossfadeConfig {
    fn default() -> Self {
        CrossfadeConfig { enabled: default_crossfade_enabled(), duration_secs: default_crossfade_duration() }
    }
}

impl Default for KeybindingsConfig {
    fn default() -> Self {
        KeybindingsConfig {
            play_pause: default_kb_play_pause(),
            stop: default_kb_stop(),
            next: default_kb_next(),
            prev: default_kb_prev(),
            volume_up: default_kb_vol_up(),
            volume_down: default_kb_vol_down(),
            seek_forward: default_kb_seek_fwd(),
            seek_backward: default_kb_seek_bwd(),
            toggle_shuffle: default_kb_shuffle(),
            cycle_repeat: default_kb_repeat(),
            cycle_visualizer: default_kb_visual(),
            cycle_theme: default_kb_theme(),
            add_to_queue: default_kb_queue_add(),
            remove_from_queue: default_kb_queue_remove(),
            clear_queue: default_kb_queue_clear(),
            save_playlist: default_kb_save(),
            load_playlist: default_kb_load(),
            page_playlist: default_kb_page1(),
            page_browser: default_kb_page2(),
            page_youtube: default_kb_page3(),
            page_help: default_kb_page4(),
            tab_page: default_kb_tab(),
            quit: default_kb_quit(),
            open_cover: default_kb_cover(),
            toggle_eq: default_kb_eq(),
        }
    }
}

pub fn config_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home).join(".config").join("tmusic10")
}
