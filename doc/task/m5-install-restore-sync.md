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

## 03 建立、寫入與逐庫讀回

- 原版 libpisock 的 dlp_CreateDB、WriteAppBlock、WriteSortBlock、WriteRecord、WriteResource 及 PADP MTU 為線路格式依據。未採用 pi-file.c 的刪庫步驟。Windows `cargo test` 通過 17 項函式庫及 4 項 CLI，含分段重組、資訊區塊、長參數及寫入逾時不再發出命令。
- Debian 13.8 WSL2，CloudpilotEmu 2.3.0／HandEra 330／Palm OS 3.5.2。以 M4 隔離快照 SHA-256 `69b9e4ae929220e208293916c0f879e98d0f2b2ffd60f5ad4b92e4c3609bbede` 重載兩次，確認皆為 14 庫、DLP 1.2。執行 `python3 target/m5/run.py duplicate`，在 PTY 副本以原版直接建立同名 M4Records，回傳 -301、Palm 9，重連讀回舊庫逐位元組相同。
- `python3 target/m5/run.py single` 初次單檔均通過，後續 backup 在 MemoDB 失敗。原始 ReadDBList 的備份日期為 00 00 00 00 00 00 05 43。原版 dlp_ptohdate 以年份 0 表示無日期。修正前副本 `cargo test --offline --manifest-path target/m5/before/Cargo.toml --target-dir target/m5/red zero_year_means` 在該輸入回傳 InvalidData，修正後 `cargo test zero_year_means` 通過。重跑同一流程成功，備份 14 庫略過 2 庫。
- `python3 target/m5/check.py /tmp/pilot-link-m5.ifwhwux5` 在備份完成後通過。M4 匯出樣本僅將名稱改為 M5，PDB SHA-256 `65179fde43ff650a7e6321c20255ee868298cd5ed1462ef09ef4c4a5799aa33e`，PRC `4419ecc4d1d88142b3e6d37b3869efd572477418fe61b4321aa0d4b9e90e0f4a`。獨立解析比對 fetch 和 backup，只有建立時間、修改時間及修改序號不同。待批次、故障與 Windows 矩陣。
