//! Crate-wide result type and the process exit status of a command.

use std::error::Error as StdError;

/// A boxed, thread-safe error. Commands use `?` to bubble up any failure; the
/// entry point renders it and maps it to a non-zero exit code.
pub type Result<T> = std::result::Result<T, Box<dyn StdError + Send + Sync + 'static>>;

/// How a command ended, mapped to the process exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The command did what it was asked to (a download completed, a listing was
    /// printed, ...).
    Ok,
    /// A download was cancelled (by the user or by a failed precondition) and
    /// its `.part`/`.fd` were kept for a later resume.
    Cancelled,
    /// A download stopped without completing and without being cancelled.
    Incomplete,
    /// A download failed.
    Failed,
}

impl Outcome {
    /// The process exit code for this outcome.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Ok => 0,
            Self::Failed => 1,
            Self::Incomplete => 2,
            // 128 + SIGINT(2), the shell convention for a Ctrl+C termination.
            Self::Cancelled => 130,
        }
    }
}
