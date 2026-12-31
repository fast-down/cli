//! `fd download` (also the default when no subcommand is given).
//!
//! The whole flow is the API's two phases: resolve with `State::build`, inspect
//! the outcome, then start once. The event stream is the single source of
//! progress — the API only emits when something changed, so there is no
//! separate repaint clock and no shared progress state.

mod decide;
mod events;

use self::decide::{Decision, decide};
use crate::{
    cli::DownloadArgs,
    config::partial_config,
    fmt,
    progress::Painter,
    utils::{ips::select_ips, space},
};
use events::drain;
use fast_down_api::{Ctx, State, TerminationReason, create_channel};

/// Run one download and report how it ended.
///
/// # Errors
/// Returns an error only for a failure outside the download itself (listing
/// interfaces, probing free space). A failed download is reported as
/// `Outcome::Failed`, not an error.
pub async fn download(args: DownloadArgs) -> crate::error::Result<crate::error::Outcome> {
    if args.verbose {
        eprintln!("{args:#?}");
    }
    let local_address = select_ips(&args)?;
    let config = partial_config(&args, local_address);
    let url = args.url.clone();

    let (tx, rx) = create_channel();
    let ctx = Ctx::new();

    // Phase 1: resolve against the remote. Nothing is written yet.
    let ready = match State::new(url, config).build(&tx).await {
        Ok(ready) => ready,
        Err(error) => {
            eprintln!("{}: {error}", t!("err.prepare"));
            return Ok(crate::error::Outcome::Failed);
        }
    };

    let filename = ready
        .final_path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    println!(
        "{}",
        fmt::download_info(&ready.info, &filename, &ready.final_path, args.threads)
    );

    // Refuse to start a download that cannot possibly fit.
    if let Some(needed) = space::shortfall(&ready.final_path, ready.info.size)? {
        eprintln!("{}", t!("msg.no-space", size = fmt::size(needed)));
        return Ok(crate::error::Outcome::Cancelled);
    }

    // Phase 2: commit. A stale resume may need a decision first.
    let mode = match decide(&ready.outcome, &args) {
        Decision::Start(mode) => mode,
        Decision::Cancel => {
            eprintln!("{}", t!("msg.cancelled"));
            return Ok(crate::error::Outcome::Cancelled);
        }
    };
    if args.verbose {
        println!("start mode: {mode:?}");
    }

    let cancel = ctx.clone();
    let handle = ready.start(mode, tx, &ctx);
    let signal = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            cancel.cancel();
        }
    });

    let mut painter = Painter::from_args(&args)?;
    let reason = drain(rx, &mut painter, args.verbose).await;
    signal.abort();
    // The run reports its own end; awaiting the handle just joins the task.
    let _ = handle.await;

    let outcome = report(&mut painter, reason);
    Ok(outcome)
}

/// First unused sibling of `path`: `path`, then `stem (1).ext`, `stem (2).ext`,
/// … using the same naming scheme as the final rename.
fn next_free_path(path: &std::path::Path) -> std::path::PathBuf {
    if std::fs::symlink_metadata(path).is_err() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default();
    let ext = path.extension();
    for index in 1u64.. {
        let mut name = stem.to_os_string();
        name.push(" (");
        name.push(index.to_string());
        if let Some(ext) = ext {
            name.push(").");
            name.push(ext);
        } else {
            name.push(")");
        }
        let candidate = path.with_file_name(name);
        if std::fs::symlink_metadata(&candidate).is_err() {
            return candidate;
        }
    }
    unreachable!("the numbered sibling loop always finds a free name")
}

/// Print the terminal line for a reason and map it to an exit outcome.
fn report(painter: &mut Painter, reason: TerminationReason) -> crate::error::Outcome {
    match reason {
        TerminationReason::Completed => crate::error::Outcome::Ok,
        TerminationReason::Cancelled => {
            let _ = painter.print(&t!("msg.cancelled"));
            crate::error::Outcome::Cancelled
        }
        TerminationReason::Incomplete => {
            let _ = painter.print(&t!("msg.incomplete"));
            crate::error::Outcome::Incomplete
        }
        TerminationReason::Failed => {
            let _ = painter.print(&t!("msg.failed"));
            crate::error::Outcome::Failed
        }
        // `TerminationReason` is non-exhaustive; any future variant that is not
        // `Completed` is, by definition, a non-zero-ending download.
        _ => crate::error::Outcome::Failed,
    }
}

