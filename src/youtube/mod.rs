pub mod model;
pub mod service;

pub use model::{YouTubeVideo, YouTubeDownloadResult, YouTubeAvailability};
pub use service::{YouTubeBackend, detect_backend};
