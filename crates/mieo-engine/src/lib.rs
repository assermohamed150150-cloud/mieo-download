//! mieo Download engine: segmented HTTP/HTTPS downloads, queues, scheduling,
//! speed control, integrity checks, and SQLite persistence. No network egress
//! except the user's own download URLs; no accounts, no telemetry.

pub mod db;
pub mod download;
pub mod error;
pub mod hls;
pub mod integrity;
pub mod probe;
pub mod queue;
pub mod speed;
pub mod scheduler;

pub use download::{DownloadTask, Progress};
pub use error::{EngineError, Result};
pub use queue::QueueManager;
