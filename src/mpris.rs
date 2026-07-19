use std::sync::{Arc, Mutex};
use std::time::Duration;
use zbus::blocking::Connection;
use zbus::interface;

#[derive(Debug, Clone, Default)]
pub struct MprisState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub status: String,
    pub length: Duration,
    pub position: Duration,
    pub volume: f64,
    pub shuffle: bool,
    pub loop_status: String,
}

pub trait MprisActions: Send + 'static {
    fn play_pause(&mut self);
    fn pause(&mut self);
    fn play(&mut self);
    fn stop(&mut self);
    fn next(&mut self);
    fn previous(&mut self);
    fn seek(&mut self, offset: i64);
    fn set_volume(&mut self, vol: f64);
    fn set_loop_status(&mut self, status: String);
    fn set_shuffle(&mut self, shuffle: bool);
}

pub struct MprisServer {
    state: Arc<Mutex<MprisState>>,
}

impl MprisServer {
    pub fn new<A: MprisActions>(actions: Arc<Mutex<A>>) -> Self {
        let state = Arc::new(Mutex::new(MprisState::default()));
        let s = state.clone();
        let a = actions.clone();

        std::thread::spawn(move || {
            let conn = match Connection::session() {
                Ok(c) => c,
                Err(e) => { eprintln!("MPRIS: no session bus: {e}"); return; }
            };
            if let Err(e) = conn.request_name("org.mpris.MediaPlayer2.tmusic10") {
                eprintln!("MPRIS: name taken: {e}"); return;
            }

            let root = RootIface { state: s.clone() };
            let player = PlayerIface { state: s.clone(), actions: a.clone() };

            let path = "/org/mpris/MediaPlayer2";
            if conn.object_server().at(path, root).is_err() { return; }
            if conn.object_server().at(path, player).is_err() { return; }

            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        });

        MprisServer { state }
    }

    pub fn update_state(&self, s: MprisState) {
        if let Ok(mut st) = self.state.lock() { *st = s; }
    }
}

struct RootIface { state: Arc<Mutex<MprisState>> }

#[interface(name = "org.mpris.MediaPlayer2")]
impl RootIface {
    fn quit(&self) {}
    fn raise(&self) {}
    fn identity(&self) -> String { "TMusic10".to_string() }
    fn desktop_entry(&self) -> String { "tmusic10".to_string() }
    fn can_quit(&self) -> bool { true }
    fn can_raise(&self) -> bool { false }
    fn has_track_list(&self) -> bool { false }
    fn supported_uri_schemes(&self) -> Vec<String> {
        vec!["file".to_string(), "https".to_string()]
    }
    fn supported_mime_types(&self) -> Vec<String> {
        vec!["audio/mpeg".to_string(), "audio/flac".to_string(),
             "audio/wav".to_string(), "audio/ogg".to_string(),
             "audio/mp4".to_string()]
    }
}

struct PlayerIface {
    state: Arc<Mutex<MprisState>>,
    actions: Arc<Mutex<dyn MprisActions>>,
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl PlayerIface {
    fn play(&self) { if let Ok(mut a) = self.actions.lock() { a.play(); } }
    fn pause(&self) { if let Ok(mut a) = self.actions.lock() { a.pause(); } }
    fn play_pause(&self) { if let Ok(mut a) = self.actions.lock() { a.play_pause(); } }
    fn stop(&self) { if let Ok(mut a) = self.actions.lock() { a.stop(); } }
    fn next(&self) { if let Ok(mut a) = self.actions.lock() { a.next(); } }
    fn previous(&self) { if let Ok(mut a) = self.actions.lock() { a.previous(); } }
    fn seek(&self, offset: i64) { if let Ok(mut a) = self.actions.lock() { a.seek(offset); } }

    fn open_uri(&self, _uri: String) {
        if let Ok(mut a) = self.actions.lock() { a.play(); }
    }

    fn playback_status(&self) -> String {
        self.state.lock().map(|s| s.status.clone()).unwrap_or_else(|_| "Stopped".to_string())
    }

    fn loop_status(&self) -> String {
        self.state.lock().map(|s| s.loop_status.clone()).unwrap_or_else(|_| "None".to_string())
    }

    fn set_loop_status(&self, status: String) {
        if let Ok(mut a) = self.actions.lock() { a.set_loop_status(status); }
    }

    fn shuffle(&self) -> bool { self.state.lock().map(|s| s.shuffle).unwrap_or(false) }
    fn set_shuffle(&self, shuffle: bool) { if let Ok(mut a) = self.actions.lock() { a.set_shuffle(shuffle); } }
    fn volume(&self) -> f64 { self.state.lock().map(|s| s.volume).unwrap_or(1.0) }
    fn set_volume(&self, vol: f64) { if let Ok(mut a) = self.actions.lock() { a.set_volume(vol); } }

    fn position(&self) -> i64 {
        self.state.lock().map(|s| s.position.as_micros() as i64).unwrap_or(0)
    }

    fn minimum_rate(&self) -> f64 { 1.0 }
    fn maximum_rate(&self) -> f64 { 1.0 }
    fn rate(&self) -> f64 { 1.0 }
    fn set_rate(&self, _r: f64) {}

    fn metadata(&self) -> std::collections::HashMap<String, zbus::zvariant::Value<'static>> {
        let s = self.state.lock().ok().map(|g| g.clone()).unwrap_or_default();
        let mut map = std::collections::HashMap::new();
        if !s.title.is_empty() {
            map.insert("xesam:title".to_string(), zbus::zvariant::Value::from(s.title));
        }
        if !s.artist.is_empty() {
            map.insert("xesam:artist".to_string(), zbus::zvariant::Value::from(vec![s.artist]));
        }
        if !s.album.is_empty() {
            map.insert("xesam:album".to_string(), zbus::zvariant::Value::from(s.album));
        }
        if s.length > Duration::ZERO {
            map.insert("mpris:length".to_string(), zbus::zvariant::Value::from(s.length.as_micros() as i64));
        }
        map
    }

    fn can_go_next(&self) -> bool { true }
    fn can_go_previous(&self) -> bool { true }
    fn can_play(&self) -> bool { true }
    fn can_pause(&self) -> bool { true }
    fn can_seek(&self) -> bool { true }
    fn can_control(&self) -> bool { true }
}
