//! Live terminal rendering of [`DownloadStats`] plus a printer for one-off
//! messages that must appear above the progress bar.
//!
//! The painter never accumulates bytes itself: every `Event::Progress` carries a
//! full aggregate snapshot, so a repaint is just "redraw from the latest one".

use crate::{cli::DownloadArgs, fmt};
use crossterm::{QueueableCommand, cursor, style::Print, terminal};
use fast_down_api::DownloadStats;
use std::io::{self, IsTerminal, Stderr, Write};

/// Partial-block glyphs, from empty to full.
const BLOCKS: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
/// Number of terminal columns the bar's fixed text (`|...| 100.00% (x/y)`) needs.
const FIXED_COLUMNS: u16 = 36;

/// Renders download progress to stderr. A zero width disables live rendering
/// and makes [`print`](Self::print) write plain lines instead.
#[derive(Debug)]
pub struct Painter {
    width: u16,
    latest: Option<DownloadStats>,
    drawn: bool,
    stderr: Stderr,
}

impl Painter {
    /// Create a painter for the given bar width (0 disables the live bar).
    ///
    /// # Errors
    /// Returns any error from hiding the terminal cursor.
    pub fn new(width: u16) -> io::Result<Self> {
        let mut stderr = io::stderr();
        if width > 0 {
            stderr.queue(cursor::Hide)?;
        }
        Ok(Self {
            width,
            latest: None,
            drawn: false,
            stderr,
        })
    }

    /// Create a painter sized from the arguments and the terminal.
    ///
    /// An explicit `--progress-width` is always honored; otherwise a
    /// non-interactive stderr disables the bar and a terminal width is used
    /// when there is one.
    ///
    /// # Errors
    /// Returns any error from hiding the terminal cursor.
    pub fn from_args(args: &DownloadArgs) -> io::Result<Self> {
        Self::new(resolve_width(args))
    }

    /// Whether the live bar is enabled.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.width > 0
    }

    /// Record the newest aggregate snapshot.
    pub fn update(&mut self, stats: &DownloadStats) {
        self.latest = Some(stats.clone());
    }

    /// Redraw the bar from the latest snapshot (no-op when disabled or empty).
    ///
    /// # Errors
    /// Propagates terminal I/O failures.
    pub fn render(&mut self) -> io::Result<()> {
        if !self.enabled() {
            return Ok(());
        }
        let Some(stats) = self.latest.clone() else {
            return Ok(());
        };
        let (line1, line2) = self.lines(&stats);
        if self.drawn {
            self.stderr.queue(cursor::MoveUp(2))?;
        }
        for line in [&line1, &line2] {
            self.stderr
                .queue(cursor::MoveToColumn(0))?
                .queue(Print(line))?
                .queue(terminal::Clear(terminal::ClearType::UntilNewLine))?
                .queue(Print("\n"))?;
        }
        self.stderr.flush()?;
        self.drawn = true;
        Ok(())
    }

    /// Print a line above the bar, redrawing the bar underneath afterwards.
    ///
    /// # Errors
    /// Propagates terminal I/O failures.
    pub fn print(&mut self, line: &str) -> io::Result<()> {
        if !self.enabled() {
            eprintln!("{line}");
            return Ok(());
        }
        if self.drawn {
            self.stderr.queue(cursor::MoveUp(2))?;
            self.drawn = false;
        }
        self.stderr
            .queue(cursor::MoveToColumn(0))?
            .queue(terminal::Clear(terminal::ClearType::FromCursorDown))?
            .queue(Print(line))?
            .queue(Print("\n"))?
            .flush()
    }

    fn lines(&self, stats: &DownloadStats) -> (String, String) {
        let bar = self.bar(stats);
        let total = if stats.total == 0 {
            "?".to_string()
        } else {
            fmt::size(stats.total)
        };
        let line1 = format!(
            "|{bar}| {:>6.2}% ({}/{total})",
            stats.push.percent,
            fmt::size(stats.push.downloaded),
        );
        let eta = stats
            .push
            .eta
            .map_or_else(|| "--:--:--".to_string(), fmt::duration);
        let line2 = t!(
            "progress.line",
            elapsed = fmt::duration(stats.elapsed),
            speed = fmt::rate(stats.push.bps),
            eta = eta,
        )
        .to_string();
        (line1, line2)
    }

    /// Build the bar, filling each column by how much of its byte span the
    /// written ranges cover.
    fn bar(&self, stats: &DownloadStats) -> String {
        let width = u64::from(self.width);
        if stats.total == 0 {
            return BLOCKS[0].to_string().repeat(self.width as usize);
        }
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let bytes_per_column = stats.total as f64 / width as f64;
        let mut bar = String::with_capacity(self.width as usize);
        let mut cursor = 0;
        for column in 0..width {
            #[allow(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss
            )]
            let start = (column as f64 * bytes_per_column) as u64;
            #[allow(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss
            )]
            let end = ((column + 1) as f64 * bytes_per_column) as u64;
            let mut covered = 0;
            for range in &stats.progress[cursor..] {
                if range.end <= start {
                    cursor += 1;
                    continue;
                }
                if range.start >= end {
                    break;
                }
                covered += range.end.min(end) - range.start.max(start);
            }
            let span = end.saturating_sub(start);
            #[allow(clippy::cast_precision_loss)]
            let fraction = if span == 0 {
                0.0
            } else {
                covered as f64 / span as f64
            };
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss
            )]
            let level = (fraction * (BLOCKS.len() - 1) as f64).round() as usize;
            bar.push(BLOCKS[level.min(BLOCKS.len() - 1)]);
        }
        bar
    }
}

impl Drop for Painter {
    fn drop(&mut self) {
        if self.enabled() {
            let _ = self.stderr.queue(cursor::Show);
            let _ = self.stderr.flush();
        }
    }
}

fn resolve_width(args: &DownloadArgs) -> u16 {
    if let Some(width) = args.progress_width {
        return width;
    }
    if !io::stderr().is_terminal() {
        return 0;
    }
    terminal::size().map_or(50, |(columns, _)| {
        columns.saturating_sub(FIXED_COLUMNS).max(10)
    })
}
