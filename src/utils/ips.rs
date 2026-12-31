//! Interactive selection of the local bind addresses for a download.

use crate::cli::DownloadArgs;
use std::io::IsTerminal;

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
    let picked = dialoguer::MultiSelect::with_theme(&dialoguer::theme::ColorfulTheme::default())
        .with_prompt(t!("msg.select-ips").to_string())
        .items(&labels)
        .interact()?;
    Ok(picked
        .into_iter()
        .map(|index| interfaces[index].ip)
        .collect())
}
