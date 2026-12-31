//! Turning a resolved [`ResumeOutcome`] into a [`StartMode`], prompting when a
//! recorded download can no longer be continued.

use crate::cli::DownloadArgs;
use fast_down_api::{ResumeOutcome, StartMode, StateError};
use std::io::IsTerminal;

/// What to do after resolving a download.
pub enum Decision {
    /// Start the run with this mode.
    Start(StartMode),
    /// Abandon the download, keeping any `.part`/`.fd` for a later attempt.
    Cancel,
}

/// Decide how to start a resolved download.
///
/// * `Fresh`/`Resumable` run in `Auto` (resume when valid, otherwise download).
/// * A `Mismatch` is re-downloaded when `--force`/`--yes` is set; otherwise the
///   user chooses. A truncated `.part` whose remote size is unchanged can also
///   be force-resumed, since the recorded ranges still describe the same bytes.
pub fn decide(outcome: &ResumeOutcome, args: &DownloadArgs) -> Decision {
    match outcome {
        ResumeOutcome::Mismatch(error) => {
            if args.force || args.yes {
                return Decision::Start(StartMode::Fresh);
            }
            decide_interactively(error)
        }
        // `Fresh`, `Resumable`, and any unrecognized future non-exhaustive
        // outcome start with the default policy (resume when valid, else fresh).
        _ => Decision::Start(StartMode::Auto),
    }
}

fn decide_interactively(error: &StateError) -> Decision {
    eprintln!("{}", t!("msg.mismatch", error = error));

    if !std::io::stdin().is_terminal() {
        eprintln!("{}", t!("msg.mismatch-no-tty"));
        return Decision::Cancel;
    }

    let force_safe = error.force_safe();

    let mut options = vec![(
        t!("choice.fresh").to_string(),
        Decision::Start(StartMode::Fresh),
    )];
    if force_safe {
        options.push((
            t!("choice.force").to_string(),
            Decision::Start(StartMode::Forced),
        ));
    }
    options.push((t!("choice.cancel").to_string(), Decision::Cancel));

    let labels: Vec<String> = options.iter().map(|(label, _)| label.clone()).collect();
    let selected = dialoguer::Select::with_theme(&dialoguer::theme::ColorfulTheme::default())
        .with_prompt(t!("msg.choose-action").to_string())
        .items(&labels)
        .default(0)
        .interact()
        .unwrap_or(labels.len() - 1);
    options.swap_remove(selected).1
}
