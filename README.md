<div align="center">
<h1>fast-down: High-Performance Multi-Threaded Downloader</h1>

<h3>Lightning Speed · Robust Retry · Resumable Download · Incremental Resumption</h3>

<p>
   <img src="https://img.shields.io/badge/Build with-Rust-DEA584?style=flat&logo=rust&logoColor=white" alt="Rust">
   <img src="https://img.shields.io/badge/Arch-x86__64%2C%20x86%2C%20ARM64-blue" alt="Hardware">
   <img src="https://img.shields.io/badge/OS-Windows%2C%20macOS%2C%20Linux-orange" alt="Hardware">
   <br>
   <img src="https://img.shields.io/badge/license-MIT-green" alt="License">
   <img src="https://img.shields.io/github/last-commit/fast-down/cli/main" alt="Last commit">
   <img src="https://github.com/fast-down/cli/workflows/Test/badge.svg" alt="Test">
   <img src="https://img.shields.io/crates/v/fast-down-cli.svg" alt="Latest version">
   <br>
   <a href="https://fd.s121.top/"><img src="https://img.shields.io/badge/Website-fd.s121.top-blue?style=flat&logo=google-chrome&logoColor=white" alt="Website"></a>
<a href="https://dc.vacu.top/"><img src="https://img.shields.io/badge/Discord-Online-5865F2.svg?logo=discord&logoColor=white" alt="Discord"></a>
</p>

**English** | [简体中文](README.zhcn.md) | [繁體中文](README.zhtw.md)

</div>

![CLI Interface](https://fd.s121.top/cli.png)

**[Visit Official Website](https://fd.s121.top/)**

## Features

- **⚡️ Lightning-Fast Download**  
  Built-in [fast-steal](https://github.com/fast-down/fast-steal) work-stealing algorithm, with a measured download speed
  **2.43x that of NDM**.
- **🔄 Robust Retry**  
  During download, switching WiFi, disconnecting WiFi, or changing proxies will still guarantee **correct file content
  **.
- **⛓️‍💥 Resumable Download**  
  Pause **at any time** halfway, and **resume the transfer** later.
- **⛓️‍💥 Incremental Resumption**  
  If a server log is fully downloaded today and 1000 new lines are added tomorrow, this feature only transfers the **new
  1000 lines**.
- **💰 Open-Source & Free**  
  Full source code is public, maintained
  by [share121](https://github.com/share121), [Cyan](https://github.com/CyanChanges), and other contributors.
- **💻 Cross-Platform**

## Quick Install

### Linux & macOS

using curl:

```bash
curl -fsSL https://fd.s121.top/update/cli/install.sh | bash
```

Or using wget:

```bash
wget -qO- https://fd.s121.top/update/cli/install.sh | bash
```

### Windows

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://fd.s121.top/update/cli/install.ps1 | iex"
```

## Manual Download

| Architecture | Windows       | Linux         | Mac OS           |
| ------------ | ------------- | ------------- | ---------------- |
| x86_64       | [Download][1] | [Download][4] | [Download][7]    |
| x86          | [Download][2] | [Download][5] | ❌ Not supported |
| aarch64      | [Download][3] | [Download][6] | [Download][8]    |

[1]: https://fast-down-update.s121.top/cli/download/latest/windows/x86_64
[2]: https://fast-down-update.s121.top/cli/download/latest/windows/i686
[3]: https://fast-down-update.s121.top/cli/download/latest/windows/aarch64
[4]: https://fast-down-update.s121.top/cli/download/latest/linux/x86_64
[5]: https://fast-down-update.s121.top/cli/download/latest/linux/i686
[6]: https://fast-down-update.s121.top/cli/download/latest/linux/aarch64
[7]: https://fast-down-update.s121.top/cli/download/latest/macos/x86_64
[8]: https://fast-down-update.s121.top/cli/download/latest/macos/aarch64

## Usage

```text
> fd download -h
Download a file (the default when no subcommand is given)

Usage: fd download [OPTIONS] <URL>

Arguments:
  <URL>  The URL to download

Options:
  -d, --dir <DIR>                     Save directory [default: .]
  -o, --out <NAME>                    Output file name (a template with --parse-filename)
      --parse-filename                Expand `--out` with {host}/{parent_path}/{file_name}/{file_stem}{file_ext}; {file_ext} includes the leading dot
  -t, --threads <THREADS>             Number of parallel download workers [default: 32]
  -f, --force                         Overwrite an existing file instead of uniquifying
      --no-resume                     Do not resume; re-download from the beginning
  -p, --proxy <PROXY>                 Proxy URL; omit for system proxy, "" disables it
  -H, --header <Name: Value>          Extra request header (repeatable)
      --min-chunk-size <BYTES>        Minimum chunk size [default: 1048576]
      --chunk-window <BYTES>          Chunk smoothing window [default: 8192]
      --write-buffer-size <BYTES>     Write buffer size (--write-method std) [default: 16777216]
      --cache-high-watermark <BYTES>  Merge-flush trigger size [default: 16777216]
      --cache-low-watermark <BYTES>   Drain-down size after a merge flush [default: 8388608]
      --write-queue-cap <N>           Write queue capacity [default: 10240]
      --retry-gap <DURATION>          Retry interval [default: 500ms]
      --retry-times <N>               Metadata-fetch retries [default: 10]
      --pull-timeout <DURATION>       Drop and re-connect a stalled pull [default: 5s]
      --repaint-gap <DURATION>        Progress interval [default: 500ms]
      --progress-width <COLS>         Progress bar width; 0 disables it
      --max-speculative <N>           Max speculative workers [default: 3]
      --write-method <METHOD>         Write method [default: mmap] [possible values: mmap, std]
      --pre-alloc                     Pre-allocate the whole file on disk
      --sync-all                      fsync the file after the download
      --max-redirects <N>             Maximum redirects to follow [default: 20]
      --ip <IP>                       Bind outgoing requests to this local IP (repeatable)
  -i, --interface                     Pick local IPs interactively
      --cookie-store                  Persist cookies across requests
      --accept-invalid-certs          Accept invalid TLS certificates (dangerous)
      --accept-invalid-hostnames      Accept invalid TLS hostnames (dangerous)
  -v, --verbose                       Print extra diagnostics
  -y, --yes                           Answer every prompt with its default
  -h, --help                          Print help
```

A bare `fd <URL>` is shorthand for `fd download <URL>`. `fd list [DIR]` scans a
directory recursively for resumable `.fd` state files and prints them without
touching the network.

Requests send `User-Agent: fast-down/<version> (+https://github.com/fast-down/core)`
by default (sites such as Wikimedia reject requests with no UA); override it
with `-H "User-Agent: ..."`. For `--parse-filename`, `{file_ext}` already
includes the leading dot: use `{file_stem}{file_ext}` (not
`{file_stem}.{file_ext}`, which would produce `README..md`).

### Exit codes

| Code | Meaning                                                            |
| ---- | ----------------------------------------------------------------- |
| 0    | The command completed (or a listing was printed).                 |
| 1    | A download failed.                                                |
| 2    | A download stopped incomplete; `.part`/`.fd` are kept to resume.  |
| 130  | A download was cancelled (Ctrl+C); `.part`/`.fd` are kept.        |
