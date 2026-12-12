# M4 資料庫擷取與備份紀錄

使用者於 2026-12-12 核准 [M4 計畫](../milestone/m4-database-backup.md) 全文（471ea99）。實作基準為該提交，核准路徑同計畫核准關卡。起始未追蹤項目同計畫，另以 target 與 WSL 暫存目錄存放隔離測試產物。僅使用模擬器，不讀實機。

## Phase 01 原版基線

Status: Complete

- Verification: `pilot-xfer -p serial:/dev/pts/1 -l` PASS。PilotLinkM1 Debian 13.8 WSL2，CloudpilotEmu 2.3.0，HandEra 330／Palm OS 3.5.2。以 M3 ROM 的獨立開機副本安裝合成的 M4Records 和 M4Resources，列出 14 庫。三次原版操作均從相同 ROM 與合成資料重新初始化，系統動態資料仍需在最終比對時核實。
- Verification: `pilot-xfer -p serial:/dev/pts/1 -b backup` PASS。原版 0.12.5 略過 ConnectionDB（modm）與 Unsaved Preferences，輸出 12 庫。採用實測與原版明列的特殊 creator 清單，原版 palm_creator 中的區域 union 未初始化，不以全小寫為由排除實測已備份的 memo、addr 等。
- Verification: `pilot-xfer -p serial:/dev/pts/1 -f M4Records M4Resources` PASS。Verification: `pilot-file -l backup/M4*` PASS。各含 5 與 2560 位元組兩項，PDB UID 5000、5001，類別 0、1，AppInfo 12 位元組。PRC TEST 11、12。原版列舉、批次、單庫紀錄依序在 WSL /tmp/pilot-link-m4.g4q_fxzv、/tmp/pilot-link-m4.paiv2hs0、/tmp/pilot-link-m4.9olyru9w。
- 待完成唯讀 DLP、檔案輸出、CLI、保全與雙平台驗證。驗收尚未進行。

## Phase 02 唯讀 DLP

Status: Complete

- Verification: `cargo test --lib protocol::dlp` PASS。Windows GNU 4 項通過，涵蓋 M3 列舉與 EndOfSync、零長項目、錯誤索引、截短及多段資訊區塊。保留 list 入口，逐庫交付，單庫內容上限 64 MiB。仍待檔案輸出與實際串列驗證。

## Phase 03 檔案編碼

Status: Complete

- Verification: `cargo test --lib palm_file` PASS。Windows GNU 驗證空庫、記錄及資源索引的獨立預期位元組、資訊區塊、日期與偏移溢位。待 CLI 串接及原版互讀。
