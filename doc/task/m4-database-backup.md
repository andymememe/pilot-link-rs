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

## Phase 04 CLI 與輸出保全

Status: Complete

- Verification: `cargo test --bin pilot-link` PASS。Windows 3 項通過。Linux 首次以 --output backup 遇到 empty path，對照 ./backup 可到交握。因單一名稱的 parent 是空路徑，現在對應到目前目錄。新測試 relative_directory_uses_current_parent 修正前在 Windows 以同一錯誤失敗，修正後通過。Linux 原入口已成功。
- Verification: `node target/m4-final.cjs COM7 COM13` PASS。Verification: `python3 target/m4/multirun.py /tmp/pilot-link-m4-target/debug/pilot-link backup --port @PORT@ --output backup` PASS。兩平台同快照批次各 12 成功、2 略過，隨後 fetch M4Records、M4Resources 及 list 均退出 0。待完成保全、比對與交付檢查。

## Phase 05 雙平台交付驗證

Status: Complete

實作版本 dbe207d。2026-12-12 在儲存庫根目錄以 Windows GNU、PilotLinkM1 Debian 13.8 WSL2 分別執行下列檢查。兩者使用 Rust 1.100.1。Linux 以獨立的 CARGO_TARGET_DIR=/tmp/pilot-link-m4-target 建置。

- Windows Verification: `cargo build --verbose` PASS。Verification: `cargo test` PASS。Verification: `cargo test --verbose` PASS。13 項函式庫、3 項 CLI、0 項文件測試。
- Linux Verification: `cargo build --verbose` PASS。Verification: `cargo test` PASS。Verification: `cargo test --verbose` PASS。13 項函式庫、3 項 CLI、0 項文件測試。兩平台仍有既有編譯警告。
- Verification: `rustfmt --edition 2024 --check src/protocol/dlp.rs src/bin/pilot-link.rs src/palm_file.rs` PASS。Verification: `git diff --check 471ea99` PASS。

| 主機、端點 | 模擬器、機型、系統 | 同一工作階段依序 backup、fetch 兩庫、list | 既有目錄、第二庫斷線、取消、EndOfSync 失敗、新目錄重試 |
| --- | --- | --- | --- |
| Windows GNU，Edge 158，SerialLoom COM7 ↔ COM13 | CloudpilotEmu 2.3.0，HandEra 330，Palm OS 3.5.2 | PASS，12 庫、PDB、PRC、14 筆，Palm 完成 | PASS |
| Debian 13.8 WSL2，Chromium，Linux PTY | CloudpilotEmu 2.3.0，HandEra 330，Palm OS 3.5.2 | PASS，12 庫、PDB、PRC、14 筆，Palm 完成 | PASS |

### 原版互通與差異

- 獨立開機的系統庫 UID 有差異，最終以安裝兩個樣本後、啟動 HotSync 前的同一份隔離快照重測，SHA-256 為 69b9e4ae929220e208293916c0f879e98d0f2b2ffd60f5ad4b92e4c3609bbede。用原版 pilot-xfer 的 -b 與 -f 分別取得 /tmp/pilot-link-m4._coxmjft 和 /tmp/pilot-link-m4.ayizcub2 基準。未提交快照或轉儲。
- Verification: `python3 target/m4/check.py target/m4-win-uk5LGP /tmp/pilot-link-m4.tkvl556t` PASS。原版 pilot-file -d 讀取 28 份輸出。獨立解析器核對集合、名稱、旗標、版本、修改序號、type、creator、項目數、順序、UID／屬性／類別或資源類型／ID、資訊區塊及逐項 SHA-256。合成庫亦與原始樣本比對。兩平台與原版皆略過 ConnectionDB 和 Unsaved Preferences。
- 原版 pi_file_retrieve 未讀 SortInfo。Rust 的 psysLaunchDB 多 78 位元組，兩平台均與各自 ReadSortBlock 回應逐位元組雜湊相符。Rust 依 Palm 本地日曆編碼，原版經主機時區轉換，相差 8 小時或歷史夏令時間的 9 小時，空備份時間 Rust 為 0、原版為 28800。Saved Preferences 修改時間另隨各次啟動 HotSync 的時間改變，內容一致。

### 失敗與復原

- Verification: `python target/m4/preserve.py` PASS。Verification: `wsl -d PilotLinkM1 -- python3 target/m4/preserve.py` PASS。各自保存前次 12 檔相對名稱與 SHA-256，拒絕原目錄、第二庫第二筆 ReadRecord 橋接斷線、阻斷 EndOfSync 後皆退出 1，舊集合與雜湊不變。後兩者分別留下 1 與 12 個資料檔及 .incomplete。以新目錄重跑成功。Linux 首次 6 秒在瀏覽器啟動期間交握逾時，改 15 秒後確認確實抵達注入點。
- Verification: `node target/m4-fault.cjs COM7 COM13 cancel` PASS。Verification: `M4_MODE=cancel python3 target/m4/fault-run.py /tmp/pilot-link-m4-target/debug/pilot-link backup --port @PORT@ --output backup --timeout-secs 6` PASS。在第二庫暫停送出請求並按 Palm Cancel，均退出 1、保留標記。此情境 CLI 顯示 ACK 或操作逾時，未辨識為明確的取消訊息。
- Verification: `python3 target/m4/writefail.py python3 /mnt/g/Rust/pilot-link-rs/target/m4/limit.py /tmp/pilot-link-m4-target/debug/pilot-link backup --port @PORT@ --output backup` PASS。Linux 僅限制測試子程序單檔 1024 bytes，寫入失敗退出 1、標記仍在。以上暫存測試腳本及輸出位於本機 target 與 WSL /tmp，未納入發行。
- 原工作樹 harness 檢查包含起始既有 .codegraph/.gitignore、AGENTS.md、pilot-link-0.12.5.code-workspace、status.md 四項 OUTSIDE_APPROVAL。以乾淨副本檢查提交差異，不擴大核准清單。未使用實機，待使用者驗收，尚未開 PR。
