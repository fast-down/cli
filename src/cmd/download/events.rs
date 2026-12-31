//! Consuming the API's event stream while a download runs.

use crate::{fmt, progress::Painter};
use fast_down_api::{Event, Rx, TerminationReason};

/// Consume the event stream until the run terminates.
///
/// The API guarantees exactly one [`Event::Terminated`] as the last event, so
/// this returns as soon as it arrives; a closed channel without it (a panic in
/// the run) is reported as [`TerminationReason::Failed`].
pub async fn drain(rx: Rx, painter: &mut Painter, verbose: bool) -> TerminationReason {
    while let Ok(event) = rx.recv().await {
        if let Some(reason) = observe(event, painter, verbose) {
            return reason;
        }
    }
    TerminationReason::Failed
}

/// Fold one event into the painter, returning a reason only on `Terminated`.
fn observe(event: Event, painter: &mut Painter, verbose: bool) -> Option<TerminationReason> {
    match event {
        Event::Progress(stats) => {
            painter.update(&stats);
            let _ = painter.render();
        }
        Event::Start {
            tmp_path,
            fd_path,
            parsed_config,
        } => {
            if verbose {
                let _ = painter.print(&format!(
                    "writing {} (state {}) with {parsed_config:?}",
                    fmt::path(&tmp_path),
                    fmt::path(&fd_path),
                ));
            }
        }
        Event::Resumed { progress, size, .. } => {
            let done: u64 = progress.iter().map(|range| range.end - range.start).sum();
            let _ = painter.print(&t!(
                "msg.resumed",
                done = fmt::size(done),
                total = fmt::size(size),
            ));
        }
        Event::Allocating(size) => {
            let _ = painter.print(&t!("msg.allocating", size = fmt::size(size)));
        }
        Event::Allocated(_) => {
            let _ = painter.print(&t!("msg.allocated"));
        }
        Event::AllocError(error) => {
            let _ = painter.print(&t!("msg.alloc-error", error = error));
        }
        Event::WriteMethodChosen(method) => {
            if verbose {
                let _ = painter.print(&format!("write method: {method:?}"));
            }
        }
        Event::Flushing => {
            let _ = painter.print(&t!("msg.flushing"));
        }
        Event::Renamed(path) => {
            let _ = painter.print(&t!("msg.output", path = fmt::path(&path)));
        }
        Event::RenameFailed(error) => {
            let _ = painter.print(&t!("err.rename", error = error));
        }
        Event::PrefetchError(error) => {
            let _ = painter.print(&t!("err.prefetch", error = error));
        }
        Event::GenPathError(error) => {
            let _ = painter.print(&t!("err.gen-path", error = error));
        }
        Event::BuildClientError(error) => {
            let _ = painter.print(&t!("err.build-client", error = error));
        }
        Event::BuildPusherError(error) => {
            let _ = painter.print(&t!("err.build-pusher", error = error));
        }
        Event::StateSaveError(error) => {
            let _ = painter.print(&t!("err.state", error = error));
        }
        Event::ResumeError(error) => {
            let _ = painter.print(&t!("err.resume", error = error));
        }
        Event::FlushError(error) => {
            let _ = painter.print(&t!("err.flush", error = error));
        }
        Event::PullError(_, error) => {
            if verbose {
                let _ = painter.print(&t!("err.pull", error = error));
            }
        }
        Event::PushError(_, _, error) => {
            if verbose {
                let _ = painter.print(&t!("err.push", error = error));
            }
        }
        Event::PullTimeout(_) => {
            if verbose {
                let _ = painter.print(&t!("msg.pull-timeout"));
            }
        }
        Event::Terminated(reason) => return Some(reason),
        // Prefetch info, per-chunk pull/push bookkeeping and worker lifecycle are
        // already folded into the aggregate `Progress` frames.
        other => {
            if verbose {
                let _ = painter.print(&format!("{other:?}"));
            }
        }
    }
    None
}
