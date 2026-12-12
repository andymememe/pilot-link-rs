# M5 安裝與還原進度

2026-12-12 使用者核准[計畫](../milestone/m5-install-restore-sync.md)並授權開始實作。基準 `5f006f3598347b7a131fb0ee66dc3c44bf202d0b`。起始未追蹤項目為 .codegraph/.gitignore、AGENTS.md、pilot-link-0.12.5.code-workspace、status.md 和已核准計畫。保留本機狀態文件與設定。規劃提案檢查涵蓋計畫與 status.md，無發現。

預定變更為上述計畫、本紀錄、src/palm_file.rs、src/bin/pilot-link.rs、src/protocol/dlp.rs、README.md。長寫入需要在 src/protocol/padp.rs 補齊同一命令的分段傳送。驗證暫存檔僅放在忽略的 target 或隔離暫存區。

## 01 檔案解析

- Windows GNU Rust 1.100.1，`cargo test palm_file` 通過 2 項。M4 編碼往返與獨立構造的單一索引覆蓋 PDB／PRC、空庫、資訊區塊、時間、截斷、偏移、重複識別碼及項目大小。
- 待完成預檢、協定寫入、故障測試與雙平台驗證。尚未連線或寫入裝置。

## 02 唯讀預檢

- Windows GNU `cargo test` 通過 15 項函式庫及 4 項 CLI 測試。含不完整目錄、重複名稱、末檔損壞、檔頭名稱與模擬清單衝突。尚未啟用套用。
- 以 M4 合成樣本的 DATA、M4aa、TEST 及 M5aa 作為測試白名單。限制 Palm OS 3.5.2／DLP 1.2。經典 PADP 單一命令上限含標頭，超出可寫長度時在預檢拒絕。
- 第一筆簽章因本機 GPG agent 不可用而失敗，啟動既有代理後成功簽署與推送 26de87f。待驗證模擬器名稱競爭及寫入。
