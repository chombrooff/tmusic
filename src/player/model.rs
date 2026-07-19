use std::path::PathBuf;
use std::time::Duration;

pub const SAMPLE_RING_CAPACITY: usize = 8192;

#[derive(Debug, Clone, PartialEq)]
pub enum PlayStatus {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub status:         PlayStatus,
    pub current_path:   Option<PathBuf>,
    pub current_name:   String,
    pub artist:         String,
    pub album:          String,
    pub elapsed:        Duration,
    pub total_duration: Option<Duration>,
    pub volume:         f32,
    pub track_ended:    bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        PlayerState {
            status:         PlayStatus::Stopped,
            current_path:   None,
            current_name:   String::new(),
            artist:         String::new(),
            album:          String::new(),
            elapsed:        Duration::ZERO,
            total_duration: None,
            volume:         1.0,
            track_ended:    false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_playerstate_default() {
        let s = PlayerState::default();
        assert_eq!(s.status, PlayStatus::Stopped);
        assert!(s.current_path.is_none());
        assert!(s.current_name.is_empty());
        assert_eq!(s.volume, 1.0);
        assert_eq!(s.elapsed, Duration::ZERO);
        assert!(!s.track_ended);
    }

    #[test]
    fn test_playstatus_equality() {
        assert_eq!(PlayStatus::Playing, PlayStatus::Playing);
        assert_eq!(PlayStatus::Paused, PlayStatus::Paused);
        assert_eq!(PlayStatus::Stopped, PlayStatus::Stopped);
        assert_ne!(PlayStatus::Playing, PlayStatus::Stopped);
    }
}
