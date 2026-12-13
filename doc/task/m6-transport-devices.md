# M6 傳輸與機型驗證紀錄

2026-12-13 使用者核准 [M6 計畫](../milestone/m6-transport-devices.md)，先完成開發及模擬器測試。實機由使用者返家後協作，尚未驗收。起始版本與既有未追蹤項目見計畫。實作範圍為 src/protocol.rs、src/protocol/{dlp,serial,net}.rs、src/bin/pilot-link.rs、README.md 及本紀錄。只在回環測試，模擬器使用副本，逾時或回覆異常即結束工作階段。保留未完成目錄，重試使用新目錄。可切回串列，無需變更防火牆或持久設定。

## Phase 01 共用讀取流程

Status: Complete

- Debian WSL2 的 CloudpilotEmu 2.3.0、Sony T615C 4.1 在回環執行原版 `pilot-xfer -p net:127.0.0.1 -l` 列出 24 庫，`-f MemoDB` 成功。測試對端觀察到交握交易 ff，回覆長度 22、50、8，後續 DLP 交易 0、1。
- 保留 SerialSession API，抽出共用 retrieve 流程。待加入 TCP 與 NET、CLI、模擬器矩陣及實機。
- Verification: `cargo test` PASS（Windows GNU，20 + 11），`git diff --check` PASS。

## Phase 02 TCP／NetSync 與唯讀 CLI

Status: Complete

- 加入明確本機 IPv4 位址的單次 TCP 14238 監聽、NET v1 交握、分框、交易編號、長度限制及逾時。CLI 只讓 list、fetch、backup 使用 net:，列印連入位址，保留 M4 的私密資料與未完成輸出保護。操作與網路限制見 [README](../../README.md#read-ram-databases-over-network-hotsync)。
- Windows GNU 與 Debian 13.8 WSL2（PilotLinkM1）在儲存庫根目錄使用 Rust 1.100.1。Linux 使用獨立 target。精簡 Linux 工具鏈沒有 Clippy，改用本機同版本完整工具鏈執行。
- Verification: `cargo test protocol::net` PASS（4），`cargo test network_requires` PASS（1），`cargo test` PASS（24 + 12），`cargo build --verbose` PASS，`cargo test --verbose` PASS（36），`cargo clippy --all-targets` PASS（兩平台均有警告）。Windows 另執行 `rustfmt --edition 2024 --check --config skip_children=true src/protocol.rs src/protocol/dlp.rs src/protocol/net.rs src/protocol/serial.rs src/bin/pilot-link.rs` PASS。
- 單元測試涵蓋分段、合併、keepalive、交易回捲、錯配、超長、截斷、閒置及重綁。錯配測試最初夾帶未讀資料，Windows 在對端讀取時回報 10054。只傳錯誤標頭後，確認不等待內容即中止，且不再送清理指令。未放寬產品檢查。
- 兩平台經 CLI 驗證萬用位址、安裝與 baud 組合退出 2。連接埠占用、等待逾時及喚醒資料中斷退出 1。中斷的 backup 留下 .incomplete，下一次可重綁。全部只用回環和一次性輸出目錄。

## Phase 03 模擬器互通與回歸

Status: Complete

2026-12-13 依 [模擬器指南](../../tools/palm-os/README.md) 使用副本。各網路列均用本平台編譯的 `pilot-link`，分次執行 `list`、`fetch --name NetworkDB --output <新目錄>`、`backup --output <另一新目錄>` 與重連列舉，均附加 `--port net:127.0.0.1`。每次由模擬器發起，核對退出碼 0、HotSync 結束、清單與輸出檔。各格均取得 DLP 1.2。下表數字依序為 RAM 庫總數、備份數、略過數。

| 主機 | 模擬器、機型及 Palm OS | 路徑 | 結果 |
|---|---|---|---|
| Windows GNU | CloudpilotEmu 2.3.0，Sony CLIÉ T615C 4.1 | Edge、Windows proxy | PASS 24／22／2 |
| Debian WSL2 | CloudpilotEmu 2.3.0，Sony CLIÉ T615C 4.1 | Chromium、Linux proxy | PASS 24／22／2 |
| Windows GNU | Palm OS Simulator，Tungsten T 5.0 | Windows NetLib | PASS 46／13／33 |
| Debian WSL2 | Palm OS Simulator，Tungsten T 5.0 | Wine 32 位元 NetLib | PASS 46／13／33 |
| Windows GNU | CloudpilotEmu 2.3.0，HandEra 330 3.5.2 | SerialLoom COM7 ↔ COM13 | PASS 14／12／2 |
| Debian WSL2 | CloudpilotEmu 2.3.0，HandEra 330 3.5.2 | Linux PTY | PASS 14／12／2 |

- Verification: `pilot-link list --port net:127.0.0.1` PASS。原版 Linux `pilot-xfer -p net:127.0.0.1 -l` PASS，兩機名單和數量均相符。Rust 重連與跨平台清單的名稱、type、creator 一致。串列列使用 M4 合成快照，fetch M4Records，Windows 另讀資源庫。兩平台 backup、單庫讀取與重連列舉皆通過。
- 依 PDB／PRC 目錄逐筆核對記錄識別資訊或資源鍵及內容 SHA-256。NetworkDB 的 8 筆記錄在單庫擷取與備份一致。原版 -f 抽核 Sony 的 MemoDB、Glass（30 個資源）及 Tungsten T 的 MemoDB、NetworkDB、Graffiti ShortCuts（2 個資源）。MemoDB 本身沒有記錄，另用 NetworkDB 驗證非空內容。
- Sony 同快照兩平台 22 庫一致。Tungsten T 兩個獨立初始化副本有 5 庫不同（PhoneRegistryDB、psysLaunchDB、Queries、Saved Preferences、System MIDI Sounds）。假設差異來自副本，則同一副本換主機應一致。各副本重讀 13 庫均穩定，再讓 Windows PalmSim 經 WSL 回環轉送給 Linux CLI，與 Windows CLI 的 13 庫逐項一致。未假設兩次初始化會產生相同內容。
- 測試期間曾遇代理埠不符、自動點擊未送達、模擬器休眠、測試日誌與輸出同名及 WSL／Windows 切換時埠占用。修正測試環境、喚醒及分開端點重跑，最終逐格通過。代理與測試程序已關閉。未提交快照、備份或封包。

## 待完成

- Windows 與 Debian WSL2 的 Palm TX／TH55 各兩組 Wi-Fi 實機皆 UNVERIFIED。使用者返家後先核對實際 OS 與網路路徑，按計畫驗證。未宣告 M6 完整技術驗證或驗收。
- 第一個增量起初因 GPG 簽章逾時延後提交。簽章恢復後已驗證並推送 bfd8799。未變更 Git 簽章設定。待實機驗證及使用者驗收後再建立 PR。
- 規劃提案檢查通過。主工作樹 retrospective 的 OUTSIDE_APPROVAL 僅涉及既有的 .codegraph/.gitignore、AGENTS.md、pilot-link-0.12.5.code-workspace、status.md。四檔在規劃前已存在，最後修改時間早於本輪，未納入 M6。保留原始結果，另在基準的隔離副本核對八個交付檔，嚴格檢查通過。
