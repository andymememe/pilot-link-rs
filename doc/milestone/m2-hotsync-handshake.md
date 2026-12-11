# M2 首條可握手的連線

規劃分支為 `codex/m2-hotsync-handshake`，起點為 `cd667968f7adfc7a1c8d56a1e8ba952eb5b1aa88`（M1.1 合併後的 `master`）。規劃開始時暫存區與已追蹤檔案無差異。既有未追蹤項目為 `.codegraph/.gitignore`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace` 及 `status.md`。

## 目標與範圍

首條路徑提案為 Direct Serial。桌面端的 Rust 函式庫在 Windows COM 或 Linux tty 等待 Palm 發起 HotSync，透過 SLP、PADP、CMP 完成交握，並由呼叫端關閉傳輸。交付可從命令列執行的 Cargo 範例，用來等待、顯示交握結果及關閉連線。DLP 系統資訊、資料庫列舉與 EndOfSync 留待 M3。實機、USB、NetSync、Bluetooth、裝置資料寫入及 C ABI 留待對應的後續里程碑。

沿用 [M1 模擬器基線](../task/m1-palm-os-emulator.md)、[M1.1 Rust 架構紀錄](../task/m1.1-codegraph-architecture.md)及 [pilot-link 0.12.5 交握導讀](../pilot-link-0.12.5-hotsync.md)。M1 已在兩個平台取得 HandEra 330 的 SLP 輸出。既有測試頁尚未把主機的回覆送回掌上端，因此雙向串列橋接是首項可行性驗證。Sony CLIÉ T615C 與 Tungsten T 的 M1 證據來自 NetSync，兩者列在既有基線，M2 的支援矩陣以 HandEra 330 Direct Serial 為限。

## 核准關卡

- 本次規劃文件為 `doc/milestone/m2-hotsync-handshake.md`。請先確認 M2 的 Direct Serial 路徑、支援矩陣及下列實作範圍，再授權開始實作。
- 提請核准的實作路徑為 `Cargo.toml`、`src/protocol.rs`、`src/protocol/serial.rs`、`src/protocol/slp.rs`、`src/protocol/padp.rs`、`src/protocol/cmp.rs`、`examples/serial_handshake.rs`、`tools/palm-os/serial.html`、`tools/palm-os/serial-bridge.py`、`tools/palm-os/README.md` 及 `doc/task/m2-hotsync-handshake.md`。可行性驗證先確定必要工具，再使用其中所需檔案。單元與回歸測試放在各協定模組內。
- 若任一平台無法建立雙向串列路徑，先記錄限制及可重做的證據。更換傳輸方式、機型或必測平台、修改現有公開型別或簽章，以及增加核准範圍外的路徑，均需先修訂計畫並取得核准。

## 核准後的執行順序

1. 在 Windows 與 Linux 上以隔離的模擬器工作階段，把 HandEra 330 虛擬串列埠的收送接到主機的成對虛擬串列端點。確認掌上端送出的位元組可由主機讀取，主機送出的測試資料可送入模擬器串列介面。記錄 ROM 雜湊、模擬器版本、橋接方式以及 COM／tty 設定。若 Linux 使用 WSL，驗證端點與 Rust 程式皆在該 Linux 環境。以本機 pilot-link 0.12.5 的 `serial.c`、`slp.c`、`padp.c`、`cmp.c` 及對應標頭建立預期訊息順序與錯誤行為。在可執行原版的同一串列路徑採集 CMP 參考交握，至少取得一份雙向原版紀錄。
2. 在既有 SLP、PADP、CMP 模組實作交握需要的收送與狀態。SLP 處理串流短讀、標頭校驗及 CRC。PADP 處理交握所需的交易、分段與重組、ACK 和有限重試。CMP 處理 Palm 喚醒、版本、Init 或不相容回應及速率協商。利用第一階段的原版紀錄確認欄位與狀態轉換，保留既有公開介面與既有回歸案例。
3. 由新增的串列連線入口持有主機端點與交握狀態，接上 COM／tty 收送、逾時、速率設定及關閉。測試範例經由同一函式庫入口執行。交握成功、失敗、逾時或對端斷線後皆應釋放該次連線的資源，並可用同一端點開始下一次交握。以實測確認速率切換及其時機。若需要一項串列埠相依套件，先確認現有工具鏈、Windows／Linux 建置依賴及授權。
4. 執行下列驗證。每個可獨立驗證的增量將指令、交付版本、結果及剩餘工作記入 `doc/task/m2-hotsync-handshake.md`，並依專案流程提交、推送。完成後提交成果與證據供使用者驗收。

## 驗收條件

- 從 Windows 與 Linux 分別執行同一個 Rust 範例，並在 HandEra 330 的 HotSync 選擇 Local／Direct Serial 後發起連線。雙向紀錄可確認 Palm 的 CMP 喚醒、主機 Init、PADP 確認及適用的速率切換，與 pilot-link 0.12.5 的參考行為一致。主機應用程式回報交握成功。
- 主機關閉傳輸後可重新開啟同一端點並完成第二次交握。結果代表傳輸已建立並關閉。Palm 的完整 HotSync 成功畫面屬於後續 DLP 驗收。
- 短讀可重組為有效交握，校驗失敗的封包不會觸發交握成功。逾時及斷線有可重做且可辨識的失敗結果，並能在下一次有效連線恢復。

## 驗證計畫

| 層級 | 檢查及應保存的證據 |
| --- | --- |
| 單元與回歸 | 以合法來源的原版封包或合成資料比對 SLP 欄位、校驗、CRC、短讀與無效長度。涵蓋 PADP 分段、ACK、重試上限與 CMP 版本及速率分支。保留 M1.1 既有回歸案例。 |
| 整合 | 經正式入口及實際虛擬串列端點重現成功、短讀、錯誤校驗、逾時、斷線和重連。記錄輸入、預期及觀察結果，並確認失敗後未殘留已開啟端點。 |
| 雙平台建置 | 從儲存庫根目錄在 Windows 與 Linux 各執行 `cargo test`、`cargo build --verbose`、`cargo build --example serial_handshake`，另執行 `cargo fmt --check`。記錄作業系統、工具鏈、版本與結果，核對相關 CI。 |
| 模擬器驗證 | 逐列從 Palm UI 啟動 HotSync，記錄原版參考、Rust 執行指令、兩個方向的交握、關閉和第二次交握結果。只使用可重設的工作階段。 |
| 規劃與交付 | 核對計畫、核准路徑、Git 差異與進度紀錄，執行 `harness-validator`。必要結果缺少時，在進度紀錄標為 `UNVERIFIED`。技術驗證完成後由使用者驗收。 |

| 主機環境 | 模擬器 | 機型 | Palm OS | 必測流程 |
| --- | --- | --- | --- | --- |
| Windows GNU | CloudpilotEmu 嵌入版 | HandEra 330 | 3.5.2 | Local／Direct Serial 經虛擬 COM 完成交握、關閉及再次交握。 |
| Debian Linux（沿用 M1 的 WSL 環境） | CloudpilotEmu 嵌入版 | HandEra 330 | 3.5.2 | Local／Direct Serial 經 Linux tty／PTY 完成交握、關閉及再次交握。 |

## Windows 虛擬 COM 驅動安裝補充計畫

依使用者 2026-12-11 的指示，Windows 測試改用 **SerialLoom v0.5.0 x64（MIT）**。使用者回到主機旁後已指示恢復安裝與測試。目標為 Windows 11 Pro x64（26H2，build 26300.10075），沿用上表的 HandEra 330 驗收條件。先前 VSPE 提權取消與兩平台的實際結果見 [M2 進度紀錄](../task/m2-hotsync-handshake.md)。[SerialLoom v0.5.0 發行頁](https://github.com/RahulP5/SerialLoom/releases/tag/v0.5.0)

本次規劃基準為 `aca4c46817f229ad3d99a34add42ad3b6263633d`，開始時只有本計畫開頭列出的四項既有未追蹤檔案。

### 安裝來源及簽章

- 使用官方 GitHub Release 的 `SerialLoom_0.5.0_x64-setup.exe`。GitHub Release API 列出的 SHA-256 為 `db061f1060c5f0cc469dd7e6f4749c40093f6fd3153c132f0eade6cf0349d545`。恢復後，先比對實際下載檔案的雜湊，並記錄安裝程式的 Authenticode 狀態。發布者說明安裝程式尚未簽署，SmartScreen 可能提示，安裝仍需要 Windows 管理員權限。 [發行檔案及雜湊](https://api.github.com/repos/RahulP5/SerialLoom/releases/tags/v0.5.0) · [官方安裝說明](https://www.serialloom.com/download/)
- 採用預設的虛擬 USB 路徑，使用 Microsoft 簽署的 `usbip-win2` 虛擬 USB 控制器及 Windows 內建 `usbser.sys`。安裝前核對控制器套件來源及核心簽章，安裝後比對 Windows 實際載入的裝置及驅動。依原有設定保留 Secure Boot、記憶體完整性與核心驅動簽章政策。 [SerialLoom 虛擬 USB 文件](https://github.com/RahulP5/SerialLoom/blob/v0.5.0/docs/USB_PORTS.md) · [Microsoft SignTool 文件](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/signtool)

### 恢復後的安裝、驗證與復原

1. **記錄安裝前基線。** 確認主機與系統復原方式，記錄現有 COM、SerialLoom／USB/IP 元件、服務與安全設定。確認兩個未使用的 COM 埠號。若主機已安裝 USB/IP 控制器，記錄既有版本、裝置及用途，以便復原時辨識。
2. **安裝並核對驅動。** 在使用者可處理桌面提示時啟動已核對的安裝程式，經 Windows UAC 安裝，記錄提示、安裝結果與新增的 SerialLoom Helper 服務。使用裝置管理員及 `pnputil` 核對控制器已啟動且實際驅動簽章符合預檢。遇到雜湊或核心簽章不符、權限不足、須重新啟動或原有裝置異常時先停止並保留紀錄。 [SerialLoom 安裝指南](https://www.serialloom.com/docs/)
3. **驗證一組配對。** 在 SerialLoom 工具列按 **Virtual pair**，選兩個未佔用的埠（例如 COM20／COM21）。先用合成位元組驗證雙向收送與重新開啟。用隔離的 Python 環境與 `serial-bridge.py` 接一端，Rust 範例接另一端。從 CloudpilotEmu 2.3.0／HandEra 330／Palm OS 3.5.2 的 Local／Direct Serial 發起兩次，記錄 CMP Wake、Init、PADP ACK、115200 baud、關閉與重連。經同一配對驗證短讀、損毀封包與逾時。移除本次配對重現斷線，再建立配對驗證可重新交握。 [Virtual pair 操作](https://www.serialloom.com/docs/#virtual-null-modem-pair)
4. **復原並核對。** 關閉模擬器、橋接與 Rust 範例，刪除本次配對。從 Windows 的已安裝應用程式解除安裝本次新增的 SerialLoom。依安裝前基線保留原有 USB/IP 控制器及相依裝置，確認卸載涵蓋的元件後再執行。比對安裝前後的 COM、服務、驅動與安全設定，確認既有串列裝置仍可使用。 [官方解除安裝說明](https://www.serialloom.com/download/)

Windows 的必要證據包括實際載入的驅動、雙向配對、模擬器交握、失敗重現與復原核對。結果寫入 M2 同名進度文件。

SerialLoom 的虛擬埠接受並回報鮑率設定，資料以虛擬 USB 可用速度傳輸。因此本輪以 CMP 交握紀錄與 Windows 端的鮑率設定驗證 115200 baud。無輸入逾時及短讀需透過 Rust 範例的實際 COM 入口重現，因為 `usbser.sys` 的字元間逾時行為有所不同。復原時從系統匣完全結束 SerialLoom，再核對虛擬埠是否移除。 [v0.5.0 虛擬埠行為與限制](https://github.com/RahulP5/SerialLoom/blob/v0.5.0/docs/USB_PORTS.md)
