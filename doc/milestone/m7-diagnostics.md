# M7 第五批提案｜查詢 Palm 內建儲存空間

## 核准關卡

**2026-12-29 使用者核准第五批計畫並授權開始整個流程（Phase 01 至 03），成果另行驗收。** [第四批媒體](m7-media.md) 已經 PR #25 合併。將[原分批提案](m7.md#分批提案)第五項分段交付。本批提供唯讀診斷與原版主程式支援清單。其餘 CLI、正式發行工具鏈、封裝、授權審查與發布仍待決，本批驗收不代表 M7 完成。

從 `3d4fa8dc5d743fbdeca7d482b2dc658d4021f5d1` 建立 `codex/m7-diagnostics`。期初沒有已追蹤變更，唯一未追蹤項目是 `status.md`。依 AGENTS.md「Local status.md in Harness checks」，已確認 `git ls-files --others --exclude-standard -- status.md` 列出該檔，保留本機逐位元組副本 `target/m7-diagnostics/status.before.md`，兩者 SHA-256 均為 `f8bd71162dd77cc6c8ad65e2d860892e166d7a8b9d95f5849096be22a8201660`。規劃只新增本文件。

## 使用情境與範圍

使用者在安裝或還原前，能透過一次 HotSync 查到 Palm 回報的 RAM 可用量與 ROM 容量。擬用 `pilot-link df --port <連線>`，沿用現有逾時與串列速率選項及限制。只讀取 DLP 儲存資訊，不列舉資料庫、不讀取個資、不變更裝置資料。查詢擴充卡仍用既有 VFS 功能。容量無法保證特定檔案可以安裝。

參考本機 pilot-link 0.12.5 的 `src/pilot-dlpsh.c`（`df_fn`）、`libpisock/dlp.c`（`dlp_ReadStorageInfo`）與 `include/pi-dlp.h`。只對照互動命令 `df` 的容量語意，不移植整個 shell。原版欄名寫 1k-blocks，主要數值卻以 bytes 印出，且固定標 Card0。Rust 擬逐卡顯示實際卡號，以 bytes 明示 ROM、RAM 總量、RAM 已用及可用量、ROM 加 RAM 總量與合計已用量，另列 RAM 使用率。省略重複的 KiB 欄與無意義的 ROM 可用量。

## 驗收條件

1. 在下列四格環境中，使用者依 README 操作 release 執行檔，能辨認每張內建卡及其容量。相同狀態下的卡號與原始容量符合 DLP 回覆，容量與原版可比欄位一致。已用 RAM 為總量減可用量，合計已用含 ROM。百分比向下取整，RAM 為零時顯示 N/A。任何原版差異須有原始數據與原因。
2. 成功查詢後可重新連線並以 `list` 讀回相同資料庫清單。封包證明查詢未發出寫入、資料庫列舉或 VFS 操作。遇到不支援、回覆不完整、卡號未推進、容量矛盾或結束同步失敗時，命令非零退出並在 stderr 說明原因，不輸出看似完整的部分報表。
3. 使用者可由 README 查出原版 `src/Makefile.am` 的 `bin_PROGRAMS` 共 35 項各自的支援程度、對應命令、重要限制及驗證紀錄。區分部分支援、未支援與缺少驗證，明列 `pilot-dlpsh` 只對應本批子命令。條件式 Perl 腳本及 ABI、語言綁定另議。

## 實作計畫與轉段條件

核准路徑限本文件、`doc/task/m7-diagnostics.md`、`src/protocol/dlp.rs`、`src/bin/pilot-link.rs`、`tests/df.rs`、`README.md`。核准後先核對 Git 狀態、基準與範圍，執行 harness-validator 規劃檢查。每次檢查前確認本機摘要仍未追蹤且與期初雜湊相符，才加 `--allow status.md`，不得納管。缺證據或範圍需擴大時停在該關卡。

1. **協定與對照。** 確認原版可執行檔及測試映像可用。對照 ReadStorageInfo（0x15）的卡號、筆數、長度與續讀語意。沿用 ReadSession、begin_inventory、finish。測單卡、同頁多卡、跨頁、零容量、大數加總與百分比、截斷、重複卡號、可用量超過總量及結束失敗。核對請求順序、有限終止與算術結果後進入 CLI。
2. **命令與相容性。** 沿用既有連線解析及輸出錯誤處理。參照 tests/vfs.rs 以本機 NetSync 對端測正常輸出、錯誤退出、非法選項在連線前失敗及中途斷線。比對建置清單與 README，確保無漏項或重複。聚焦測試通過後進入雙平台驗證。
3. **發行版驗證。** 完成下表及既有回歸，逐格記錄證據。技術檢查與實作回顧通過後交使用者驗收。驗收後才開 PR，確認合併及清理完成才更新本機摘要。

## 驗證計畫

Windows GNU 與 Debian 13.8 WSL2（PilotLinkM1）皆從儲存庫根目錄跑 `cargo test storage_info`（擬用測試名稱）、`cargo test --test df`、`python tools/test.py run quick --json`（Linux 用 python3，含 cargo build 與 cargo test）、`cargo build --release --bin pilot-link`。依 tools/README.md 核對退出碼、status、pending 與 evidence。回環測試需空出 127.0.0.1:14238。兩平台均為驗證環境，未決定正式發行預設工具鏈。

| CloudpilotEmu 2.3.0 | Windows GNU | Debian WSL2 |
| --- | --- | --- |
| HandEra 330／Palm OS 3.5.2 | Edge、SerialLoom COM7 ↔ COM13，UNVERIFIED | Chromium、Linux PTY，UNVERIFIED |
| Sony CLIÉ T615C／Palm OS 4.1 | Edge 代理、NetSync，UNVERIFIED | Chromium 代理、NetSync，UNVERIFIED |

每格以相同起始映像分別取得原版 df 和 Rust df 結果，記錄查詢前後 list 與重新連線結果。原版可在 Linux 取得同映像對照，四格各自核對本次封包。若 RAM 隨工作階段變動，保留各次原始值並查明差異，不設定任意容差。多卡邊界由模擬對端驗證。實機、USB、藍牙及外接卡不列入本批驗收，不宣稱通過。

每次裝置操作前另取當次確認，列出命令、目標、連線、卡與防寫狀態及停止條件。遇不符、逾時、釋放失敗或意外結果立即停下並保存證據，不自動重試。

原始證據留在 `target/m7-diagnostics/`。每組完成後在 `doc/task/m7-diagnostics.md` 記錄提交、工具鏈、平台、機型、OS、連線、命令、退出碼、比對結果、證據路徑、阻塞與下一步，依專案規則隨變更提交並推送分支。缺項標為 UNVERIFIED，不以單元測試代替矩陣或使用者驗收。

## 第五批整合授權補充

2026-12-29 使用者指示「請將警告修正合併至 M7 第五批分支並推送」。原六個路徑及驗收條件不變。另核准整合既有提交 `6324bdef23346765b149fb4a111e528aeffa7084` 相對於 `2bebcf3` 的三檔差異，限 `src/lib.rs`、`src/protocol/slp.rs`、`src/protocol/socket.rs`。整體回顧從原 M7 第五批基準 `3d4fa8d` 核對九檔及本機摘要，另以 Git 確認三檔與核准提交一致。警告修正的獨立檢查不計入本批 Phase 01 至 03。
