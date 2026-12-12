# M3 進度與驗證紀錄

使用者於 2026-12-12 核准 [M3 計畫](../milestone/m3-read-only-hotsync.md)並指定 Windows 實機為 HandEra 330 接 `COM8`。起點為 `396baabb1a1125270e6595fb16e9fae9a6a52d80`，分支 `codex/m3-read-only-hotsync`。實作前的新增規劃文件為 `doc/milestone/m3-read-only-hotsync.md`，其餘既有未追蹤檔案見計畫。核准的實作路徑為 `src/protocol/serial.rs`、`src/protocol/padp.rs`、`src/protocol/dlp.rs`、`src/bin/pilot-link.rs`、`README.md` 及本紀錄。COM8 診斷後，使用者核准將實機矩陣更新為 Palm OS 3.5.3、加入 `--max-baud 9600` 並擴充實作路徑以包含 `src/protocol/cmp.rs`。

| Phase | Status |
| --- | --- |
| Phase 01 原版 Direct Serial 對照 | Complete |
| Phase 02 Rust 唯讀 DLP 與 CLI | Complete |
| Phase 03 雙平台模擬器與實機驗證 | Complete |

## Phase 01 原版 Direct Serial 對照

Status: Complete

- Verification: `validate_harness.py --stage planning --proposed doc/milestone/m3-read-only-hotsync.md --allow doc/milestone/m3-read-only-hotsync.md --plan doc/milestone/m3-read-only-hotsync.md --json --strict` PASS。規劃檔範圍與章節檢查無發現。
- Verification: `pilot-xfer -p serial:/dev/pts/2 -l` PASS。於 Debian 13.8 WSL2 的獨立 CloudpilotEmu 2.3.0 工作階段操作 HandEra 330／Palm OS 3.5.2。基線 ROM 雜湊為 `3ab421d2cdff39736289ce86d52a2319b1ac9d58f96b092b4e683caf2a506674`，與 M2 相同。原版 0.12.5 列出 12 筆 RAM 資料庫。主機輸出、封包及畫面保存於該 Debian 環境的 `/tmp/pilot-link-m3.zrc9h4i3`。
- 原版第一個 DLP 要求使用 PADP 交易 `01`，一般命令間隔為 2，回應與其要求使用相同交易。`ReadSysInfo` 回傳 ROM `03523000`、DLP 1.2，接續 `OpenConduit`。`ReadDBList` 要求使用第 0 張卡及 `a0`（RAM、批次），回應的下一次查詢索引為 `0054`。原版繼續查詢並收到 `0005`（查無後續資料庫），接著寫同步日誌，再以 `EndOfSync` 狀態 `0000` 結束。M3 Rust 的命令範圍省略同步日誌。

## Phase 02 Rust 唯讀 DLP 與 CLI

Status: Complete

- `SerialSession` 在 CMP 交握後保留串列連線和 SLP 讀取狀態。DLP 經 PADP 傳送指定的四種唯讀同步命令，處理多段回應、遺失的 ACK、重送上限、重複封包與 Palm 取消。完整列舉且收到正常的 `EndOfSync` 回應後，CLI 才列印結果。
- Verification: `cargo test` PASS（11 筆單元測試）。`cargo build --verbose`、`cargo build --example serial_handshake`、`cargo fmt --check` 均 PASS。Windows GNU 及 Debian 13.8 WSL2 均使用 Rust 1.100.1。保留既有編譯警告。
- Verification: `python3 target/m2-pty.py /tmp/pilot-link-m3-target/debug/examples/serial_handshake` PASS。確認 CMP 短讀、PADP 分段、重送、CRC、鮑率切換、斷線和端點重新開啟。
- Verification: `python3 target/m3-pty.py /tmp/pilot-link-m3-target/debug/pilot-link /tmp/pilot-link-m3.zrc9h4i3/bridge.log` PASS。使用原版在模擬器擷取的 DLP 回應，經 Linux PTY 測試 CLI 的多段列舉、錯誤交易、請求 ACK 遺失、回應重複、重新連線、DLP 狀態 `0012`、無效回應、連續逾時及斷線。

## Phase 03 雙平台模擬器與實機驗證

Status: Complete

- 使用者確認 Linux 日常回歸使用 Debian WSL2 的 CloudpilotEmu，實機驗收採 Linux 建置經 WSL2 PTY 橋接至 Windows COM8。Windows 模擬器指定使用 SerialLoom 虛擬 COM 配對，等使用者回家自行安裝，驗證後保留供後續測試。文件修訂起點為 `f6eb4f41c162ef2f6f18726da2731a0b34a21701`。本輪更新 M3 計畫、進度紀錄、根目錄 README、Palm OS 工具 README 和既有本機 `status.md`。
- Debian 13.8 WSL2／CloudpilotEmu 2.3.0／HandEra 330／Palm OS 3.5.2。以 CLI 完成兩次同步，同一 PTY 可重連。Palm 顯示 `HotSync operation complete.`。Verification: `python3 target/m3-compare.py /tmp/pilot-link-m3.zrc9h4i3 /tmp/pilot-link-m3.b33xxt2m` PASS。與原版逐欄核對 ROM `03523000`、DLP 1.2 及 12 筆資料庫的名稱、type、creator，兩次均一致。端點追蹤確認每輪只有 `ReadSysInfo`、`OpenConduit`、`ReadDBList`（兩次）及 `EndOfSync`，並收到 `EndOfSync` 成功回應。
- 同一模擬器工作階段在 `OpenConduit` 送達前點 Palm 的 Cancel。Palm 送出 PADP Abort，交易 `ff`，內容 `08 00 00 00`。修正前 CLI 等到 ACK 逾時；修正後 CLI 回報 `OpenConduit: Palm cancelled HotSync`，退出碼 1。保留測試畫面、追蹤及輸出於 WSL2 的 `/tmp/pilot-link-m3.zdh6gk_e`（修正前）和 `/tmp/pilot-link-m3.ag_2jf42`（修正後）。
- Windows 實機診斷確認 COM8 為 AX99100 PCIe 實體埠。115200 baud 及 57600 baud 都收到 CMP ACK，Windows 讀回已設定的新速率，之後三次 `ReadSysInfo` 均未收到任何串列回應。控管其餘條件並維持初始 9600 baud 後，同一台 HandEra 330 從第一個 DLP 命令到 `EndOfSync` 均成功，包含多頁及分段的資料庫回應。證據支持本機使用 9600，鮑率切換後失去通訊的底層原因仍待確認。
- Verification: `pilot-link.exe list --port COM8 --max-baud 9600 --timeout-secs 120` PASS 兩次。使用者從同一台實機發起兩次，Windows 正式 CLI 兩次均以退出碼 0 完成。輸出內容相同，ROM `03533000`（Palm OS 3.5.3）、DLP 1.2、63 筆 RAM 資料庫。再次執行同一流程（交握逾時設為 90 秒），CLI 同樣回報 63 筆，使用者確認 Palm 畫面顯示同步成功。原始記錄位於本機 `target/m3-com8-final-*.stdout`、`target/m3-com8-final.log` 及 `target/m3-com8-screen.stdout`。
- 原版 0.12.5 透過 WSL2 PTY 和暫時的 COM8 轉送，以 `PILOTRATE=9600 pilot-xfer -p serial:/dev/pts/3 -l` 向同一台實機發起測試。CMP 成功。原版的 `ReadSysInfo` 使用長格式 PADP 的 `d0` 標頭，實機無回應。原版退出碼 1，未取得列舉資料。`target/m3-wsl-com-ref.trace` 及 `.log` 保留在本機供診斷。
- Verification: `python3 target/m3-wsl-com.py ref-short` PASS。依使用者核准，橋接僅把原版送出的長格式 PADP 標頭換成短格式，並重算 SLP 長度和校驗。保留 DLP 命令及資料、交易編號、交握、鮑率與實機的回應。原版 0.12.5 取得 63 筆資料庫並收到 `EndOfSync` 成功回應。保留 `target/m3-wsl-com-ref-short.trace` 及 `.log`。
- Verification: `python3 target/m3-wsl-com.py linux linux-1` 和 `python3 target/m3-wsl-com.py linux linux-2` PASS。依使用者核准，Debian 13.8 WSL2 CLI 經 `/dev/pts/1` 和 Windows COM8 在 9600 baud 與 HandEra 330／Palm OS 3.5.3 完成唯讀 HotSync，兩次退出碼 0。Rust 的橋接原樣傳送串列資料。保留 `target/m3-wsl-com-linux-*.trace` 及 `.log`。
- Verification: `python target/m3-real-compare.py target/m3-com8-final-1.stdout target/m3-com8-final-2.stdout target/m3-wsl-com-linux-1.log target/m3-wsl-com-linux-2.log` PASS。Windows 與 Debian 的四份實機輸出與經 PADP 標頭轉換時原版取得的 ROM `03533000`、DLP 1.2、全部 63 筆資料庫的名稱、type 和 creator 完全一致。
- 使用者於 2026-12-12 安裝完成 SerialLoom，並授權繼續 Windows 模擬器驗證。本輪基準為 `c3e8d059feda4cabb7fb6415777640d7701198d3`，四項既有未追蹤檔案見 M3 計畫，本輪追蹤變更限本紀錄。SerialLoom 0.5.0 建立 `COM7 ↔ COM13`，Windows 於測試後仍將兩埠列為正常。保留 SerialLoom 與配對供後續測試。
- Verification: `cargo build --verbose` PASS。Windows GNU／Rust 1.100.1 在本輪基準重新建置 CLI。Verification: `node target/m3-windows-emulator.cjs COM7 COM13` PASS。使用 Edge `158.0.4370.61`、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2，沿用 Phase 01 相同 ROM。橋接程式持續開啟 `COM7`，同一個 Palm 模擬器工作階段從 Local／Direct Serial 發起兩次同步。第一次 CLI 正常結束後，第二個 CLI 程序重新開啟 `COM13`。兩次都列出 12 筆 RAM 資料庫、退出碼 0，Palm 皆顯示 `HotSync operation complete.`。
- Verification: `python3 target/m3-compare.py /tmp/pilot-link-m3.zrc9h4i3 /mnt/g/Rust/pilot-link-rs/target/m3-windows-emulator-OgXNOg` PASS。兩次的 ROM `03523000`、DLP 1.2、全部 12 筆資料庫名稱、type 和 creator 皆符合 Phase 01 原版結果。橋接紀錄確認每輪只有 `ReadSysInfo`、`OpenConduit`、`ReadDBList`（兩次）與 `EndOfSync`，且收到 `EndOfSync` 成功回應。CLI 輸出、雙向封包及兩張完成畫面保存於本機 `target/m3-windows-emulator-OgXNOg/`。

| 環境 | 結果 |
| --- | --- |
| Debian WSL2／CloudpilotEmu 2.3.0／HandEra 330／Palm OS 3.5.2 | PASS。兩次完成、原版資料比對、取消及重連。 |
| Windows GNU／CloudpilotEmu 2.3.0／HandEra 330／Palm OS 3.5.2 | PASS。SerialLoom `COM7 ↔ COM13`，同一模擬器工作階段兩次完成、原版資料比對及同埠重連。 |
| Windows GNU／HandEra 330／Palm OS 3.5.3／COM8，9600 baud | PASS。CLI 完成、重連及原版資料比對通過。使用者確認另外重跑一次的 Palm 完成畫面。 |
| Debian WSL2／HandEra 330／Palm OS 3.5.3／PTY 橋接至 COM8，9600 baud | PASS。CLI 兩次完成、重連及原版資料比對通過。使用者確認其中一次的 Palm 完成畫面。 |

M3 核准的四組模擬器與實機矩陣均已通過。原生 Linux 驅動直接控制 AX99100 仍為 `UNVERIFIED`，屬於獨立的硬體相容性測試。使用者於 2026-12-12 驗收 M3，並授權提交附四組驗證結果的 PR 及查核 Ubuntu CI。
