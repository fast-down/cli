//! Turning a resolved [`ResumeOutcome`] into a [`StartMode`], prompting when a
//! recorded download can no longer be continued.

use crate::cli::DownloadArgs;
use fast_down_api::{ResumeOutcome, StartMode, StateError};
use std::io::{BufRead, IsTerminal};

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

    eprintln!("{}", t!("msg.choose-action"));
    for (index, (label, _)) in options.iter().enumerate() {
        eprintln!("{}) {label}", index + 1);
    }

    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line);
    let selected = match read {
        Ok(_) => parse_choice(&line, options.len()),
        Err(_) => options.len().saturating_sub(1),
    };
    options.swap_remove(selected).1
}

/// Parse a 1-based numbered choice, defaulting to the last option (Cancel) on
/// invalid input or EOF.
fn parse_choice(input: &str, count: usize) -> usize {
    input
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|number| number.checked_sub(1))
        .filter(|&index| index < count)
        .unwrap_or_else(|| count.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::parse_choice;

    #[test]
    fn parses_numbered_choices() {
        assert_eq!(parse_choice("1\n", 3), 0);
        assert_eq!(parse_choice(" 2 \n", 3), 1);
        assert_eq!(parse_choice("3", 3), 2);
        assert_eq!(parse_choice("2", 2), 1);
    }

    #[test]
    fn invalid_choice_defaults_to_last_option() {
        assert_eq!(parse_choice("", 3), 2);
        assert_eq!(parse_choice("0", 3), 2);
        assert_eq!(parse_choice("4", 3), 2);
        assert_eq!(parse_choice("-1", 3), 2);
        assert_eq!(parse_choice("abc", 3), 2);
        assert_eq!(parse_choice("1 2", 3), 2);
    }
}
