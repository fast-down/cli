//! The download header printed before a run starts.

use crate::fmt::{path, size};
use fast_down_api::fast_down::UrlInfo;
use std::{fmt::Write as _, path::Path};

/// The header printed before a download starts.
#[must_use]
pub fn download_info(info: &UrlInfo, filename: &str, output: &Path, threads: usize) -> String {
    let mut text = format!(
        "{}: {filename}\n{}: {} ({} bytes)\n{}: {}\n{}: {threads}",
        t!("msg.file-name"),
        t!("msg.file-size"),
        size(info.size),
        info.size,
        t!("msg.file-path"),
        path(output),
        t!("msg.concurrent"),
    );
    if let Some(etag) = &info.file_id.etag {
        let _ = write!(text, "\n{}: {etag}", t!("msg.etag"));
    }
    if let Some(last_modified) = &info.file_id.last_modified {
        let _ = write!(text, "\n{}: {last_modified}", t!("msg.last-modified"));
    }
    text
}
