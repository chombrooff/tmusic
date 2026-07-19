#[derive(Debug, Clone, PartialEq)]
pub enum VisualizerMode {
    Off,
    Bars,
    Radial,
    Wave,
    MirrorBars,
    Pulse,
    DynamicFrequency,
}

impl VisualizerMode {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "off" => Some(VisualizerMode::Off),
            "bars" => Some(VisualizerMode::Bars),
            "radial" | "circle" => Some(VisualizerMode::Radial),
            "wave" => Some(VisualizerMode::Wave),
            "mirror" | "mirrorbars" => Some(VisualizerMode::MirrorBars),
            "pulse" => Some(VisualizerMode::Pulse),
            "dynamic" | "dynamicfrequency" => Some(VisualizerMode::DynamicFrequency),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            VisualizerMode::Off => "Off",
            VisualizerMode::Bars => "Bars",
            VisualizerMode::Radial => "Radial",
            VisualizerMode::Wave => "Wave",
            VisualizerMode::MirrorBars => "Mirror Bars",
            VisualizerMode::Pulse => "Pulse",
            VisualizerMode::DynamicFrequency => "Dynamic",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            VisualizerMode::Off => VisualizerMode::Bars,
            VisualizerMode::Bars => VisualizerMode::Radial,
            VisualizerMode::Radial => VisualizerMode::Wave,
            VisualizerMode::Wave => VisualizerMode::MirrorBars,
            VisualizerMode::MirrorBars => VisualizerMode::Pulse,
            VisualizerMode::Pulse => VisualizerMode::DynamicFrequency,
            VisualizerMode::DynamicFrequency => VisualizerMode::Off,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BarState {
    pub current: f64,
    pub peak: f64,
    pub peak_hold: u32,
    pub velocity: f64,
}

impl BarState {
    pub fn new() -> Self {
        BarState { current: 0.0, peak: 0.0, peak_hold: 0, velocity: 0.0 }
    }
}

pub const NUM_BARS: usize = 32;
pub const DECAY_SPEED: f64 = 0.06;
pub const GRAVITY: f64 = 0.002;
pub const PEAK_HOLD_MAX: u32 = 8;
pub const PEAK_DECAY: f64 = 0.01;
pub const RISE_SPEED: f64 = 0.30;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_labels() {
        assert_eq!(VisualizerMode::Off.label(), "Off");
        assert_eq!(VisualizerMode::Bars.label(), "Bars");
        assert_eq!(VisualizerMode::Wave.label(), "Wave");
    }

    #[test]
    fn test_mode_cycle() {
        assert_eq!(VisualizerMode::Off.next(), VisualizerMode::Bars);
        assert_eq!(VisualizerMode::Bars.next(), VisualizerMode::Radial);
        assert_eq!(VisualizerMode::DynamicFrequency.next(), VisualizerMode::Off);
    }

    #[test]
    fn test_mode_from_str() {
        assert_eq!(VisualizerMode::from_str("bars"), Some(VisualizerMode::Bars));
        assert_eq!(VisualizerMode::from_str("radial"), Some(VisualizerMode::Radial));
        assert_eq!(VisualizerMode::from_str("circle"), Some(VisualizerMode::Radial));
        assert_eq!(VisualizerMode::from_str("wave"), Some(VisualizerMode::Wave));
        assert_eq!(VisualizerMode::from_str("mirror"), Some(VisualizerMode::MirrorBars));
        assert_eq!(VisualizerMode::from_str("pulse"), Some(VisualizerMode::Pulse));
        assert_eq!(VisualizerMode::from_str("dynamic"), Some(VisualizerMode::DynamicFrequency));
        assert_eq!(VisualizerMode::from_str("off"), Some(VisualizerMode::Off));
        assert_eq!(VisualizerMode::from_str("unknown"), None);
    }

    #[test]
    fn test_bars_defaults() {
        let vis = crate::visualizer::Visualizer::new(VisualizerMode::Bars);
        assert_eq!(vis.num_bars, 32);
        assert_eq!(vis.bar_states.len(), 32);
    }
}
