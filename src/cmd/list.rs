//! `fd list`: report the resumable state (`.fd` files) found under a directory.
//!
//! Reading is fully offline — `peek` never touches the network — so this is a
//! cheap way to see what a later `fd` could resume.

use crate::{
    cli::ListArgs,
    error::{Outcome, Result},
    fmt,
};
use fast_down_api::Record;
use std::path::{Path, PathBuf};

/// List the `.fd` state files under `args.dir`.
///
/// # Errors
/// Returns an error only when the directory itself cannot be read; individual
/// state files that are unreadable are reported inline and skipped.
pub async fn list(args: ListArgs) -> Result<Outcome> {
    let paths = state_files(&args.dir)?;
    if paths.is_empty() {
        println!("{}", t!("list.empty", dir = args.dir.display()));
        return Ok(Outcome::Ok);
    }

    let mut resumable = 0usize;
    for path in &paths {
        match Record::load(path).await {
            Ok(record) => {
                resumable += 1;
                print_entry(path, &record);
            }
            Err(error) => eprintln!("{}: {error}", path.display()),
        }
    }

    println!(
        "\n{}",
        t!("list.summary", found = resumable, total = paths.len())
    );
    Ok(Outcome::Ok)
}

fn print_entry(path: &Path, record: &fast_down_api::Record) {
    let output = path.with_extension("");
    let downloaded = record.downloaded();
    let percent = if record.size == 0 {
        0.0
    } else {
        #[allow(clippy::cast_precision_loss)]
        {
            downloaded as f64 / record.size as f64 * 100.0
        }
    };
    println!(
        "{}\n  {} {}\n  {} {} / {} ({percent:.1}%)\n  {} {}\n  {} {}",
        fmt::path(path),
        t!("list.url"),
        record.url,
        t!("list.progress"),
        fmt::size(downloaded),
        fmt::size(record.size),
        t!("list.elapsed"),
        fmt::duration(record.elapsed),
        t!("list.output"),
        fmt::path(&output),
    );
}

/// Recursively collect every regular `*.fd` file under `dir`, sorted.
fn state_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    walk(dir, &mut found)?;
    found.sort();
    Ok(found)
}

fn walk(dir: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            walk(&path, found)?;
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "fd") {
            found.push(path);
        }
    }
    Ok(())
}
