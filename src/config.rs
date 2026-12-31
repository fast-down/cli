//! Map parsed command-line arguments onto [`PartialConfig`].

use crate::cli::{DownloadArgs, WriteMethod as CliWriteMethod};
use fast_down_api::fast_down::Proxy;
use fast_down_api::{Headers, PartialConfig, WriteMethod};
use std::{collections::HashMap, net::IpAddr};

/// Build the [`PartialConfig`] for a download.
///
/// `local_address` is the resolved interface list (from `--ip` or the
/// interactive picker); an empty list lets the OS choose.
#[must_use]
pub fn partial_config(args: &DownloadArgs, local_address: Vec<IpAddr>) -> PartialConfig {
    PartialConfig {
        save_dir: Some(args.save_dir.clone()),
        parse_filename: Some(args.parse_filename),
        filename: args.filename.clone(),
        threads: Some(args.threads),
        proxy: Some(proxy(args.proxy.as_deref())),
        headers: headers(&args.header),
        min_chunk_size: Some(args.min_chunk_size),
        sync_all: Some(args.sync_all),
        pre_alloc: Some(args.pre_alloc),
        write_buffer_size: Some(args.write_buffer_size),
        cache_high_watermark: Some(args.cache_high_watermark),
        cache_low_watermark: Some(args.cache_low_watermark),
        write_queue_cap: Some(args.write_queue_cap),
        retry_gap: Some(args.retry_gap),
        retry_times: Some(args.retry_times),
        pull_timeout: Some(args.pull_timeout),
        stall_timeout: Some(args.stall_timeout),
        max_unproductive_attempts: Some(args.max_unproductive_attempts),
        max_unproductive_pushes: Some(args.max_unproductive_pushes),
        connect_timeout: Some(args.connect_timeout),
        prefetch_timeout: Some(args.prefetch_timeout),
        probe_timeout: Some(args.probe_timeout),
        probe_attempts: Some(args.probe_attempts),
        probe_gap: Some(args.probe_gap),
        progress_emit_gap: Some(args.repaint_gap),
        accept_invalid_certs: Some(args.accept_invalid_certs),
        accept_invalid_hostnames: Some(args.accept_invalid_hostnames),
        write_method: Some(match args.write_method {
            CliWriteMethod::Mmap => WriteMethod::Mmap,
            CliWriteMethod::Std => WriteMethod::Std,
        }),
        local_address: (!local_address.is_empty()).then_some(local_address),
        max_speculative: Some(args.max_speculative),
        chunk_window: Some(args.chunk_window),
        max_redirects: Some(args.max_redirects),
        cookie_store: Some(args.cookie_store),
        resume: Some(!args.no_resume),
        overwrite: args.force.then_some(true),
        // Filled in by the API from the probes / `.fd` on resume.
        downloaded_chunk: None,
    }
}

/// `None` → system proxy, empty → no proxy, otherwise a custom proxy URL.
fn proxy(value: Option<&str>) -> Proxy<String> {
    match value {
        None => Proxy::System,
        Some("") => Proxy::No,
        Some(url) => Proxy::Custom(url.to_string()),
    }
}

fn headers(headers: &[crate::cli::HeaderArg]) -> Option<Headers> {
    if headers.is_empty() {
        return None;
    }
    Some(Headers::from(HashMap::from_iter(
        headers
            .iter()
            .map(|header| (header.name.clone(), header.value.clone())),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::HeaderArg;
    use std::{path::PathBuf, time::Duration};
    use url::Url;

    fn args() -> DownloadArgs {
        DownloadArgs {
            url: Url::parse("https://example.com/a.bin").unwrap(),
            save_dir: PathBuf::from("."),
            filename: None,
            parse_filename: false,
            threads: 32,
            force: false,
            no_resume: false,
            proxy: None,
            header: Vec::new(),
            min_chunk_size: 1024 * 1024,
            chunk_window: 8 * 1024,
            write_buffer_size: 16 * 1024 * 1024,
            cache_high_watermark: 16 * 1024 * 1024,
            cache_low_watermark: 8 * 1024 * 1024,
            write_queue_cap: 10240,
            retry_gap: Duration::from_millis(500),
            retry_times: 10,
            pull_timeout: Duration::from_secs(5),
            stall_timeout: Duration::from_secs(60),
            max_unproductive_attempts: 3,
            max_unproductive_pushes: 3,
            connect_timeout: Duration::from_secs(10),
            prefetch_timeout: Duration::from_secs(60),
            probe_timeout: Duration::from_secs(10),
            probe_attempts: 3,
            probe_gap: Duration::from_millis(200),
            repaint_gap: Duration::from_millis(500),
            progress_width: None,
            max_speculative: 3,
            write_method: CliWriteMethod::Mmap,
            pre_alloc: false,
            sync_all: false,
            max_redirects: 20,
            local_address: Vec::new(),
            interface: false,
            cookie_store: false,
            accept_invalid_certs: false,
            accept_invalid_hostnames: false,
            verbose: false,
            yes: false,
        }
    }

    #[test]
    fn proxy_defaults_to_system() {
        assert_eq!(
            partial_config(&args(), Vec::new()).proxy,
            Some(Proxy::System)
        );
    }

    #[test]
    fn empty_proxy_disables_proxying() {
        let mut a = args();
        a.proxy = Some(String::new());
        assert_eq!(partial_config(&a, Vec::new()).proxy, Some(Proxy::No));
    }

    #[test]
    fn custom_proxy_is_forwarded() {
        let mut a = args();
        a.proxy = Some("socks5://127.0.0.1:1080".into());
        assert_eq!(
            partial_config(&a, Vec::new()).proxy,
            Some(Proxy::Custom("socks5://127.0.0.1:1080".into()))
        );
    }

    #[test]
    fn empty_headers_map_to_none() {
        assert_eq!(partial_config(&args(), Vec::new()).headers, None);
    }

    #[test]
    fn headers_are_collected() {
        let mut a = args();
        a.header = vec![HeaderArg {
            name: "Accept".into(),
            value: "text/plain".into(),
        }];
        let cfg = partial_config(&a, Vec::new());
        assert_eq!(
            cfg.headers.unwrap().get("Accept").map(String::as_str),
            Some("text/plain")
        );
    }

    #[test]
    fn force_sets_overwrite_only_when_requested() {
        assert_eq!(partial_config(&args(), Vec::new()).overwrite, None);
        let mut a = args();
        a.force = true;
        assert_eq!(partial_config(&a, Vec::new()).overwrite, Some(true));
    }

    #[test]
    fn resume_flag_is_inverted() {
        assert_eq!(partial_config(&args(), Vec::new()).resume, Some(true));
        let mut a = args();
        a.no_resume = true;
        assert_eq!(partial_config(&a, Vec::new()).resume, Some(false));
    }

    #[test]
    fn threads_are_forwarded_verbatim() {
        // The engine normalizes a zero pool itself (`task_queue::set_threads`
        // clamps to 1), so the CLI passes the value through unchanged.
        let mut a = args();
        a.threads = 0;
        assert_eq!(partial_config(&a, Vec::new()).threads, Some(0));
    }

    #[test]
    fn watermarks_are_forwarded_independently() {
        let mut a = args();
        a.write_buffer_size = 4 * 1024 * 1024;
        a.cache_high_watermark = 6 * 1024 * 1024;
        a.cache_low_watermark = 3 * 1024 * 1024;
        let cfg = partial_config(&a, Vec::new());
        assert_eq!(cfg.write_buffer_size, Some(4 * 1024 * 1024));
        assert_eq!(cfg.cache_high_watermark, Some(6 * 1024 * 1024));
        assert_eq!(cfg.cache_low_watermark, Some(3 * 1024 * 1024));
    }

    #[test]
    fn retry_times_is_forwarded() {
        let mut a = args();
        a.retry_times = 3;
        assert_eq!(partial_config(&a, Vec::new()).retry_times, Some(3));
    }

    #[test]
    fn new_timeout_and_retry_settings_are_forwarded() {
        let mut a = args();
        a.stall_timeout = Duration::from_secs(90);
        a.max_unproductive_attempts = 5;
        a.max_unproductive_pushes = 7;
        a.prefetch_timeout = Duration::from_secs(45);
        a.probe_timeout = Duration::from_secs(8);
        a.probe_attempts = 2;
        a.probe_gap = Duration::from_millis(350);
        let cfg = partial_config(&a, Vec::new());
        assert_eq!(cfg.stall_timeout, Some(Duration::from_secs(90)));
        assert_eq!(cfg.max_unproductive_attempts, Some(5));
        assert_eq!(cfg.max_unproductive_pushes, Some(7));
        assert_eq!(cfg.prefetch_timeout, Some(Duration::from_secs(45)));
        assert_eq!(cfg.probe_timeout, Some(Duration::from_secs(8)));
        assert_eq!(cfg.probe_attempts, Some(2));
        assert_eq!(cfg.probe_gap, Some(Duration::from_millis(350)));
    }

    #[test]
    fn empty_local_address_is_none() {
        assert_eq!(partial_config(&args(), Vec::new()).local_address, None);
    }

    #[test]
    fn provided_local_address_is_kept() {
        let addr: IpAddr = IpAddr::from([192, 168, 1, 10]);
        assert_eq!(
            partial_config(&args(), vec![addr]).local_address,
            Some(vec![addr])
        );
    }

    #[test]
    fn write_method_maps() {
        let mut a = args();
        a.write_method = CliWriteMethod::Std;
        assert_eq!(
            partial_config(&a, Vec::new()).write_method,
            Some(WriteMethod::Std)
        );
    }
}
