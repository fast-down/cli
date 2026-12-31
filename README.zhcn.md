<div align="center">
<h1>fast-down: 高性能多线程下载器</h1>

<h3>极速下载 · 超强重试 · 断点续传 · 增量续传</h3>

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

**简体中文** | [繁體中文](README.zhtw.md) | [English](README.md)

</div>

![CLI 界面](https://fd.s121.top/cli.png)

**[访问官网](https://fd.s121.top/)**

## 特性

- **⚡️ 极速下载**  
  自研 [fast-steal](https://github.com/fast-down/fast-steal) 任务窃取算法，实测下载速度是 NDM 的 **2.43 倍**
- **🔄 超强重试**  
  下载时，切换 WiFi、关闭 WiFi、切换代理，都能保证**文件内容正确**
- **⛓️‍💥 断点续传**  
  下到一半**随时暂停**，之后还能**继续传输**
- **⛓️‍💥 增量续传**  
  服务器日志今天下载完成，明天又多了 1000 行，增量续传功能实现**只传输新增的 1000 行**
- **💰 开源免费**  
  所有代码全部公开，由 [share121](https://github.com/share121)、[Cyan](https://github.com/CyanChanges) 与其他贡献者一起维护
- **💻 跨平台**

## 快速安装

### Linux & macOS

使用 curl:

```bash
curl -fsSL https://fd.s121.top/update/cli/install.sh | bash
```

或使用 wget:

```bash
wget -qO- https://fd.s121.top/update/cli/install.sh | bash
```

### Windows

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://fd.s121.top/update/cli/install.ps1 | iex"
```

## 手动下载

| 架构    | Windows   | Linux     | Mac OS    |
| ------- | --------- | --------- | --------- |
| x86_64  | [下载][1] | [下载][4] | [下载][7] |
| x86     | [下载][2] | [下载][5] | ❌ 不支持 |
| aarch64 | [下载][3] | [下载][6] | [下载][8] |

[1]: https://fast-down-update.s121.top/cli/download/latest/windows/x86_64
[2]: https://fast-down-update.s121.top/cli/download/latest/windows/i686
[3]: https://fast-down-update.s121.top/cli/download/latest/windows/aarch64
[4]: https://fast-down-update.s121.top/cli/download/latest/linux/x86_64
[5]: https://fast-down-update.s121.top/cli/download/latest/linux/i686
[6]: https://fast-down-update.s121.top/cli/download/latest/linux/aarch64
[7]: https://fast-down-update.s121.top/cli/download/latest/macos/x86_64
[8]: https://fast-down-update.s121.top/cli/download/latest/macos/aarch64

## 使用方法

```text
> fd download -h
Download a file (the default when no subcommand is given)

Usage: fd download [OPTIONS] <URL>

Arguments:
  <URL>  要下载的 URL

Options:
  -d, --dir <DIR>                     保存目录 [default: .]
  -o, --out <NAME>                    自定义文件名 (--parse-filename 时为模板)
      --parse-filename                展开 --out 中的 {host}/{parent_path}/{file_name}/{file_stem}{file_ext} 等占位符；{file_ext} 含前导点
  -t, --threads <THREADS>             下载线程数 [default: 32]
  -f, --force                         强制覆盖已有文件 (否则自动重命名)
      --no-resume                     禁止断点续传，从头重新下载
  -p, --proxy <PROXY>                 代理地址；不填为系统代理，-p "" 为不使用代理
  -H, --header <Name: Value>          自定义请求头 (可多次使用)
      --min-chunk-size <BYTES>        最小分片大小 [default: 1048576]
      --chunk-window <BYTES>          块平滑窗口 [default: 8192]
      --write-buffer-size <BYTES>     写入缓冲区大小 (--write-method std) [default: 16777216]
      --cache-high-watermark <BYTES>  触发合并刷新的高水位 [default: 16777216]
      --cache-low-watermark <BYTES>   合并刷新后回落到的大小 [default: 8388608]
      --write-queue-cap <N>           写入通道长度 [default: 10240]
      --retry-gap <DURATION>          重试间隔 [default: 500ms]
      --retry-times <N>               元数据获取重试次数 [default: 10]
      --pull-timeout <DURATION>       拉取超时，超时后重连 [default: 5s]
      --repaint-gap <DURATION>        进度刷新间隔 [default: 500ms]
      --progress-width <COLS>         进度条宽度；0 为关闭
      --max-speculative <N>           最大投机线程数 [default: 3]
      --write-method <METHOD>         写入方法 [default: mmap] [possible values: mmap, std]
      --pre-alloc                     下载前预分配整个文件
      --sync-all                      下载完成后 fsync 到磁盘
      --max-redirects <N>             最大重定向次数 [default: 20]
      --ip <IP>                       绑定出口网卡的本地 IP (可多次使用)
  -i, --interface                     交互式选择网卡
      --cookie-store                  跨请求保存 Cookie
      --accept-invalid-certs          允许无效证书 (危险)
      --accept-invalid-hostnames      允许无效主机名 (危险)
  -v, --verbose                       详细输出
  -y, --yes                           所有提示均按默认处理
  -h, --help                          显示帮助
```

`fd <URL>` 等价于 `fd download <URL>`；`fd list [DIR]` 会递归扫描目录下的
`.fd` 状态文件并列出（离线，不联网）。

请求默认发送 `User-Agent: fast-down/<版本> (+https://github.com/fast-down/core)`
（Wikimedia 等站点拒绝无 UA 请求）；可用 `-H "User-Agent: ..."` 覆盖。使用
`--parse-filename` 时 `{file_ext}` 已包含前导点，请写 `{file_stem}{file_ext}`
而不是 `{file_stem}.{file_ext}`（后者会得到 `README..md`）。

### 退出码

| 退出码 | 含义                                                   |
| ------ | ------------------------------------------------------ |
| 0      | 命令成功 (或完成一次列表输出)                          |
| 1      | 下载失败                                               |
| 2      | 下载未完成，已保留 `.part`/`.fd` 以便续传              |
| 130    | 下载被取消 (Ctrl+C)，已保留 `.part`/`.fd` 以便续传     |
```
