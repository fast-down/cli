//! Human-readable formatting for sizes, durations, paths and the download
//! header.

mod info;
mod path;
mod size;
mod time;

pub use info::download_info;
pub use path::path;
pub use size::{rate, size};
pub use time::duration;
