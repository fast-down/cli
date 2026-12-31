//! Command-line grammar.
//!
//! These types are pure syntax: URLs, header lines and IP addresses are parsed
//! and validated by `clap` itself, so a malformed argument fails before any
//! network or disk work happens.

mod args;

pub use args::{DownloadArgs, HeaderArg, ListArgs, WriteMethod};

use clap::{CommandFactory, Parser, Subcommand};

/// A fast, multi-threaded downloader.
#[derive(Debug, Parser)]
#[command(name = "fd", version, about, max_term_width = 100)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}
/// Subcommands. A bare `fd <URL>` (no subcommand) is equivalent to
/// `fd download <URL>`.
#[derive(Debug, Subcommand)]
enum Command {
    /// Download a file (the default when no subcommand is given).
    Download(Box<DownloadArgs>),
    /// List resumable downloads found under a directory (default: `.`).
    List(ListArgs),
}

/// A parsed invocation.
#[derive(Debug)]
pub enum Args {
    /// One download.
    Download(Box<DownloadArgs>),
    /// A directory listing.
    List(ListArgs),
}

impl Args {
    /// Parse `argv`, mapping a bare `fd <URL>` onto [`Args::Download`].
    ///
    /// Returns `Ok(None)` when the command line was empty and the help text was
    /// printed (nothing to do).
    ///
    /// # Errors
    /// Returns an error for an unexpected I/O failure while printing help.
    /// User-facing usage errors are handled by `clap`, which prints them and
    /// exits with its own status.
    pub fn parse() -> std::io::Result<Option<Self>> {
        let cli = match Cli::try_parse() {
            Ok(cli) => cli,
            // A positional URL in place of a subcommand: retry as the implicit
            // default command.
            Err(error) => {
                match error.kind() {
                    clap::error::ErrorKind::InvalidSubcommand
                    | clap::error::ErrorKind::UnknownArgument => {
                        match parse_default() {
                            Ok(args) => return Ok(Some(Self::Download(Box::new(args)))),
                            // Report the error from the implicit download
                            // grammar too: it is the more specific one (for
                            // example an invalid option value instead of the
                            // URL being called an unknown subcommand).
                            Err(default_error) => default_error.exit(),
                        }
                    }
                    _ => {}
                }
                error.exit();
            }
        };
        Ok(match cli.command {
            Some(Command::Download(args)) => Some(Self::Download(args)),
            Some(Command::List(args)) => Some(Self::List(args)),
            None => {
                Cli::command().print_help()?;
                println!();
                None
            }
        })
    }
}

/// Parse a bare download invocation (`fd <URL> [OPTIONS]`).
fn parse_default() -> Result<DownloadArgs, clap::Error> {
    #[derive(Debug, Parser)]
    #[command(name = "fd", disable_help_subcommand = true)]
    struct DefaultCli {
        #[command(flatten)]
        args: DownloadArgs,
    }
    DefaultCli::try_parse().map(|cli| cli.args)
}
