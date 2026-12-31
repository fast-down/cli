<div align="center">
<h1>fast-down: 高效能多執行緒下載器</h1>

<h3>極速下載 · 強效重試 · 斷點續傳 · 增量續傳</h3>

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

**繁體中文** | [简体中文](README.zhcn.md) | [English](README.md)

</div>

![CLI 介面](https://fd.s121.top/cli.png)

**[造訪官網](https://fd.s121.top/)**

## 特色功能

- **⚡️ 極速下載**  
  自研 [fast-steal](https://github.com/fast-down/fast-steal) 工作竊取演算法，實測下載速度為 NDM 的 **2.43 倍**
- **🔄 強效重試**  
  下載過程中，切換 WiFi、關閉 WiFi、切換代理，皆可確保**檔案內容正確無誤**
- **⛓️‍💥 斷點續傳**  
  下載至一半可**隨時暫停**，後續仍能**繼續傳輸**
- **⛓️‍💥 增量續傳**  
  伺服器日誌今日下載完成後，明日若新增 1000 行，透過增量續傳功能僅需**傳輸新增的 1000 行**
- **💰 開源免費**  
  所有程式碼完全公開，由 [share121](https://github.com/share121)、[Cyan](https://github.com/CyanChanges) 及其他貢獻者共同維護
- **💻 跨平台支援**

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

## 手動下載

| 架構    | Windows   | Linux     | Mac OS    |
| ------- | --------- | --------- | --------- |
| x86_64  | [下載][1] | [下載][4] | [下載][7] |
| x86     | [下載][2] | [下載][5] | ❌ 不支援 |
| aarch64 | [下載][3] | [下載][6] | [下載][8] |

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
  <URL>  要下載的 URL

Options:
  -d, --dir <DIR>                     儲存目錄 [default: .]
  -o, --out <NAME>                    自訂檔案名稱 (--parse-filename 時為模板)
      --parse-filename                展開 --out 中的 {host}/{parent_path}/{file_name}/{file_stem}{file_ext} 等佔位符；{file_ext} 含前導點
  -t, --threads <THREADS>             下載執行緒數 [default: 32]
  -f, --force                         強制覆蓋現有檔案 (否則自動重新命名)
      --no-resume                     禁止斷點續傳，從頭重新下載
  -p, --proxy <PROXY>                 代理位址；不填為系統代理，-p "" 為不使用代理
  -H, --header <Name: Value>          自訂請求標頭 (可多次使用)
      --min-chunk-size <BYTES>        最小分片大小 [default: 1048576]
      --chunk-window <BYTES>          區塊平滑視窗 [default: 8192]
      --write-buffer-size <BYTES>     寫入緩衝區大小 (--write-method std) [default: 16777216]
      --cache-high-watermark <BYTES>  觸發合併刷新的高水位 [default: 16777216]
      --cache-low-watermark <BYTES>   合併刷新後回落的大小 [default: 8388608]
      --write-queue-cap <N>           寫入通道長度 [default: 10240]
      --retry-gap <DURATION>          重試間隔 [default: 500ms]
      --retry-times <N>               元資料取得重試次數 [default: 10]
      --pull-timeout <DURATION>       拉取超時，超時後重新連線 [default: 5s]
      --repaint-gap <DURATION>        進度更新間隔 [default: 500ms]
      --progress-width <COLS>         進度條寬度；0 為關閉
      --max-speculative <N>           最大投機執行緒數 [default: 3]
      --write-method <METHOD>         寫入方法 [default: mmap] [possible values: mmap, std]
      --pre-alloc                     下載前預先配置整個檔案
      --sync-all                      下載完成後 fsync 到磁碟
      --max-redirects <N>             最大重新導向次數 [default: 20]
      --ip <IP>                       綁定出口網卡的本地 IP (可多次使用)
  -i, --interface                     互動式選擇網卡
      --cookie-store                  跨請求保存 Cookie
      --accept-invalid-certs          允許無效憑證 (危險)
      --accept-invalid-hostnames      允許無效主機名稱 (危險)
  -v, --verbose                       詳細輸出
  -y, --yes                           所有提示均按預設處理
  -h, --help                          顯示說明
```

`fd <URL>` 等同於 `fd download <URL>`；`fd list [DIR]` 會遞迴掃描目錄下的
`.fd` 狀態檔案並列出（離線，不連網）。

請求預設傳送 `User-Agent: fast-down/<版本> (+https://github.com/fast-down/core)`
（Wikimedia 等站點拒絕無 UA 請求）；可用 `-H "User-Agent: ..."` 覆寫。使用
`--parse-filename` 時 `{file_ext}` 已含前導點，請寫 `{file_stem}{file_ext}`
而不是 `{file_stem}.{file_ext}`（後者會得到 `README..md`）。

### 結束碼

| 結束碼 | 含義                                                   |
| ------ | ------------------------------------------------------ |
| 0      | 命令成功 (或完成一次列表輸出)                          |
| 1      | 下載失敗                                               |
| 2      | 下載未完成，已保留 `.part`/`.fd` 以便續傳              |
| 130    | 下載被取消 (Ctrl+C)，已保留 `.part`/`.fd` 以便續傳     |
```
