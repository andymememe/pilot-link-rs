# M6 傳輸與機型驗證紀錄

2026-12-13 使用者核准 [M6 計畫](../milestone/m6-transport-devices.md)，先完成開發及模擬器測試。實機由使用者返家後協作，尚未驗收。起始版本與既有未追蹤項目見計畫。實作範圍為 src/protocol.rs、src/protocol/{dlp,serial,net}.rs、src/bin/pilot-link.rs、README.md 及本紀錄。只在回環測試，模擬器使用副本，逾時或回覆異常即結束工作階段。保留未完成目錄，重試使用新目錄。可切回串列，無需變更防火牆或持久設定。

## Phase 01 共用讀取流程

Status: Complete

- Debian WSL2 的 CloudpilotEmu 2.3.0、Sony T615C 4.1 在回環執行原版 `pilot-xfer -p net:127.0.0.1 -l` 列出 24 庫，`-f MemoDB` 成功。測試對端觀察到交握交易 ff，回覆長度 22、50、8，後續 DLP 交易 0、1。
- 保留 SerialSession API，抽出共用 retrieve 流程。待加入 TCP 與 NET、CLI、模擬器矩陣及實機。
- Verification: `cargo test` PASS（Windows GNU，20 + 11），`git diff --check` PASS。
