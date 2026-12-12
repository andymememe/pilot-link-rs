# M3 跨平台唯讀 HotSync

規劃分支為 `codex/m3-read-only-hotsync`，基準為 M2 合併後的 `master`（`396baabb1a1125270e6595fb16e9fae9a6a52d80`）。起始時暫存區與已追蹤檔案無差異，既有未追蹤檔案為 `.codegraph/.gitignore`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md`。本輪規劃只新增 `doc/milestone/m3-read-only-hotsync.md`。

## 目標與範圍

沿用 [M2 Direct Serial 交握](../task/m2-hotsync-handshake.md)，讓 Windows 和 Linux 使用同一個 Rust CLI，從 Palm 的 Local／Direct Serial 發起 HotSync、讀取系統資訊、列出第 0 張卡的 RAM 資料庫，再完成同步並關閉串列埠。入口為 `cargo run --bin pilot-link -- list --port <COM 或 tty> [--timeout-secs <秒數>] [--max-baud <鮑率>]`。CLI 顯示 ROM 版本、裝置回傳的 DLP 版本（若有），以及資料庫名稱、type 和 creator。成功時回傳退出碼 0，失敗時向 stderr 回報失敗階段並回傳非零退出碼。

以本機 pilot-link 0.12.5 的 `libpisock/{dlp,padp,socket}.c`、相關標頭、`src/pilot-xfer.c` 及 [既有 HotSync 導讀](../pilot-link-0.12.5-hotsync.md)作為相容性依據。Rust 保留 `ReadSysInfo`、`OpenConduit`、`ReadDBList`、`EndOfSync` 所需的命令，省略原版 `-l` 的 `AddSyncLogEntry`。Palm OS 對正常同步結束自行更新的狀態允許變動。資料庫內容、使用者資料與裝置設定均不由 Rust 寫入。ROM 資料庫列舉、檔案擷取與備份、安裝和同步資料異動、其他傳輸、C ABI、完整 `pilot-xfer` CLI 相容性留待後續。

## 核准關卡

- 使用者於 2026-12-12 選定收藏中的 HandEra 330 搭配實體串列埠，供 Windows 與 Linux 的 Direct Serial HotSync 驗證。使用者以 Palm 原廠 HotSync Manager 在 Windows 測試一次後，將實機端點修正為 `COM8`。診斷從實機讀得 Palm OS 3.5.3，並在 9600 baud 完成同步。使用者於同日核准將實機矩陣修訂為 3.5.3、加入 `--max-baud 9600` 並擴充實作路徑以包含 CMP。尚未實測的組合維持 `UNVERIFIED`。
- 核准的實作路徑為 `src/protocol/serial.rs`、`src/protocol/padp.rs`、`src/protocol/dlp.rs`、`src/protocol/cmp.rs`、`src/bin/pilot-link.rs`、`README.md` 和 `doc/task/m3-read-only-hotsync.md`。協定回歸測試放在對應 Rust 模組。保留 `SerialSession::accept`、`baud_rate`、`close` 及 M2 範例的既有呼叫方式和預設鮑率協商上限。若查證後需要調整其他路徑或增加相依套件，先確認必要性並補核准。
- 使用者選定 SerialLoom 提供 Windows 模擬器的雙向虛擬 COM 配對，以 M2 測過的 v0.5.0 x64 為基準。等使用者回家後自行安裝，驗證後保留 SerialLoom 和配對供後續測試。M3 Windows 模擬器在安裝後完成整套唯讀 HotSync 前維持 `UNVERIFIED`。若後續由代理執行涉及驅動的主機變更，依 `high-risk-development` 與 `verification-gate` 辦理，並記錄安裝前後的裝置、服務及驅動差異。
- 使用者核准以 Debian WSL2 的 CloudpilotEmu 做日常回歸，並以 Debian WSL2 的 Linux CLI 經 PTY 橋接至 Windows `COM8` 做實機驗證。Linux 驗收以 Linux 建置能完整執行 HotSync 為準，原生 Linux 驅動直接控制實體串列埠屬於獨立的硬體相容性測試。使用者也核准保留原版長格式 PADP 的失敗結果，再僅轉換原版要求的 PADP 標頭，對照同一實機上的資料。

## 核准後的執行順序

1. 先沿用既有串列橋接，在隔離的 HandEra 330 工作階段使用原版 `pilot-xfer -p serial:<端點> -l` 採集同一基線資料的列舉輸出與 DLP 封包。從 `ReadSysInfo` 回應或原版除錯輸出擷取供比對的系統欄位。確認 `ReadDBList` 正常結尾條件與使用者取消的回應，並以原版 `padp.c` 和封包確認交握切換至資料階段時的交易編號、ACK 和分段行為。僅保存可公開的測試資料與必要欄位。
2. 延伸 M2 串列工作階段，使交握後可沿用同一連線及訊框讀取狀態。從既有 PADP 邏輯延伸 DLP 所需的交易、分段、重組、重送與逾時，保留 CMP 交握行為。DLP 回應須校驗命令、參數數量和長度，並區分 Palm 狀態與傳輸錯誤。列舉依裝置回覆的索引續讀，拒絕未前進的索引，並區分正常列舉結尾、空清單與中途失敗。
3. 讓 CLI 透過函式庫串起整個工作階段。以 `EndOfSync` 成功回應作為成功條件，再關閉端點。失敗時保留原始錯誤，依對端狀態在有限時間內結束工作階段或直接釋放端點。以 README 記錄啟動方式、輸出和退出狀態。
4. 每個可驗證的增量依下列計畫執行檢查，將交付版本、命令、結果及阻礙記到 `doc/task/m3-read-only-hotsync.md`，再連同該增量提交及推送。以最終版本完成 Windows／Linux 驗證並提交證據供使用者驗收。

## 驗收條件

- 在 Windows 直接開啟 `COM8`，在 Debian WSL2 用 Linux 建置經 PTY 橋接同一個 `COM8`，分別從 Direct Serial 實機發起同步。兩平台皆可取得系統資訊、完整列出第 0 張卡的 RAM 資料庫，並讓 Palm 顯示同步完成。CLI 只在收到成功的 `EndOfSync` 回應後回報成功，結束後可以用同一端點再次完成同步。
- 使用同一機型、Palm OS 及資料基線比對 pilot-link 0.12.5。Rust 的 ROM／DLP 資訊符合原版所讀得的欄位，資料庫名稱與數量符合 `pilot-xfer -l`，展示的 type 和 creator 與原版回應資料一致。核對握手後的命令紀錄，確認 Rust 僅送出核准範圍內的 DLP 命令。
- 裝置取消、逾時、斷線或無效回應可辨識為失敗。CLI 回傳非零退出碼並釋放端點，後續正常 HotSync 可完成。途中停止的列舉不回報成功。

## 驗證計畫

| 層級 | 檢查及應保存的證據 |
| --- | --- |
| 單元與回歸 | 以合法來源或合成封包核對 DLP 命令和回應。覆蓋系統資訊的基本／延伸回應、列舉正常結尾、空清單、跨頁、錯誤狀態及截斷欄位。驗證 PADP 交易對應、短讀與分段重組、重複封包、缺失 ACK、重送上限，並保留 M2 回歸案例。 |
| 整合 | 透過正式 CLI 和虛擬串列端點驗證完整列舉、多段回應、正常結束與重連。在可重現的測試中注入無效回應、逾時及斷線，另由 Palm UI 驗證取消。記錄退出碼、stderr 和端點能否重開。 |
| 雙平台建置 | 從儲存庫根目錄在 Windows GNU 與 Debian Linux 各執行 `cargo test`、`cargo build --verbose`、`cargo build --example serial_handshake` 與 `cargo fmt --check`。記錄 OS、Rust 工具鏈、提交版本和結果，並核對 PR 的 Ubuntu CI。 |
| 模擬器與實機 | 逐列執行下方矩陣。使用可重設的模擬器工作階段或備妥還原方式的實機測試資料。記錄主機、裝置／模擬器、Palm OS、串列端點、CLI 輸出、Palm 完成畫面、DLP 命令紀錄與原版比對結果。 |
| Harness 與驗收 | 規劃、實作結束時各核對核准路徑、Git 差異與紀錄，執行 `harness-validator`。各必要組合分別記載結果，缺少的證據標為 `UNVERIFIED`。技術驗證完成後由使用者驗收。 |

| 主機環境 | Palm 環境 | 機型 | Palm OS | 必測流程 |
| --- | --- | --- | --- | --- |
| Windows GNU | CloudpilotEmu 2.3.0 | HandEra 330 | 3.5.2 | Local／Direct Serial 經 SerialLoom 虛擬 COM 配對讀取系統資訊、完整列舉、結束及重連。待使用者回家安裝。 |
| Debian Linux（WSL2） | CloudpilotEmu 2.3.0 | HandEra 330 | 3.5.2 | 日常回歸。Local／Direct Serial 經 Linux PTY 讀取系統資訊、完整列舉、結束及重連。 |
| Windows GNU | 實機，RS-232 接 `COM8` | HandEra 330 | 3.5.3 | 同一 CLI 以 `--max-baud 9600` 完整執行唯讀 HotSync 並與原版對照。 |
| Debian Linux（WSL2） | 實機，Linux PTY 暫時橋接至實體 RS-232 `COM8` | HandEra 330 | 3.5.3 | 同一 CLI 以 `--max-baud 9600` 完整執行唯讀 HotSync 並與原版對照。 |

模擬器矩陣沿用 M2 已有雙向 Direct Serial 證據的機型與 OS。M1 的 Sony CLIÉ T615C 和 Tungsten T 基線使用 NetSync，該傳輸留待後續里程碑。
