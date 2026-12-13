# M6 擴充傳輸與機型

2026-12-13 使用者核准先開發與測試模擬器，實機待使用者返家後驗證。分支 `milestone/m6-transport-devices`，基準 `216fbcfcbac28608de73dedfce46785ecbbf246e`。開始時已有未追蹤的 `.codegraph/`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md`。規劃只新增 `doc/milestone/m6-transport-devices.md`。

## 核准關卡

首批在 Windows 與 Linux 支援 TCP／NetSync 唯讀 HotSync。依 [M1 紀錄](../task/m1-palm-os-emulator.md)，兩款模擬器已有 Network HotSync 對照環境，可先分辨傳輸、DLP 相容性與平台設定問題。後續 M6.1 USB、M6.2 Bluetooth 另案規劃。

已核准 TX 與 TH55 使用隔離 Wi-Fi，實際 OS、網路接入與 WSL 路由待實機確認。若需 UDP 探索或更動矩陣，先重新確認範圍。新增網路監聽涉及安全邊界，實作前依高風險流程檢查暴露範圍與驗證要求。驗收後才提 PR。

## 目標與範圍

使用者指定主機位址，從 Palm 發起 Network HotSync，在一次連線中執行一個既有命令。沿用 M2 的逾時與關閉語意、M3 的 RAM 清單和 M4 的單庫擷取及備份規則。保留原有 Direct Serial 命令與公開 API。

- 提議 `pilot-link list --port net:127.0.0.1`，`fetch` 和 `backup` 沿用原參數。只接受明確的本機 IPv4 單播或回環位址，TCP 14238，單次接收一台裝置。拒絕萬用位址、空位址及網路模式的 `--max-baud`，不自動切換傳輸。
- 模擬器使用回環。實機限隔離測試網路，手動指定 Primary PC 位址，限制來源並確認連入對端。先確認該機型是否需要 UDP 探索，若需要則在核准前補列協定及防火牆範圍。禁止自動開放防火牆。文件說明明文傳輸、私密記錄、輸出目錄保護與解除設定方式。
- 網路模式排除 install、restore、sync、常駐服務、並行裝置及與本批無關的 SYS 協定。實機只讀取已授權的資料，不把 ROM、原始封包、個資或備份內容提交到 Git。

## 驗收條件

1. 每個核准的網路組合均可依操作文件連線、列出 card 0 RAM 清單、正常結束，再由 Palm 重新發起同步。相同快照或穩定實機的名稱、數量與原版 pilot-xfer 0.12.5 一致，另核對類型及 creator。
2. 每個網路組合都能擷取指定測試庫及備份允許的 RAM 集合。以相同資料狀態核對 M4 排除項目、庫名、記錄 ID 或資源鍵及內容摘要。測試集合涵蓋 PDB 和 PRC。讀取後原庫內容維持一致。
3. 無效組合在監聽前拒絕。逾時、錯誤封包或中斷不回報成功，使用者可辨識失敗階段及未完成輸出，釋放連接埠後能重試。原有串列流程仍可使用。
4. 文件列出各平台已驗證的模擬器與實機、連接埠、權限、網路路徑、限制及排錯步驟。每個承諾組合均有實機證據，模擬器、原版工具與橋接測試各自標示。

## 實作順序

1. 依 [M1 操作指南](../../tools/palm-os/README.md) 重現原版清單及擷取，對照 inet.c 與 net.c，確認喚醒、交握、交易編號、分框及結束順序。用合成資料建立可重播測試。
2. 在 src/protocol/dlp.rs 的 SerialSession::requests 邊界抽出共用唯讀請求流程，保留串列交換及寫入路徑。先證明原有測試與串列操作維持通過。
3. 加入限時 TCP 接收、NET 交握及有長度限制的訊息讀寫。先接通 list 和重連，再接 fetch 與 backup，沿用既有輸出保護。CLI 在開啟任何連線前檢查命令與參數。
4. 按矩陣實測並補 README。每個可驗證增量將版本、指令、結果與缺口記入 `doc/task/m6-transport-devices.md`，與變更一起提交並推送分支。

## 驗證計畫

在儲存庫根目錄分別以 Windows GNU、Debian 13.8 WSL2 執行聚焦測試、`cargo test` 和 `cargo build --verbose`，另依 CI 執行 `cargo test --verbose`。記錄工具鏈、平台與退出碼。用回環測試分段及連續到達的訊息、超長或截斷資料、交易錯配、閒置、連接埠占用、中途斷線與再次綁定。檢查參數錯誤退出 2，傳輸失敗退出 1，成功退出 0。

下表每個主機欄各是一筆獨立結果，全部尚待執行（UNVERIFIED）。網路各格執行條件 1–3，串列各格執行 list、重連、fetch 和 backup 回歸。使用可拋棄模擬器快照，原版與 Rust 輪流使用同一端點。明列執行 Rust 的主機，避免把 WSL 轉送當作 Windows 原生測試。

| 環境 | 機型與 Palm OS | Windows GNU | Debian 13.8 WSL2 |
|---|---|---|---|
| CloudpilotEmu 2.3.0 | Sony CLIÉ T615C，4.1 | Edge 代理至本機 NetSync | Chromium 代理至本機 NetSync |
| Palm OS Simulator | Tungsten T，5.0 | PalmSim，NetLib 回環 | Wine 32 位元 PalmSim，NetLib 回環 |
| 實機 Wi-Fi | Palm TX，預期 5.4.9 | NetSync | NetSync |
| 實機 Wi-Fi | Sony CLIÉ PEG-TH55，預期 5.2.1 | NetSync | NetSync |
| CloudpilotEmu 2.3.0 | HandEra 330，3.5.2 | SerialLoom COM7 ↔ COM13 | Linux PTY |

逐格記錄模擬器版本或實機、OS、主機、路徑、對照結果、重連及檔案核對結果。M3 的 HandEra 330／3.5.3 實機證據僅涵蓋串列。缺少任何核准組合即標記 UNVERIFIED，不宣告完整技術驗證。完成後另核對文件可重現性及實機證據，交使用者驗收。
