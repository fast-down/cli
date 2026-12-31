//! `fd`: a fast, multi-threaded downloader built on `fast-down-api`.

#[macro_use]
extern crate rust_i18n;

mod cli;
mod cmd;
mod config;
mod error;
mod fmt;
mod progress;
mod utils;

use cli::Args;
use error::Result;
use mimalloc::MiMalloc;
use rust_i18n::set_locale;
use std::process::ExitCode;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

i18n!("./locales", fallback = "en");

#[tokio::main]
async fn main() -> ExitCode {
    if let Some(locale) = sys_locale::get_locale() {
        set_locale(&locale);
    }
    let Some(args) = (match Args::parse() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("fd: {error}");
            return ExitCode::from(1);
        }
    }) else {
        return ExitCode::SUCCESS;
    };
    match dispatch(args).await {
        Ok(outcome) => ExitCode::from(outcome.code()),
        Err(error) => {
            eprintln!("fd: {error}");
            ExitCode::from(1)
        }
    }
}

async fn dispatch(args: Args) -> Result<error::Outcome> {
    match args {
        Args::Download(args) => cmd::download::download(*args).await,
        Args::List(args) => cmd::list::list(args).await,
    }
}
