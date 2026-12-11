# M2 進度與驗證紀錄

使用者核准 [M2 實作計畫](../milestone/m2-hotsync-handshake.md)及其中的 Direct Serial、驗證矩陣與路徑範圍。起始點為 `cd667968f7adfc7a1c8d56a1e8ba952eb5b1aa88`，`codex/m2-hotsync-handshake` 分支。規劃前未追蹤項目記在計畫中。實作前只有規劃文件屬於本輪待提交差異。規劃 validator 檢查一條核准路徑及一份計畫，無發現。

| Phase | Status |
| --- | --- |
| Phase 01 串列橋接與 Debian 原版對照 | Complete |
| Phase 02 Rust Direct Serial 交握與 Debian 驗證 | Complete |
| Phase 03 Windows 虛擬 COM 模擬器驗證 | Complete |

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

### Phase 03 改用 SerialLoom 的驗證

Status: Complete

- 2026-12-11 使用者指定 SerialLoom v0.5.0 x64，回到主機旁後授權恢復。基準為 `aca4c46817f229ad3d99a34add42ad3b6263633d`，開始時已有未提交的 SerialLoom 計畫修訂與四項起始未追蹤檔案。此次版本化變更限 M2 計畫及進度紀錄。
- Verification: `Get-FileHash` PASS。官方 `SerialLoom_0.5.0_x64-setup.exe` 對上計畫所列的 SHA-256。`Get-AuthenticodeSignature` 回報 `NotSigned`，符合發布者說明。離線解開安裝檔，套件來源標示為 usbip-win2 0.9.8.1。兩個 catalog 皆由 Microsoft Windows Hardware Compatibility Publisher 簽署。`signtool verify /kp /c <catalog> <driver-or-inf>` PASS，分別核對 `usbip2_ude`、`usbip2_filter` 的 `.sys` 和 `.inf`。
- 首次提權成功。安裝前檢查發現 Windows RE 停用，且沒有列出系統還原點。確認可用原廠卸載程式及 PnPUtil 移除本次新增套件後，修正執行腳本對 WinRE 的額外限制，保存原有 COM、USB 裝置及驅動清單，再重新安裝。未修改 Windows 復原或開機設定。
- Verification: `pnputil /enum-devices /deviceid ROOT\USBIP_WIN2\UDE /connected` PASS。Windows 11 Pro x64（26H2，build 26300.10075）載入控制器，狀態為 `Started`。`oem209.inf`（控制器）與 `oem208.inf`（USB Hub 擴充篩選器）所用的 `.inf`、`.sys`、`.cat` 均與離線核對版本相同。既有 USB 和 COM 裝置在測試期間維持正常，測試埠由 `usbser.inf` 提供。
- Verification: `python -B target/m2-windows-runtime/com-test.py <serial_handshake.exe>` PASS。COM20／COM21 通過合成位元組雙向收送、短讀與同埠重新開啟、CRC 錯誤與逾時。Rust 範例在 COM21 等待時，從 SerialLoom 移除測試配對。Rust 在逾時前以退出碼 1 回報 Windows I/O 中止（OS error 995）。重新建立的配對由 Windows 分配 COM7／COM13。
- Verification: `node target/m2-windows-runtime/emulator-test.cjs COM21 <serial_handshake.exe>` PASS，於 Edge／CloudpilotEmu 2.3.0 以 HandEra 330／Palm OS 3.5.2 從 Local／Direct Serial 發起兩次。每次 Rust 都回報 115200 baud 並關閉。重建配對後，`node target/m2-windows-runtime/emulator-test.cjs COM13 <serial_handshake.exe> COM7` PASS，另完成兩次交握。兩組測試的四筆雙向交握封包逐位元組符合原版。SerialLoom 的虛擬埠可設定鮑率，測試涵蓋協商與設定結果。原始紀錄為 `target/m2-windows-runtime/emulator-t2e9ad` 與 `target/m2-windows-runtime/emulator-m6pDlI`。
- Verification: `cargo test` PASS、`cargo build --example serial_handshake` PASS、`cargo fmt --check` PASS。Windows GNU／Rust 1.100.1 通過 5 筆單元測試。
- SerialLoom 解除安裝退出碼為 0。測試配對、應用程式、Helper 和虛擬 USB 控制器已移除。比對 USB 與驅動清單後，發現本次新增的 `oem208.inf` 仍掛在五個原有 USB 3.0 Root Hub。比對原始名稱、安裝前清單與 SHA-256 後，執行 `pnputil /delete-driver oem208.inf /uninstall`。Windows 回報套件已刪除，退出碼 3010，需重新啟動完成。
- Verification: `target/m2-serialloom-evidence/verify-recovery.ps1` PASS。使用者手動重新啟動，Windows 在 2026-12-11 21:45:11（台北時間）開機。以裝置實例 ID 和驅動 INF 比對 6 個 COM、18 個 USB 裝置，皆回到安裝前基線且狀態正常。以已發布／原始 INF、catalog 和 `.sys` 比對 208 個驅動套件，清單一致。SerialLoom、Helper、測試配對與 usbip-win2 套件已移除，Secure Boot 與記憶體完整性設定與基線一致。原始清單置於 `target/m2-serialloom-evidence/`。

## 核准矩陣結果

| 平台 | 模擬器、機型、Palm OS | 結果 |
| --- | --- | --- |
| Debian 13.8 WSL2 | CloudpilotEmu 2.3.0、HandEra 330、3.5.2 | PASS，經同一 PTY 交握、關閉並再次交握。 |
| Windows GNU | CloudpilotEmu 2.3.0、HandEra 330、3.5.2 | PASS，SerialLoom 交握、關閉、斷線後重新交握及主機復原均通過。 |

Windows 與 Debian 的核准模擬器矩陣均通過，Windows 安裝補充計畫的復原核對已通過。使用者於 2026-12-11 驗收 M2，並授權提交 Pull Request。
