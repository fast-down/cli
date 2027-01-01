//! Interactive selection of the local bind addresses for a download.

use crate::cli::DownloadArgs;
use std::io::{BufRead, IsTerminal};

/// Resolve the local bind addresses from `--ip`, or interactively from
/// `--interface`.
///
/// # Errors
/// Returns an error when the local interfaces cannot be enumerated.
pub fn select_ips(args: &DownloadArgs) -> crate::error::Result<Vec<std::net::IpAddr>> {
    if !args.interface || !args.local_address.is_empty() {
        return Ok(args.local_address.clone());
    }
    if !std::io::stdin().is_terminal() {
        eprintln!("{}", t!("msg.interface-no-tty"));
        return Ok(Vec::new());
    }
    let interfaces = fast_down_api::fast_down::getifaddrs::get_available_local_ips()?;
    if interfaces.is_empty() {
        eprintln!("{}", t!("msg.no-interface"));
        return Ok(Vec::new());
    }
    let labels: Vec<String> = interfaces
        .iter()
        .map(|interface| format!("{}  ({})", interface.ip, interface.name))
        .collect();

    eprintln!("{}", t!("msg.select-ips"));
    for (index, label) in labels.iter().enumerate() {
        eprintln!("{}) {label}", index + 1);
    }

    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line);
    if read.is_err() {
        return Ok(Vec::new());
    }
    Ok(parse_indices(&line, interfaces.len())
        .into_iter()
        .map(|index| interfaces[index].ip)
        .collect())
}

/// Parse comma- or whitespace-separated 1-based indices; empty input selects
/// nothing and out-of-range or non-numeric tokens are ignored.
fn parse_indices(input: &str, count: usize) -> Vec<usize> {
    let mut indices: Vec<usize> = input
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|token| !token.is_empty())
        .filter_map(|token| token.parse::<usize>().ok())
        .filter_map(|number| number.checked_sub(1))
        .filter(|&index| index < count)
        .collect();
    indices.sort_unstable();
    indices.dedup();
    indices
}

#[cfg(test)]
mod tests {
    use super::parse_indices;

    #[test]
    fn parses_comma_and_space_separated_indices() {
        assert_eq!(parse_indices("1,3\n", 4), vec![0, 2]);
        assert_eq!(parse_indices("2 4", 4), vec![1, 3]);
        assert_eq!(parse_indices(" 1 , 2  3 ", 4), vec![0, 1, 2]);
    }

    #[test]
    fn empty_input_selects_nothing() {
        assert_eq!(parse_indices("", 4), Vec::<usize>::new());
        assert_eq!(parse_indices("  \n", 4), Vec::<usize>::new());
    }

    #[test]
    fn ignores_invalid_and_duplicate_indices() {
        assert_eq!(parse_indices("0,1,5,abc,2,2", 3), vec![0, 1]);
        assert_eq!(parse_indices("3,1", 3), vec![0, 2]);
    }
}
