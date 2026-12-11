# M2 進度與驗證紀錄

使用者核准 [M2 實作計畫](../milestone/m2-hotsync-handshake.md)及其中的 Direct Serial、驗證矩陣與路徑範圍。起始點為 `cd667968f7adfc7a1c8d56a1e8ba952eb5b1aa88`，`codex/m2-hotsync-handshake` 分支。規劃前未追蹤項目記在計畫中。實作前只有規劃文件屬於本輪待提交差異。規劃 validator 檢查一條核准路徑及一份計畫，無發現。

| Phase | Status |
| --- | --- |
| Phase 01 串列橋接與 Debian 原版對照 | Complete |
| Phase 02 Rust Direct Serial 交握與 Debian 驗證 | Complete |
| Phase 03 Windows 虛擬 COM 模擬器驗證 | `UNVERIFIED` |

## Phase 01 串列橋接與 Debian 原版對照

Status: Complete

- Debian 13.8 WSL2、Chromium、CloudpilotEmu 2.3.0 與 HandEra 330／Palm OS 3.5.2。`python3 -B tools/palm-os/serial-bridge.py <測試目錄> --port 8096 --trace` 建立 `/dev/pts/2`。ROM 沿用 M1，SHA-256 `3ab421d2cdff39736289ce86d52a2319b1ac9d58f96b092b4e683caf2a506674`。
- Verification: `pilot-xfer -p serial:/dev/pts/2 -l` PASS。從 Palm 的 Local／Direct Serial 發起，原版 0.12.5 完成 12 個測試資料庫的唯讀列舉。原版 CMP 交握使用 SLP 交易 `ff`，交握片段以十六進位列於下表。原版後續的 DLP 流程僅為確認 Palm 接受主機交握的參考。
- Windows `pnputil /enum-devices /class Ports /connected` 與 `HKLM:\HARDWARE\DEVICEMAP\SERIALCOMM` 只列出實體 PCIe／Bluetooth COM 埠。尚未確認現有虛擬 COM 配對。Windows HandEra 330 雙向橋接及 Rust 模擬器連線為 `UNVERIFIED`。

| 方向 | 交握封包 |
| --- | --- |
| Palm → 主機 CMP Wake | `be ef ed 03 03 02 00 0e ff af 01 c0 00 0a 01 00 01 02 00 00 00 01 c2 00 86 b1` |
| 主機 → Palm PADP ACK | `be ef ed 03 03 02 00 04 ff a5 02 c0 00 0a 1a 85` |
| 主機 → Palm CMP Init | `be ef ed 03 03 02 00 0e ff af 01 c0 00 0a 02 80 01 02 00 00 00 01 c2 00 88 cc` |
| Palm → 主機 PADP ACK | `be ef ed 03 03 02 00 04 ff a5 02 c0 00 0a 1a 85` |

## Phase 02 Rust Direct Serial 交握與 Debian 驗證

Status: Complete

- 函式庫透過 `SerialSession::accept` 等待 Palm 發起交握，校驗 SLP、處理 PADP 確認與有限重送、協商 CMP 速率，再由 `SerialSession::close` 或 Rust 釋放連線。相依套件為 `serialport` 4.10.1（MPL-2.0，停用 Linux 裝置列舉所需的 `libudev` 預設功能）。本次支援 9600 至 115200 的標準速率，採用對端上限內的最高支援速率。既有公開型別和函式簽章維持相容。
- Verification: `cargo test` PASS。Windows 10.0.26300 `x86_64-pc-windows-gnu` 和 Debian 13.8 WSL2 `x86_64-unknown-linux-gnu` 均以 Rust 1.100.1 通過 5 筆單元測試，文件測試 0 筆。
- Verification: `cargo build --verbose` PASS、`cargo build --example serial_handshake` PASS、`cargo fmt --check` PASS，均於上述兩個平台執行。編譯仍報告 47 則既有未使用程式碼與命名警告。
- Verification: `python3 target/m2-pty.py <serial_handshake 執行檔>` PASS。此本機測試驅動經 Linux PTY 呼叫範例，通過 SLP 短讀、PADP 分段、丟失 ACK 後重送、重送上限、損毀標頭及 CRC、損毀之後接收有效喚醒、CMP 版本不相容、無輸入逾時、PTY 斷線及端點再次開啟。以 termios2 讀回核心設定的 115200 baud。校驗錯誤的封包會被捨棄。若等候期內沒有有效封包，回傳校驗錯誤。
- Verification: `cargo run --example serial_handshake -- /dev/pts/2 35` PASS。Debian 上以 Chromium／CloudpilotEmu 2.3.0，兩次各從乾淨的 HandEra 330（Palm OS 3.5.2）工作階段，經 Palm HotSync 畫面發起 Local／Direct Serial。兩次使用同一個 PTY，主機都回報 `CMP handshake complete at 115200 baud` 及 `Serial port closed`。兩個方向的四筆封包與 Phase 01 原版交握逐位元組一致。Palm 繼續顯示 `Identifying user`，等待後續 DLP 操作。原始紀錄在 Debian WSL 本機 `/tmp/pilot-link-m2-rust.dSOYf9`。

## Phase 03 Windows 虛擬 COM 模擬器驗證

- 2026-12-11 使用者核准 [Windows 驅動安裝補充計畫](../milestone/m2-hotsync-handshake.md#windows-虛擬-com-驅動安裝補充計畫)。本階段以 `af941d9de54ab5eea2378edee59b90bb78b34ec9` 為基準。開始時只有補充計畫尚未提交，另有計畫起始盤點的四項既有未追蹤檔案。本階段的版本化紀錄限計畫及本進度文件。
- Verification: `Get-FileHash` 與 `Get-AuthenticodeSignature` PASS。VSPE 1.5.8.489 x64 官方 MSI 的 SHA-256 與補充計畫一致，發行者簽章為 `Valid`。在專案暫存目錄隔離準備 `pyserial` 3.5，Windows Python 可載入並列出目前的 COM 埠。
- `pnputil /enum-devices /class Ports /connected` 檢查到 COM3、COM8、COM9、COM10、COM11 及 COM12 均為既有裝置。安裝前讀得 Secure Boot 啟用，記憶體完整性登錄值為 `0`。
- `Start-Process -Verb RunAs` 送出 Windows UAC 要求。呼叫最後回報「操作被使用者取消」。安裝前後列出的 COM 埠相同，未發現 VSPE 服務或 MSI 安裝日誌。需要從 Windows 桌面接受 UAC 才能執行需提權的預檢與安裝。驅動載入、COM 配對、HandEra 330 交握及復原均為 `UNVERIFIED`。

## 核准矩陣結果

| 平台 | 模擬器、機型、Palm OS | 結果 |
| --- | --- | --- |
| Debian 13.8 WSL2 | CloudpilotEmu 2.3.0、HandEra 330、3.5.2 | PASS，經同一 PTY 交握、關閉並再次交握。 |
| Windows GNU | CloudpilotEmu 2.3.0、HandEra 330、3.5.2 | `UNVERIFIED`，UAC 提升要求已取消，暫用虛擬 COM 配對尚未建立。建置、單元測試及格式已通過。 |

本紀錄的增量完成狀態適用於實作、建置及已執行的情境。M2 完整技術驗證及使用者驗收仍待完成。
