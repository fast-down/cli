//! End-to-end tests for the `fd` binary against a local HTTP server.
//!
//! These pin the process-level contract: exit codes per outcome, the bytes that
//! land on disk, redirect following, content-type-derived extensions, resuming a
//! seeded `.part`/`.fd`, and the offline `list` command.

#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const BODY: &[u8] = b"0123456789ABCDEF0123456789ABCDEF0123456"; // 38 bytes
const HTML_BODY: &[u8] = b"<html><head><title>t</title></head><body>hi</body></html>";

struct TestServer {
    port: u16,
}

impl TestServer {
    fn spawn() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                thread::spawn(|| handle_conn(stream));
            }
        });
        Self { port }
    }

    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }
}

fn handle_conn(mut stream: TcpStream) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let path = parts.next().unwrap_or("/").to_string();

    let mut range_header = None;
    let mut user_agent = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("range:") {
            range_header = line
                .split_once(':')
                .map(|(_, value)| value.trim().to_string());
        } else if lower.starts_with("user-agent:") {
            user_agent = line
                .split_once(':')
                .map_or_default(|(_, value)| value.trim().to_string());
        }
    }

    let response = match path.as_str() {
        "/file" => body_response(
            &method,
            "application/octet-stream",
            BODY,
            range_header.as_deref(),
        ),
        "/ua" => body_response(
            &method,
            "text/plain",
            user_agent.as_bytes(),
            range_header.as_deref(),
        ),
        "/redirect3" => redirect("/redirect2"),
        "/redirect2" => redirect("/redirect1"),
        "/redirect1" => redirect("/file"),
        "/404" => simple("404 Not Found", "text/plain", b"not found", &method),
        "/html" => simple("200 OK", "text/html", HTML_BODY, &method),
        _ => simple("404 Not Found", "text/plain", b"no route", &method),
    };
    let _ = stream.write_all(&response);
}

/// A 200, or a 206 with the requested byte slice when a `Range` is present.
fn body_response(method: &str, content_type: &str, body: &[u8], range: Option<&str>) -> Vec<u8> {
    let Some((start, end)) = range.and_then(|value| parse_range(value, body.len())) else {
        return file_response("200 OK", content_type, body, method);
    };
    let slice = &body[start..end];
    let last = end - 1;
    let mut out = format!(
        "HTTP/1.1 206 Partial Content\r\nContent-Type: {content_type}\r\nETag: \"v1\"\r\nContent-Range: bytes {start}-{last}/{}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
        body.len(),
        slice.len()
    )
    .into_bytes();
    if method != "HEAD" {
        out.extend_from_slice(slice);
    }
    out
}

/// A method-aware 200 with `Accept-Ranges: bytes` and a stable `ETag`.
fn file_response(status: &str, content_type: &str, body: &[u8], method: &str) -> Vec<u8> {
    let mut out = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nETag: \"v1\"\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    if method != "HEAD" {
        out.extend_from_slice(body);
    }
    out
}

fn parse_range(value: &str, total: usize) -> Option<(usize, usize)> {
    let spec = value.trim().strip_prefix("bytes=")?;
    let (start, end) = spec.split_once('-')?;
    let start: usize = start.trim().parse().ok()?;
    let end = if end.trim().is_empty() {
        total
    } else {
        end.trim().parse::<usize>().ok()?.saturating_add(1)
    };
    let end = end.min(total);
    (start < end).then_some((start, end))
}

/// A method-aware 200 with `Accept-Ranges: bytes`.
fn simple(status: &str, content_type: &str, body: &[u8], method: &str) -> Vec<u8> {
    let mut out = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    if method != "HEAD" {
        out.extend_from_slice(body);
    }
    out
}

fn redirect(location: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
    .into_bytes()
}

fn spawn_fd(args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_fd"))
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

/// Run `fd` to completion and return its status, within a generous timeout.
fn run_fd(args: &[&str]) -> ExitStatus {
    let mut child = spawn_fd(args);
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            panic!("fd did not exit within 30s: {args:?}");
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn capture_fd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fd"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Seed a resumable-looking `.fd`/`.part` pair whose `ETag` no longer matches the
/// server's (`"stale"` vs `"v1"`), so resolving reports a mismatch rather than
/// having nothing to continue.
fn seed_mismatch(server: &TestServer, dir: &std::path::Path) {
    let seed = 10usize;
    std::fs::write(dir.join("file.part"), &BODY[..seed]).unwrap();
    std::fs::write(
        dir.join("file.fd"),
        format!(
            "url = \"{}\"\nsize = {}\netag = \"stale\"\n\n[config]\ndownloaded_chunk = \"0-{}\"\n",
            server.url("/file"),
            BODY.len(),
            seed - 1,
        ),
    )
    .unwrap();
}

/// A seeded `.fd` whose recorded identity no longer matches the remote is a
/// mismatch; `--yes` makes the tool re-download instead of prompting.
#[test]
fn mismatched_state_with_yes_redownloads() {
    let server = TestServer::spawn();
    let dir = temp_dir("mismatch_yes");
    seed_mismatch(&server, &dir);
    let status = run_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap(), "--yes"]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), BODY);
}

/// The same mismatch with no interactive terminal and no `--yes` must refuse to
/// start rather than guess.
#[test]
fn mismatched_state_without_terminal_cancels() {
    let server = TestServer::spawn();
    let dir = temp_dir("mismatch_cancel");
    seed_mismatch(&server, &dir);
    let output = capture_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(130));
    assert!(
        !dir.join("file").exists(),
        "a refused resume must not produce the output file"
    );
}

/// `--force` starts over even when the recorded state is stale.
#[test]
fn force_overwrites_a_stale_state() {
    let server = TestServer::spawn();
    let dir = temp_dir("mismatch_force");
    seed_mismatch(&server, &dir);
    let status = run_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap(), "--force"]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), BODY);
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fd_e2e_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn not_found_exits_nonzero() {
    let server = TestServer::spawn();
    let dir = temp_dir("404");
    let status = run_fd(&[&server.url("/404"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(1));
}

#[test]
fn success_writes_the_file_and_exits_zero() {
    let server = TestServer::spawn();
    let dir = temp_dir("ok");
    let status = run_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), BODY);
    assert!(
        !dir.join("file.fd").exists(),
        "the .fd must be removed once the file lands"
    );
}

#[test]
fn redirect_chain_is_followed() {
    let server = TestServer::spawn();
    let dir = temp_dir("redirect");
    let status = run_fd(&[&server.url("/redirect3"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), BODY);
}

#[test]
fn html_is_downloaded_with_a_derived_extension() {
    let server = TestServer::spawn();
    let dir = temp_dir("html");
    let status = run_fd(&[&server.url("/html"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("html.htm")).unwrap(), HTML_BODY);
}

/// A seeded `.fd` + matching `.part` must be resumed and completed: the file on
/// disk afterwards is the whole body, proving the range request filled the gap.
#[test]
fn seeded_state_is_resumed() {
    let server = TestServer::spawn();
    let dir = temp_dir("resume");
    let seed = 10usize;
    std::fs::write(dir.join("file.part"), &BODY[..seed]).unwrap();
    std::fs::write(
        dir.join("file.fd"),
        format!(
            "url = \"{}\"\nsize = {}\n\n[config]\ndownloaded_chunk = \"0-{}\"\n",
            server.url("/file"),
            BODY.len(),
            seed - 1,
        ),
    )
    .unwrap();

    let status = run_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(
        std::fs::read(dir.join("file")).unwrap(),
        BODY,
        "the resumed download must reconstruct the whole body"
    );
}

#[test]
fn list_reports_seeded_state() {
    let dir = temp_dir("list");
    std::fs::write(
        dir.join("seeded.fd"),
        "url = \"https://example.com/x\"\nsize = 100\n\n[config]\ndownloaded_chunk = \"0-9\"\n",
    )
    .unwrap();
    let output = capture_fd(&["list", dir.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("seeded.fd") && stdout.contains("https://example.com/x"),
        "list must mention the seeded state, got:\n{stdout}"
    );
}

#[test]
fn list_on_empty_dir_reports_nothing() {
    let dir = temp_dir("list_empty");
    let output = capture_fd(&["list", dir.to_str().unwrap()]);
    assert!(output.status.success());
}

#[test]
fn help_exits_zero_and_prints_to_stdout() {
    for args in [
        vec!["--help"],
        vec!["--version"],
        vec!["download", "--help"],
        vec!["list", "--help"],
    ] {
        let output = capture_fd(&args);
        assert!(output.status.success(), "{args:?} must exit 0");
        assert!(!output.stdout.is_empty(), "{args:?} must write to stdout");
    }
}

/// A bare URL (no subcommand) parses as the default download command.
#[test]
fn bare_url_defaults_to_download() {
    let server = TestServer::spawn();
    let dir = temp_dir("bare");
    let status = run_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), BODY);
}

/// A bad option value on the implicit download grammar reports that option,
/// not the URL as an unknown subcommand.
#[test]
fn invalid_option_value_is_reported_for_bare_url() {
    let output = capture_fd(&["http://127.0.0.1:1/file", "--stall-timeout", "nope"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--stall-timeout"),
        "the invalid option must be named on stderr, got:\n{stderr}"
    );
}

#[test]
fn custom_output_name_is_used() {
    let server = TestServer::spawn();
    let dir = temp_dir("out");
    let status = run_fd(&[
        &server.url("/file"),
        "-d",
        dir.to_str().unwrap(),
        "-o",
        "renamed.bin",
    ]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("renamed.bin")).unwrap(), BODY);
}

/// The opening header and the terminal output path agree when an existing file
/// forces auto-uniquification (`file` -> `file (1)`).
#[test]
fn duplicate_download_header_shows_the_uniquified_name() {
    let server = TestServer::spawn();
    let dir = temp_dir("duplicate");
    std::fs::write(dir.join("file"), b"existing").unwrap();

    let output = capture_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), b"existing");
    assert_eq!(
        std::fs::read(dir.join("file (1)")).unwrap(),
        BODY,
        "the new download lands on the uniquified sibling"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let header_mentions = stdout.matches("file (1)").count();
    assert!(
        header_mentions >= 2,
        "the header name and header path must both show `file (1)`, got:\n{stdout}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("file (1)"),
        "the terminal output path must show `file (1)`, got:\n{stderr}"
    );
}

/// Every request sends the crate's default `User-Agent`; an explicit
/// `-H User-Agent:...` option overrides it instead of being replaced.
#[test]
fn default_user_agent_is_sent_and_explicit_override_wins() {
    let server = TestServer::spawn();
    let default_dir = temp_dir("ua_default");
    let status = run_fd(&[
        &server.url("/ua"),
        "-d",
        default_dir.to_str().unwrap(),
        "-o",
        "ua.txt",
    ]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(default_dir.join("ua.txt")).unwrap(),
        fast_down_api::fast_down::fast_puller::DEFAULT_USER_AGENT,
        "the default User-Agent must reach the server"
    );

    let explicit_dir = temp_dir("ua_explicit");
    let explicit = "custom-agent/1.0 (+https://example.com/bot)";
    let status = run_fd(&[
        &server.url("/ua"),
        "-d",
        explicit_dir.to_str().unwrap(),
        "-o",
        "ua.txt",
        "-H",
        &format!("User-Agent: {explicit}"),
    ]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(explicit_dir.join("ua.txt")).unwrap(),
        explicit,
        "an explicit -H User-Agent must override the default"
    );
}

/// The engine creates missing parent directories.
#[test]
fn nested_save_dir_is_created() {
    let server = TestServer::spawn();
    let dir = temp_dir("nested").join("a").join("b");
    let status = run_fd(&[&server.url("/file"), "-d", dir.to_str().unwrap()]);
    assert_eq!(status.code(), Some(0));
    assert_eq!(std::fs::read(dir.join("file")).unwrap(), BODY);
}

/// An invalid URL must be rejected, not attempted: `fd` reports a usage error
/// and does not exit successfully.
#[test]
fn invalid_url_is_a_usage_error() {
    let output = capture_fd(&["not-a-url"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.is_empty(),
        "a bad invocation must explain itself on stderr"
    );
}
