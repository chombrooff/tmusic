pub mod model;
pub mod navigation;
pub mod service;
pub mod eq_handler;
pub mod mpris_handler;
pub mod lyrics_handler;
pub mod youtube_handler;

pub use model::{Page, YouTubeMode, truncate_str};
pub use service::App;
