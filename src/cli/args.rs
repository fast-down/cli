//! The value types of the command line: parsed options and the custom parsers
//! behind them.

use clap::{Args as ClapArgs, ValueEnum};
use std::{net::IpAddr, path::PathBuf, str::FromStr, time::Duration};
use url::Url;

/// The write strategy for downloaded data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum WriteMethod {
    /// Memory-mapped I/O: fastest, but needs a known size and range support.
    Mmap,
    /// Buffered standard I/O: the most compatible, reorders out-of-order chunks.
    Std,
}

/// Arguments for `fd download`.
#[derive(Debug, ClapArgs)]
#[allow(clippy::struct_excessive_bools)]
pub struct DownloadArgs {
    /// The URL to download.
    #[arg(value_parser = Url::parse)]
    pub url: Url,

    /// Save directory.
    #[arg(short = 'd', long = "dir", default_value = ".", value_name = "DIR")]
    pub save_dir: PathBuf,

    /// Output file name (a template when `--parse-filename` is set).
    #[arg(short = 'o', long = "out", value_name = "NAME")]
    pub filename: Option<String>,

    /// Expand `--out` as a template: `{host}`, `{parent_path}`, `{file_name}`,
    /// `{file_stem}`, `{file_ext}` and chrono `%Y-%m-%d`-style sequences.
    /// `{file_ext}` includes the leading dot: write `{file_stem}{file_ext}`
    /// (for example `README.md`), not `{file_stem}.{file_ext}` (which produces
    /// `README..md`).
    #[arg(long)]
    pub parse_filename: bool,

    /// Number of parallel download workers.
    #[arg(short = 't', long, default_value_t = 32)]
    pub threads: usize,

    /// Overwrite an existing output file instead of uniquifying its name.
    #[arg(short = 'f', long)]
    pub force: bool,

    /// Do not resume: re-download from the beginning, ignoring any state.
    #[arg(long)]
    pub no_resume: bool,

    /// Proxy URL (`http://…` / `socks5://…`). Omit to use the system proxy;
    /// pass an empty string to disable the proxy.
    #[arg(short = 'p', long, value_name = "PROXY")]
    pub proxy: Option<String>,

    /// Extra request header, `Name: Value` (repeatable).
    #[arg(short = 'H', long = "header", value_name = "Name: Value")]
    pub header: Vec<HeaderArg>,

    /// Minimum chunk size in bytes.
    #[arg(long, default_value_t = 1024 * 1024)]
    pub min_chunk_size: u64,

    /// Chunk smoothing window in bytes.
    #[arg(long, default_value_t = 8 * 1024)]
    pub chunk_window: u64,

    /// Write buffer size in bytes (only used by `--write-method std`).
    #[arg(long, default_value_t = 16 * 1024 * 1024)]
    pub write_buffer_size: usize,

    /// Cache high watermark in bytes: trigger a merge flush at this size
    /// (only used by `--write-method std`).
    #[arg(long, default_value_t = 16 * 1024 * 1024)]
    pub cache_high_watermark: usize,

    /// Cache low watermark in bytes: after a merge flush, drain down to this
    /// (only used by `--write-method std`).
    #[arg(long, default_value_t = 8 * 1024 * 1024)]
    pub cache_low_watermark: usize,

    /// Write queue capacity.
    #[arg(long, default_value_t = 10240)]
    pub write_queue_cap: usize,

    /// Retry interval after a failed request.
    #[arg(long, default_value = "500ms", value_parser = parse_duration)]
    pub retry_gap: Duration,

    /// How many times to retry fetching the remote metadata.
    #[arg(long, default_value_t = 10)]
    pub retry_times: usize,

    /// Pull timeout: drop and re-establish a connection that stalls this long.
    #[arg(long, default_value = "5s", value_parser = parse_duration)]
    pub pull_timeout: Duration,

    /// Give up after making no progress for this long (`0` disables the guard).
    #[arg(long, default_value = "60s", value_parser = parse_duration)]
    pub stall_timeout: Duration,

    /// Consecutive single-stream restarts without progress before giving up.
    #[arg(long, default_value_t = 3)]
    pub max_unproductive_attempts: u32,

    /// Consecutive failed writes without progress before giving up.
    #[arg(long, default_value_t = 3)]
    pub max_unproductive_pushes: u32,

    /// Upper bound on one metadata prefetch request (`0` disables the bound).
    #[arg(long, default_value = "60s", value_parser = parse_duration)]
    pub prefetch_timeout: Duration,

    /// Upper bound on the range probe as a whole (`0` disables the bound).
    #[arg(long, default_value = "10s", value_parser = parse_duration)]
    pub probe_timeout: Duration,

    /// Number of range-probe attempts, the first one included (`0` skips it).
    #[arg(long, default_value_t = 3)]
    pub probe_attempts: usize,

    /// Wait between range-probe attempts.
    #[arg(long, default_value = "200ms", value_parser = parse_duration)]
    pub probe_gap: Duration,

    /// Connect timeout: bounds one TCP connect (DNS, proxy tunnel, TLS handshake).
    ///
    /// Deliberately separate from `--pull-timeout`: reaching a distant CDN through
    /// a proxy can legitimately take seconds to connect while still streaming at
    /// full speed, so the short pull timeout must not cap the handshake.
    #[arg(long, default_value = "10s", value_parser = parse_duration)]
    pub connect_timeout: Duration,

    /// Progress redraw interval.
    #[arg(long, default_value = "500ms", value_parser = parse_duration)]
    pub repaint_gap: Duration,

    /// Progress bar width; `0` disables the bar.
    #[arg(long)]
    pub progress_width: Option<u16>,

    /// Maximum speculative workers that race a final chunk.
    #[arg(long, default_value_t = 3)]
    pub max_speculative: usize,

    /// Write method.
    #[arg(long, value_enum, default_value_t = WriteMethod::Mmap)]
    pub write_method: WriteMethod,

    /// Pre-allocate the whole file on disk before downloading.
    #[arg(long)]
    pub pre_alloc: bool,

    /// `fsync` the file after the download.
    #[arg(long)]
    pub sync_all: bool,

    /// Maximum number of redirects to follow.
    #[arg(long, default_value_t = 20)]
    pub max_redirects: usize,

    /// Bind outgoing requests to this local IP (repeatable).
    #[arg(long = "ip", value_name = "IP")]
    pub local_address: Vec<IpAddr>,

    /// Pick local IPs interactively instead of passing `--ip`.
    #[arg(short = 'i', long)]
    pub interface: bool,

    /// Persist cookies returned by the server across requests.
    #[arg(long)]
    pub cookie_store: bool,

    /// Accept invalid TLS certificates (dangerous).
    #[arg(long)]
    pub accept_invalid_certs: bool,

    /// Accept invalid TLS hostnames (dangerous).
    #[arg(long)]
    pub accept_invalid_hostnames: bool,

    /// Print extra diagnostics.
    #[arg(short = 'v', long)]
    pub verbose: bool,

    /// Answer every prompt with its default.
    #[arg(short = 'y', long)]
    pub yes: bool,
}

/// Arguments for `fd list`.
#[derive(Debug, ClapArgs)]
pub struct ListArgs {
    /// Directory to scan recursively for `.fd` state files.
    #[arg(default_value = ".", value_name = "DIR")]
    pub dir: PathBuf,
}

/// One `--header` argument: `Name: Value`.
#[derive(Debug, Clone)]
pub struct HeaderArg {
    /// Header name.
    pub name: String,
    /// Header value.
    pub value: String,
}

/// A malformed `--header` argument.
#[derive(Debug)]
pub struct HeaderError;

impl std::fmt::Display for HeaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a header must look like `Name: Value` with a non-empty name")
    }
}

impl std::error::Error for HeaderError {}

impl FromStr for HeaderArg {
    type Err = HeaderError;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        let (name, value) = value.split_once(':').map_or((value, ""), |(k, v)| (k, v));
        let name = name.trim();
        if name.is_empty() {
            return Err(HeaderError);
        }
        Ok(Self {
            name: name.to_string(),
            value: value.trim().to_string(),
        })
    }
}

impl std::fmt::Display for HeaderArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.name, self.value)
    }
}

/// A duration from a bare number of seconds or a suffix (`500ms`, `5s`, `2m`).
fn parse_duration(value: &str) -> std::result::Result<Duration, String> {
    let invalid = || format!("invalid duration `{value}` (try `500ms`, `5s` or `2m`)");
    let value = value.trim();
    if let Some(rest) = value.strip_suffix("ms") {
        return rest
            .trim()
            .parse::<u64>()
            .map(Duration::from_millis)
            .map_err(|_| invalid());
    }
    if let Some(rest) = value.strip_suffix('s') {
        return rest
            .trim()
            .parse::<u64>()
            .map(Duration::from_secs)
            .map_err(|_| invalid());
    }
    if let Some(rest) = value.strip_suffix('m') {
        return rest
            .trim()
            .parse::<u64>()
            .map(|m| Duration::from_secs(m.saturating_mul(60)))
            .map_err(|_| invalid());
    }
    value
        .parse::<u64>()
        .map(Duration::from_secs)
        .map_err(|_| invalid())
}
