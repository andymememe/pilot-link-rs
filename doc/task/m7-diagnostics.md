# M7 第五批｜內建儲存空間診斷

2026-12-29 使用者核准[計畫](../milestone/m7-diagnostics.md)與 Phase 01 至 03。分支 `codex/m7-diagnostics`，基準 `3d4fa8dc5d743fbdeca7d482b2dc658d4021f5d1`。期初只有未追蹤的 status.md，依 AGENTS.md「Local status.md in Harness checks」確認摘要及副本符合計畫。核准路徑見計畫。證據根目錄 `target/m7-diagnostics/`，planning.json 規劃檢查 PASS。Windows GNU 與 Debian 13.8 WSL2 PilotLinkM1 均用 Rust 1.100.1，Linux 使用 /tmp/pilot-link-m11.YDKEXM/{cargo,rustup} 和 CARGO_TARGET_DIR=/tmp/pilot-link-m7-target。

## Phase 01 協定與對照

Status: Complete

Verification: `make -C /tmp/pilot-link-c.rVUbWk/source/src pilot-dlpsh` PASS（Debian，build-ref.log），確認版本 0.12.5。HandEra 的 target/m4/fixture.bin、Sony 的 sony-test-browser.json SHA-256 與 M7 PIM 腳本基準一致。Palm SDK 4 DLCommon.h 的 lastCardNo 和 more 分別在偏移 0 和 1，原版 libpisock/dlp.c 把偏移 0 當續讀旗標。依 SDK 解析整頁與可選的 20 bytes 延伸參數。

Verification: `cargo test storage_info` PASS，兩平台各 2 項，退出 0，storage-win.log、storage-linux.log。涵蓋多卡、跨頁、長度與容量錯誤、卡號停滯、溢位及結束失敗。下一組以 CLI 測單卡、百分比和大數輸出。尚未連接裝置。

## Phase 02 命令與相容性

Status: Complete

以 `e9a4a5f` 為基準，加入 df、tests/df.rs 及 README。沿用 ReadSession 的串列、NetSync 與 USB 路徑，藍牙未開放。USB 不列入本批驗證。

Verification: `cargo test --test df` PASS，Windows GNU、Debian 13.8 各 1 項，退出 0（df-win.log、df-linux.log）。127.0.0.1:14238 模擬單卡、零容量、32 位元上限、連線中斷、不支援與 EndOfSync 失敗。核對請求、報表及退出碼。Python 比對原版 bin_PROGRAMS 與 README 表格，35 項相符且無重複（programs.log）。下一步跑全套回歸及發行驗證。

## Phase 03 發行版驗證

Status: In progress

受測提交 `11847dc834cb4c4f9d2888fc6b45e955fb27f9b6`。Windows GNU 與 Debian 13.8 WSL2 PilotLinkM1 各執行 `python tools/test.py run quick --json`（Linux 用 python3）PASS，退出 0，pending 均空。含 cargo build 及 cargo test，各 75 項通過。詳見 quick-win.json、quick-linux.json、`target/test-tools/quick-xqja5er5/` 及 `target/test-tools/quick-pmwv8j3l/`。兩平台 `cargo build --release --bin pilot-link` PASS，退出 0，各有 47 則函式庫警告（release-win.log、release-linux.log）。發行版 `pilot-link --help` 退出 0，兩份輸出雜湊相同（help-win.txt、help-linux.txt）。變更的 Rust 檔 rustfmt --check 及 git diff --check 通過。

| CloudpilotEmu 2.3.0 | Windows GNU | Debian WSL2 |
| --- | --- | --- |
| HandEra 330／3.5.2 | Edge、SerialLoom COM7 ↔ COM13，同一隔離狀態 list → df → list，PASS | Chromium、Linux PTY，同一隔離狀態 list → df → list，PASS |
| Sony CLIÉ T615C／4.1 | Edge 代理、NetSync，UNVERIFIED | Chromium 代理、NetSync，同一隔離狀態 list → df → list 通過，原版 df 對照待驗，整格 UNVERIFIED |

待逐次確認。第一項為 Debian HandEra 隔離映像的原版單次 df 對照。裝置證據尚缺，實作回顧、技術驗證結案與使用者驗收均未完成。

### 警告修正整合

2026-12-29 依使用者本次合併及推送授權，從 `2bebcf3` 快轉至 `6324bde`，無衝突。合併前兩份 strict 回顧分開保存於 m7-before-merge.json（原六檔與摘要、兩項完成聲明）及 warnings-before-merge.json（三檔與摘要、一項獨立聲明）。兩份均無發現。整合後沿用本批原基準、計畫和紀錄，三檔僅限核准差異。Phase 03 仍在進行。

沿用與整合後程式相同的 `6324bde` 工作樹測試。Windows GNU 及 Debian 13.8 PilotLinkM1 的 quick 各 75 項通過，debug、測試及 release 均零警告。證據見 `target/library-warnings/review.md`、`target/test-tools/quick-e1swbb_5/`、`target/test-tools/quick-y_retu7f/`。此前 47 則警告屬較早版本。

### Debian HandEra 原版對照，2026-12-29

使用者核准本次模擬器驗證。於 `a036ccb` 執行一次 `wsl -d PilotLinkM1 -- python3 target/m7-diagnostics/hand.py ref`，Debian 13.8、Chromium、CloudpilotEmu 2.3.0、HandEra 330／3.5.2（ROM 0x03523000，DLP 1.2），隔離映像、無卡、防寫不適用。原版 `pilot-dlpsh -p /dev/pts/1 -c df` 與外層腳本均退出 0。見 hand-ref-run.log、hand-h36hb1pe/{bridge.log,ref.log,screen.png}。

從 bridge.log 第 25 行獨立讀取 ROM 2,064,380、RAM 8,388,608、可用 7,818,328 bytes，算得已用 570,280（6%）、合計 10,452,988、合計已用 2,634,660，均符合原版。回覆頁首為 `00 01 00 01`，SDK 的 more 非零，原版只要求卡 0。Rust 會要求下一頁，後續回覆未知，不據此修改解析或宣告通過。

第 28 行 EndOfSync 成功、第 29 行為主機 ACK，第 31 行起見 HTTP GET 回覆 BrokenPipeError（serial-bridge.py 第 41、86 行）。停止，未重試。PTY 已消失，127.0.0.1:8103 拒絕連線。離線 `python3 tools/test.py run trace --input target/m7-diagnostics/hand-h36hb1pe/bridge.log --json` PASS，退出 0，34 框、略過 0（hand-ref-trace.json、target/test-tools/trace-e_rtafdz）。本次用了較早的 PIM 腳本，未等待輪詢結束。現象符合[先前關閉時序實驗](m7-pim.md#brokenpipeerror-原因調查2026-12-27)，本次未直接觀察關閉瞬間。後續改用 PIM 已驗證的等待輪詢方式，須另取一次操作確認。四格仍為 UNVERIFIED。

### Debian HandEra list 前置檢查中止，2026-12-29

使用者核准單次 list。基準 `017ab3e`，Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／3.5.2 隔離映像，無卡，防寫不適用。`wsl -d PilotLinkM1 -- python3 target/m7-diagnostics/hand-list.py list` 退出 1。首次無卡及機型檢查通過，但 list-browser.py 第 82 行將 Promise 直接取反，導致第二次檢查失敗。CLI 未啟動，無 list 退出碼，橋接紀錄中雙向資料框均為 0。異常離開時未執行等待輪詢，出現 GET BrokenPipeError。已確認 /dev/pts/1 消失、8103 拒絕連線，未重試。證據為 hand-list-run.log、hand-list-fctyxebz/{bridge.log,screen.png}。

CloudpilotEmu 的 cloudpilot-emu.d.ts 第 232 行宣告 isCardMounted() 回傳 Promise<boolean>。保留原腳本，離線準備 hand-list-v2.py 及 list-browser-v2.py，先 await 再取反，並在 finally 等候輪詢。`node target/m7-diagnostics/list-check.cjs` 在合成 Promise 重現原誤判，修正後無卡、有卡、橋接停用三例符合預期（list-check.log）。兩個 v2 腳本語法檢查通過，尚未執行裝置操作。list 仍為 UNVERIFIED，下一步需重新確認單次 list。Phase 03 未完成。

### Debian HandEra 查詢前的 list，2026-12-29

使用者重新核准單次 list。受測提交 `017ab3e`（程式同 `6324bde`），Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2，隔離映像 target/m4/fixture.bin，無擴充卡，防寫不適用。執行 `wsl -d PilotLinkM1 -- python3 target/m7-diagnostics/hand-list-v2.py list`，僅一次 `/tmp/pilot-link-m7-target/release/pilot-link list --port /dev/pts/1 --timeout-secs 8`，兩者退出 0。輪詢正常結束，橋接紀錄無例外，PTY 已釋放，8103 已關閉。

ROM 0x03523000、DLP 1.2，14 筆相異 RAM 資料庫，含 MemoDB／DATA／memo。從 ROM 標頭到結尾與 M7 PIM 的 /tmp/m7-pim-hand-xb6wx1sv/list.log 逐位元組相同。本次 stdout SHA-256 為 `9831463072c2839e355001fb6cbd1afa843dda52c923f51a9a55ccbf68428d16`。證據見 hand-list-v2-run.log、hand-list-jyjnsgux/{list.log,list.err,bridge.log,screen.png}。

`python3 tools/test.py run trace --input target/m7-diagnostics/hand-list-jyjnsgux/bridge.log --json` PASS，退出 0，34 框、略過 0，EndOfSync 成功。證據見 hand-list-v2-trace.json、target/test-tools/trace-fjmw2ydv。此清單作為查詢前基準。本次未跑 Rust df 或查詢後重連，四格仍為 UNVERIFIED。下一步另取 Debian HandEra 單次 Rust df 確認，觀察續讀回覆。

### Debian HandEra 單次 Rust df，2026-12-29，FAIL

使用者核准單次 Rust df。受測提交 `8d48fbad8666675bd74e4fc4579a1a635cef77d1`，Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2，隔離映像 target/m4/fixture.bin，無卡、防寫不適用。執行 `wsl -d PilotLinkM1 -- python3 target/m7-diagnostics/hand-df-v2.py df`，僅一次 `/tmp/pilot-link-m7-target/release/pilot-link df --port /dev/pts/1 --timeout-secs 8`。CLI 和外層腳本均退出 1，stdout 0 bytes，stderr 為 ReadStorageInfo: Palm DLP status 0x0005。停止，未重試，未執行後續 list。輪詢正常結束，橋接無例外，另查 PTY 已消失，8103 拒絕連線。證據見 hand-df-v2-run.log、hand-df-zzrygi1d/{df.log,df.err,bridge.log,screen.png}。

離線 `python3 tools/test.py run trace --input target/m7-diagnostics/hand-df-zzrygi1d/bridge.log --json` PASS，退出 0，30 框、略過 0（hand-df-v2-trace.json、target/test-tools/trace-vn93fssx）。卡 0 的 78 bytes DLP 回覆與原版 hand-h36hb1pe 逐位元組相同，ROM 2,064,380、RAM 8,388,608、可用 7,818,328 bytes。預期正常結束並輸出報表。實際頁首 00 01 00 01 表示 more 非零，Rust 續查卡 1 收到 95 00 00 05。SDK 3.5 DLCommon.h 將 5 定義為 dlpRespErrNotFound。src/protocol/dlp.rs 的 storage_info 在 response 回傳錯誤時提前退出，未發出 EndOfSync。原版只查卡 0。尚無證據可將所有 NotFound 視為正常結束。

本格 df 失敗，其餘三格仍為 UNVERIFIED。保留現有驗收條件。下一步先離線核對續讀終止條件與不完整回覆的界線，再用相同封包回歸；裝置複驗須另取確認。

### HandEra df 續讀終止與離線回歸（2026-12-29）

使用者核准離線診斷、修正及測試，明確不重跑模擬器。基準 `95305ab2dbc0d322b25a3782bab8ebc0adb85746`，期初只有未追蹤的 status.md。變更限 src/protocol/dlp.rs 與本紀錄，受測 dlp.rs SHA-256 為 `939b1b468a2a183cb7cc656413a202a52acd49e010be69e59a2afd1ac851b38f`。以下檔名相對於 `target/m7-diagnostics/offline-df/`。

SDK 3.5 的 DLCommon.h 將 more 定義為非零續讀，列出 NotFound 為 ReadStorageInfo 可能錯誤，但未定義它必然代表結束。pilot-link 0.12.5 的 libpisock/dlp.c 讀偏移 0 或筆數大於 1 決定續讀，手上的單卡回覆讓原版停在卡 0。為保留真正的第二張卡，Rust 仍照 SDK 續讀。只有 ROM 0x03523000、DLP 1.2、卡 0 完整通過檢查後查卡 1，且收到無參數的四位元組 NotFound 時，才和正常末頁共用 EndOfSync。這是依觀測版本採用的相容處理，版本不能唯一識別機型。首張卡失敗、其他版本、後續更高卡號、其他狀態、夾帶參數、截斷及結束失敗仍報錯。

用 hand-df-zzrygi1d/bridge.log 的 DLP 回覆在 127.0.0.1:14238 重播，對照組僅把 more 改成 0。修正前 Debian release 對照組成功，原始回覆則退出 1、狀態 5、stdout 空且未結束同步（replay-before.log）。以 git archive 的基準副本加入同一批新測試，`cargo test --offline --manifest-path target/m7-diagnostics/offline-df/base/Cargo.toml --lib storage_info` 退出 101，僅新增的成功案例因 ReadStorageInfo 狀態 5 失敗（storage-before.log）。

Windows GNU 與 Debian 13.8 WSL2 PilotLinkM1、Rust 1.100.1，修正後 `cargo test --offline --lib storage_info` 各 4 項 PASS、`cargo test --offline --test df` 各 1 項 PASS、`python tools/test.py run quick --json`（Linux 用 python3，CARGO_NET_OFFLINE=true）各 77 項 PASS、`cargo build --offline --release --bin pilot-link` PASS，均退出 0，無編譯警告。見 storage、df、quick、release 各自的 -win.log、-linux.log 及 target/test-tools/quick-cd14j24a、target/test-tools/quick-ir22no26。rustfmt --check 與 git diff --check 通過。

發行版離線入口使用 `python target/m7-diagnostics/offline-df/replay.py target/release/pilot-link.exe`（Windows，兩組退出 0，replay-win.log）。Debian 使用 `python3 target/m7-diagnostics/offline-df/replay.py /tmp/pilot-link-m7-target/release/pilot-link`，兩次埠預檢遇 TIME_WAIT，分別在對照組前及對照組通過後停止，腳本退出 1（replay-linux.log、replay-linux-clear.log）。確認 /proc/net/tcp 狀態 06 後等待釋放，以 `python3 target/m7-diagnostics/offline-df/captured-only.py /tmp/pilot-link-m7-target/release/pilot-link` 執行剩餘原始回覆案例，退出 0（replay-linux-captured.log）。兩平台均確認原始序列查卡 0、查卡 1、送出 EndOfSync 並收到合成的成功回覆，輸出 ROM 2,064,380、RAM 8,388,608、已用 570,280（6%）、可用 7,818,328 bytes，合計與原版相符。使用本機 NetSync 模擬對端，未啟動模擬器。原 HandEra 失敗紀錄保留，修正後的模擬器矩陣與重連仍為 UNVERIFIED，Phase 03 未結案。

### Debian HandEra 修正後單次 Rust df（2026-12-29），PASS

使用者再次核准單次 Rust df。受測提交 `c33ecf911cb0ea799e756ac0c0f71243f1cafa41`。Debian 13.8 WSL2 PilotLinkM1、Rust 1.100.1，`cargo build --offline --release --bin pilot-link` 退出 0，執行檔 SHA-256 為 `a69a51820394b3059049a8d85c4b4255782bbc174888ecd3564999a22abaa317`。Chromium、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2、DLP 1.2，沿用隔離映像 target/m4/fixture.bin，無擴充卡，防寫不適用。

`wsl -d PilotLinkM1 -- python3 target/m7-diagnostics/hand-df-v2.py df` 僅執行一次 `/tmp/pilot-link-m7-target/release/pilot-link df --port /dev/pts/1 --timeout-secs 8`，腳本與 CLI 均退出 0。輪詢結束，橋接無例外，PTY 及 8103 釋放。證據見 df-c33ecf9-run.log、hand-df-dswbg5qx/{df.log,df.err,bridge.log,screen.png}。

`python3 tools/test.py run trace --input target/m7-diagnostics/hand-df-dswbg5qx/bridge.log --json` PASS，退出 0，34 框、略過 0（df-c33ecf9-trace.json、target/test-tools/trace-cacbmjzf）。離線檢視時先區分 CMP 交握，後續 DLP 命令依序為 ReadSysInfo、OpenConduit、ReadStorageInfo 卡 0、卡 1、EndOfSync。無寫入、資料庫列舉或 VFS 操作。卡 1 回覆 95 00 00 05，結束同步回覆 af 00 00 00。卡 0 的 78 bytes 與原版及修正前完全相同。獨立計算及比對原版報表均一致，ROM 2,064,380、RAM 8,388,608、已用 570,280（6%）、可用 7,818,328、合計 10,452,988、合計已用 2,634,660 bytes。

未執行查詢後 list。此腳本已關閉隔離工作階段，重新載入原始映像只能驗證新工作階段，無法證明本次查詢後的 RAM 清單不變。後續須在同一隔離狀態保留查詢前後清單及重連證據，逐次取得授權。Phase 03 尚未完成。

### Debian HandEra 同一隔離狀態重連，第 1 步（2026-12-29）

使用者要求保留同一狀態完成 list → df → list，僅核准第一個 list。基準 `c6dc25a7804cb716d2696a614669cfa2cf66b2f4`，程式與 `c33ecf9` 一致，期初僅 status.md 未追蹤。Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2、DLP 1.2，target/m4/fixture.bin 隔離副本，無擴充卡，防寫不適用。原始紀錄位於 `target/m7-diagnostics/hand-reconnect/`。

啟動 `wsl -d PilotLinkM1 -- python3 -u target/m7-diagnostics/hand-reconnect/start.py list`，只執行一次 `/tmp/pilot-link-m7-target/release/pilot-link list --port /dev/pts/1 --timeout-secs 8`，CLI 退出 0，EndOfSync 成功。14 筆相異 RAM 資料庫，session/before.log 與先前基準逐位元組相同，SHA-256 為 `9831463072c2839e355001fb6cbd1afa843dda52c923f51a9a55ccbf68428d16`。離線 `python3 tools/test.py run trace --input target/m7-diagnostics/hand-reconnect/session/before.trace --json` PASS，退出 0，34 框、略過 0。見 run.log、session/before.err、before-trace.json、target/test-tools/trace-8spnl1ae。

第 1 步後 emulator.pause() 完成，Chromium、控制程序和橋接仍保留，只有橋接持有 PTY。未執行 df 或末次 list。續接前先核對本機 identity.json 的 WSL 開機識別、程序啟動時間、PTY 及 run.log 等待位置，禁止重新載入映像替代同一狀態。第 2 步單次 df 與第 3 步單次 list 分別等候新確認。重連測試組尚未結案。

### Debian HandEra 同一隔離狀態重連，第 2 步（2026-12-29）

使用者僅核准第二步單次 df。沿用第 1 步的 `c6dc25a`、Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／3.5.2、DLP 1.2，無擴充卡、防寫不適用。操作前後均核對 hand-reconnect/identity.json，WSL 開機識別及四個程序啟動時間一致。未重載映像，恢復同一份 RAM，僅執行一次 `/tmp/pilot-link-m7-target/release/pilot-link df --port /dev/pts/1 --timeout-secs 8`，退出 0。

`python3 tools/test.py run trace --input target/m7-diagnostics/hand-reconnect/session/df.trace --json` PASS，退出 0，34 框、略過 0。兩段 trace 連接後與當下的 bridge.log 完全相同。CMP 後只有 ReadSysInfo、OpenConduit、ReadStorageInfo 卡 0 和 1、EndOfSync。卡 0 的 78 bytes 與原版一致，卡 1 回覆 NotFound 後正常結束同步。ROM 2,064,380、RAM 8,388,608、已用 570,280（6%）、可用 7,818,328 bytes。報表與前次成功結果逐位元組相同。證據見 hand-reconnect/ 的 run.log、df-trace.json、session/df.{log,err,trace} 及 target/test-tools/trace-c2qnw2ux。

已再次暫停，僅橋接持有 /dev/pts/1，原控制程序等候 authorize-after。尚未執行第 3 步。取得當次授權後先核對同一狀態，再執行末次 list，核對前後清單、封包及釋放狀態。測試組尚未結案。

### Debian HandEra 同一隔離狀態重連，第 3 步與整格結果（2026-12-29），PASS

使用者核准第三步單次 list。沿用 `c6dc25a`、Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2、DLP 1.2，無擴充卡，防寫不適用。恢復前核對 WSL 開機識別、四個程序啟動時間、控制程序等待位置、執行檔及前兩段 trace，僅原橋接持有 PTY。未重載映像。僅執行一次 `/tmp/pilot-link-m7-target/release/pilot-link list --port /dev/pts/1 --timeout-secs 8`，退出 0。

`python3 tools/test.py run trace --input target/m7-diagnostics/hand-reconnect/session/after.trace --json` PASS，退出 0，34 框、略過 0。原始證據見 hand-reconnect/ 的 after-trace.json、session/after.{log,err,trace} 和 target/test-tools/trace-cklck31m。三段 trace 串接與完整 bridge.log 逐位元組一致，共 102 框。每次均有獨立 CMP 交握及成功的 EndOfSync。最後輪詢完成，Chromium 和控制程序退出，PTY 已釋放，8103 關閉，run.err 為空。

直接比對 session/before.log 和 session/after.log，兩份各 412 bytes，14 筆相異 RAM 資料庫的名稱、類型、建立者及順序完全一致，SHA-256 均為 `9831463072c2839e355001fb6cbd1afa843dda52c923f51a9a55ccbf68428d16`。此結果確認資料庫清單未變，未檢查庫內記錄。Debian HandEra 這一格完成，另三格 UNVERIFIED，Phase 03 尚未結案。

### Windows HandEra 第一次 list 啟動前中止（2026-12-29）

使用者核准同一隔離狀態重連的第一個 list。基準 `2fe16a5`，期初只有未追蹤的 status.md。Windows GNU `cargo build --offline --release --bin pilot-link` 退出 0（windows-hand-build.log）。啟動現有 SerialLoom，唯一的自動配對為虛擬 COM7 ↔ COM13，兩端均已連上，未改設定。預定使用 Edge、CloudpilotEmu 2.3.0、HandEra 330／3.5.2，無卡、防寫不適用。

`node target/m7-diagnostics/win-reconnect/start.cjs COM7 COM13` 退出 1。腳本的 PYTHONPATH 多往上一層，橋接器在匯入 serial 時停止，未開啟串列埠、未啟動 Edge、未執行 HotSync 或 CLI。控制程序退出，8097 無監聽，SerialLoom 保持運行。見 win-reconnect/run.log、run.err、session/bridge.log。沒有模擬器狀態可續接。

保留原始腳本，另於 win-reconnect-v2/start.cjs 改由儲存庫根目錄解析 target/m2-windows-runtime/pyserial。node --check 通過，僅以 CHECK_IMPORT_ONLY=1 做離線匯入檢查，退出 0，確認同一子程序環境可載入 pyserial 3.5（win-reconnect-v2/import.log），未建立 session。未自動重試。第一步仍為 UNVERIFIED，待重新確認單次 list 後再啟動並保留隔離狀態。

### Windows HandEra 同一隔離狀態重連，第 1 步（2026-12-29）

使用者重新核准第一步單次 list。基準 `2fe16a5`，沿用前次啟動失敗紀錄及未追蹤的 status.md。Windows GNU、Edge 159.0.4402.78、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2、DLP 1.2，target/m4/fixture.bin 隔離副本，無卡、防寫不適用。確認 SerialLoom 原虛擬配對 COM7 ↔ COM13 及兩端識別。pyserial 3.5 匯入成功。release 執行檔 SHA-256 為 `a13343860cf923a9adf1f61117d68b85bfbc9db99387b3e161ca7c15c8cde80d`。

`node target/m7-diagnostics/win-reconnect-v2/start.cjs COM7 COM13` 啟動橋接及隔離工作階段，僅執行一次 `pilot-link.exe list --port COM13 --timeout-secs 15`，退出 0，EndOfSync 成功。14 筆相異 RAM 資料庫，stdout 與 Debian 同映像基準逐位元組一致，SHA-256 為 `9831463072c2839e355001fb6cbd1afa843dda52c923f51a9a55ccbf68428d16`。離線 `python tools/test.py run trace --input target/m7-diagnostics/win-reconnect-v2/session/before.trace --json` PASS，退出 0，34 框，略過 0。見 win-reconnect-v2/ 的 run.log、session/before.{log,err,trace}、before-trace.json 及 target/test-tools/trace-7xeg9vxw。

Edge 中的 emulator.pause() 已完成，控制程序等待 authorize-df。續接前核對本機 identity.json、processes.json、bridge-worker.json、run.log 和兩端虛擬埠。Python 啟動器的子程序實際監聽 127.0.0.1:8097、持有 COM7，結束時須核對子程序及橋接釋放。尚未執行 df 或末次 list，分別等候當次授權。保留原工作階段，不重載映像。重連測試組未完成。

### Windows HandEra 同一隔離狀態重連，第 2 步（2026-12-29）

使用者核准單次 df。沿用第 1 步的 `2fe16a5`、Windows GNU、Edge 159.0.4402.78、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2、DLP 1.2，無擴充卡，防寫不適用。操作前後確認控制程序、Edge、SerialLoom、Python 啟動器與橋接子程序的身分和啟動時間、8097 監聽者、COM7 ↔ COM13 識別及執行檔一致。控制程序核對同一頁面與模擬器實例後恢復，未重載映像。橋接 COM7，僅執行一次 `pilot-link.exe df --port COM13 --timeout-secs 15`，退出 0。

`python tools/test.py run trace --input target/m7-diagnostics/win-reconnect-v2/session/df.trace --json` PASS，退出 0，34 框、略過 0。CMP 後依序為 ReadSysInfo、OpenConduit、ReadStorageInfo 卡 0 和卡 1、EndOfSync。卡 0 的 78 bytes 與原版完全相同。卡 1 的 NotFound 後收到成功的 EndOfSync。ROM 2,064,380、RAM 8,388,608、已用 570,280（6%）、可用 7,818,328 bytes，報表與 Debian 逐位元組一致。證據見 win-reconnect-v2/ 的 run.log、df-trace.json、session/df.{log,err,trace} 及 target/test-tools/trace-_yxdrmgs。

CLI 已退出，同一 Edge 模擬器已暫停，串列橋接保留。控制程序等候 authorize-after，尚未執行末次 list。第 3 步須另取確認，核對原工作階段後再比對前後清單，結束時檢查橋接子程序、監聽埠及虛擬埠釋放。測試組未結案。

### Windows HandEra 同一隔離狀態重連，第 3 步與整格結果（2026-12-29），PASS

使用者核准第三步單次 list。沿用 `2fe16a5`、Windows GNU、Edge 159.0.4402.78、CloudpilotEmu 2.3.0、HandEra 330／Palm OS 3.5.2、DLP 1.2，無擴充卡，防寫不適用。恢復前核對五個程序的身分及啟動時間、8097 監聽者、SerialLoom COM7 ↔ COM13 虛擬配對及執行檔。控制程序核對原頁面識別及模擬器實例，未重載映像。橋接 COM7，僅執行一次 `pilot-link.exe list --port COM13 --timeout-secs 15`，退出 0。

`python tools/test.py run trace --input target/m7-diagnostics/win-reconnect-v2/session/after.trace --json` PASS，退出 0，34 框、略過 0。三段 trace 串接與完整 bridge.log 逐位元組相同，共 102 框。每段都有獨立 CMP 交握、ReadSysInfo、OpenConduit、兩次對應的讀取及成功的 EndOfSync。見 win-reconnect-v2/ 的 after-trace.json、session/after.{log,err,trace}、session/bridge.log、run.log、session/end.png 與 target/test-tools/trace-xtgxtt10。

直接比對 session/before.log 與 session/after.log，兩者各 412 bytes，SHA-256 均為 `9831463072c2839e355001fb6cbd1afa843dda52c923f51a9a55ccbf68428d16`。14 筆相異 RAM 資料庫的名稱、類型、建立者及順序完全一致，未檢查庫內記錄。輪詢正常結束，run.err 為空，測試用 Edge、CLI、控制程序、Python 啟動器及橋接子程序均退出，8097 不再監聽。測試程序已釋放 COM7 和 COM13，未另行開埠，SerialLoom 保持運行。Windows 及 Debian 的 HandEra 兩格通過，Sony CLIÉ T615C 兩格 UNVERIFIED，Phase 03 未結案。

### Debian Sony CLIÉ T615C 同一隔離狀態重連，第 1 步（2026-12-29）

使用者核准第一步單次 list。基準 `f95bf0f`，期初只有未追蹤的 status.md。Debian 13.8 WSL2 PilotLinkM1、Chromium 156.0.8078.129、CloudpilotEmu 2.3.0、Sony CLIÉ T615C／Palm OS 4.1，使用 sony-test-browser.json 隔離副本，單一工作階段，無卡、防寫不適用。來源 SHA-256 前後均為 `8ab435b4c9fdce60b5e3c58bd0b474990d1f9f98e8024bd23d1b064e0bfd6009`，未匯入資料庫。Linux release 與 HandEra 驗證同版。

`python -B -u target/m7-diagnostics/linux-sony/start.py linux` 維持 Chromium 隔離頁面。代理連線檢查成功，透過 127.0.0.1:8668 連至 14238，只執行一次 `/tmp/pilot-link-m7-target/release/pilot-link list --port net:127.0.0.1 --timeout-secs 15`，退出 0。ROM 0x04103000、DLP 1.2，24 筆相異 RAM 資料庫，含 MemoDB／DATA／memo，列內容及順序與先前 M7 PIM 的 linux-sony-g7f4v4re/list.log 一致。stdout SHA-256 為 `a8f3d75584906800a445bcb95c36812ca0ecbf154520a55543a470832b98b369`。

本機證據位於 linux-sony/session/。before.wire 保存雙向代理 WebSocket 訊息，離線核對 ReadSysInfo、OpenConduit、三次 ReadDBList 和成功的 EndOfSync。見 before.log、before.err、before-end.png、ui.log、proxy.log。代理連線 0 已關閉，14238 已無監聽。此處使用 NetSync，未套用 SLP trace 檢查。

保留同一 Chromium 頁面、WSL 程序及代理。控制程序等待 authorize-df。續接前核對 linux-sony/processes.json、session/boot.id、starts、session.id、ui.log 與監聽狀態，不重載快照。尚未執行 df 或末次 list，分別等候當次授權。原版 Sony df 對照另待驗證，測試組尚未結案。

### Debian Sony CLIÉ T615C 同一隔離狀態重連，第 2 步（2026-12-29），FAIL

使用者核准第二步單次 df。沿用 `f95bf0f`、Debian 13.8 WSL2 PilotLinkM1、Chromium 156.0.8078.129、CloudpilotEmu 2.3.0、Sony CLIÉ T615C／Palm OS 4.1、DLP 1.2。核對控制程序、WSL 開機識別及程序啟動時間、代理與執行檔，頁面實例識別與第一步相同。無卡、防寫不適用。經 127.0.0.1:8668 連至 14238，僅執行一次 `/tmp/pilot-link-m7-target/release/pilot-link df --port net:127.0.0.1 --timeout-secs 15`，退出 1。stdout 0 bytes，stderr 為 ReadStorageInfo: Palm DLP status 0x0005。

離線核對 linux-sony/session/df.wire。ReadSysInfo 回報 ROM 0x04103000。卡 0 的 88 bytes DLP 回覆頁首 00 01 00 01，含一張卡及 20 bytes 延伸參數。原始 ROM 4,030,460、RAM 8,388,608、可用 6,743,454 bytes，尚未取得原版 Sony 對照。續查卡 1 回覆 95 00 00 05。src/protocol/dlp.rs 的相容分支限定 ROM 0x03523000，Sony 未命中。未送出 EndOfSync，沒有報表。證據見 linux-sony/session/ 的 ui.log、df.log、df.err、df.wire、proxy.log 及 linux-sony/run.err。

遇錯即停，未重試，未授權或執行末次 list。控制腳本 matrix.cjs 第 107 行檢查退出碼失敗後，finally 關閉了隔離 context 及 Chromium，未能按要求保留 RAM。代理連線 1 已關閉，原四個 WSL 程序均已退出，8098、8668、9225、14238 無監聽。快照 SHA-256 仍符合期初值。不能用新載入的快照替代末次 list。後續先離線檢查 Sony 續讀行為與失敗時的狀態保存，再逐次取得新一輪 list → df → list 授權。Phase 03 尚未完成。

### Sony CLIÉ T615C 續讀修正及失敗時保留工作階段（2026-12-29，僅離線）

使用者核准離線修正、回歸測試及控制腳本改善，禁止重跑模擬器。基準 `ad7e7efac4bfec1873f1ebfba07f5bf5a6a92419`，期初只有 status.md 未追蹤。納管變更限 src/protocol/dlp.rs、本紀錄。受測 dlp.rs SHA-256 為 `f9334ea8c998bf911bcfb19f1d6c815fdd46e87a3a1c33064028e67a82b016fb`。以下證據相對於 `target/m7-diagnostics/offline-sony/`。

以 linux-sony/session/df.wire 的 ReadSysInfo、卡 0 完整 88 bytes 及卡 1 無參數 NotFound 做本機回環重播。對照組只將 ROM 0x04103000 改為 0x03523000。舊 Debian release 對照組送出 EndOfSync、退出 0，原始組則狀態 5、無報表、未送 EndOfSync、退出 1（replay-before.log）。以 git archive 基準副本加入同一新增測試，`cargo test --offline --manifest-path target/m7-diagnostics/offline-sony/base/Cargo.toml --lib storage_info` 退出 101，僅 Sony 案例因 ReadStorageInfo 狀態 5 失敗（storage-before.log）。

原版本判斷排除了 Sony。現在只增加已觀察的 ROM 0x04103000。仍須 DLP 1.2、卡 0 完整且 more 非零、查卡 1 收到四位元組 NotFound，並成功結束同步。收到真正的第二張卡仍解析，其他版本及錯誤沿用原有判定。ROM 版本並非唯一機型識別。新增 Sony 測試與 HandEra 共用請求順序、正常結束和 EndOfSync 失敗檢查。

Windows GNU 及 Debian 13.8 WSL2 PilotLinkM1（Rust 1.100.1）各執行 `cargo test --offline --lib storage_info` 5 項 PASS、`cargo test --offline --test df` 1 項 PASS、`cargo build --offline --release --bin pilot-link` PASS、`python tools/test.py run quick --json`（Linux 用 python3，Cargo 離線）78 項 PASS，均退出 0，無編譯警告。詳見 storage、df、release、quick 的 -win.log 和 -linux.log，及 target/test-tools/quick-d3224f04、target/test-tools/quick-w325ewda。rustfmt --check 和 git diff --check 通過。

`python target/m7-diagnostics/offline-sony/replay.py target/release/pilot-link.exe` 與 `python3 target/m7-diagnostics/offline-sony/replay.py /tmp/pilot-link-m7-target/release/pilot-link` PASS，兩組均送出 EndOfSync，合成成功回覆後退出 0（replay-win.log、replay-linux.log）。ROM 4,030,460、RAM 8,388,608、已用 1,645,154（19%）、可用 6,743,454 bytes，合計 12,419,068、已用 5,675,614。此為封包換算，尚未與 Sony 原版 df 實測對照。

**控制腳本。** 保留原失敗現場，下次以本機 `target/m7-diagnostics/linux-sony-v2/start.py linux` 建立新的 session-* 目錄。matrix.cjs 在已有工作階段的驗證失敗時停止操作，嘗試保存 failed.json 及失敗截圖，保留原 Chromium 頁面和代理。後續步驟授權不會觸發重試。只在明確要求釋放後，於該次目錄建立內容匹配 session.id 的 release-failed，才執行清理，仍回報失敗。正常完成照常釋放。保留的是運行中的實例，無法抵抗瀏覽器、控制程序或 WSL 終止。腳本和替身測試沿用本機 target/ 慣例，未納管。

`node target/m7-diagnostics/offline-sony/controller-test.cjs target/m7-diagnostics/linux-sony/matrix.cjs` 重現舊版提前關閉（退出 1，controller-original.log）。同命令改用 linux-sony-v2/matrix.cjs 退出 0（controller-v2.log），以記憶體替身驗證 df 失敗、前後清單不符、全程成功，含拒絕錯誤釋放識別及不自動重試。初版替身漏了 pid，修正替身後同時重測新舊版。Node、Python 和 Bash 語法檢查通過。未啟動 Chromium、代理或模擬器，未執行 HotSync。保留既有矩陣失敗紀錄，修正後 Sony 實際重連及保留狀態仍為 UNVERIFIED。下一輪須另取各次授權。

### Debian Sony CLIÉ T615C 修正後同一隔離狀態重連，第 1 步（2026-12-29）

使用者核准第一步單次 list，基準 `e1c59aa`，期初僅未追蹤的 status.md。Debian 13.8 WSL2 PilotLinkM1、Chromium 156.0.8078.129、CloudpilotEmu 2.3.0、Sony CLIÉ T615C／Palm OS 4.1、DLP 1.2。使用原始 sony-test-browser.json 的新隔離副本，無卡、防寫不適用，未匯入其他資料庫。快照 SHA-256 前後均為 `8ab435b4c9fdce60b5e3c58bd0b474990d1f9f98e8024bd23d1b064e0bfd6009`。Linux `cargo build --offline --release --bin pilot-link` 退出 0，執行檔 SHA-256 為 `4261ba36afc009564d17848e54c8bbee6486139c00fd23c7696f1dbda9994ea9`。

`python -B -u target/m7-diagnostics/linux-sony-v2/start.py linux` 啟動新版控制腳本。經本機代理 127.0.0.1:8668 連至 14238，僅執行一次 `/tmp/pilot-link-m7-target/release/pilot-link list --port net:127.0.0.1 --timeout-secs 15`，退出 0。ROM 0x04103000、24 筆相異 RAM 資料庫，含唯一 MemoDB／DATA／memo。626 bytes 的 stdout 和上一輪查詢前清單逐位元組相同，SHA-256 為 `a8f3d75584906800a445bcb95c36812ca0ecbf154520a55543a470832b98b369`。

本機證據在 `target/m7-diagnostics/linux-sony-v2/session-lsbpt553/`。before.wire 核對 ReadSysInfo、OpenConduit、三次 ReadDBList 和成功的 EndOfSync。見 before.log、before.err、before-end.png、proxy.log、ui.log。代理連線 0 已關閉，14238 已釋放。保留同一 Chromium 頁面、代理及控制程序，等候 authorize-df。續接前核對此目錄的 processes.json、boot.id、starts、session.id、ui.log 及監聽狀態。尚未授權或執行 df 及末次 list。重連測試組尚未完成，保留上次失敗紀錄。

### Debian Sony CLIÉ T615C 修正後同一隔離狀態重連，第 2 步（2026-12-29），PASS

使用者核准第二步單次 df。沿用第 1 步的 `e1c59aa`、Debian 13.8 WSL2 PilotLinkM1、Chromium 156.0.8078.129、CloudpilotEmu 2.3.0、Sony CLIÉ T615C／Palm OS 4.1、DLP 1.2，無卡、防寫不適用。操作前後確認 WSL 開機識別、代理與控制程序啟動時間、瀏覽器頁面識別、原始快照及修正版執行檔雜湊一致。未重載快照。透過 127.0.0.1:8668 連至 14238，僅執行一次 `/tmp/pilot-link-m7-target/release/pilot-link df --port net:127.0.0.1 --timeout-secs 15`，退出 0。

本機證據位於 `target/m7-diagnostics/linux-sony-v2/session-lsbpt553/`。df.wire 顯示 NetSync 交握後僅有 ReadSysInfo、OpenConduit、ReadStorageInfo 卡 0、卡 1、EndOfSync。卡 0 的 88 bytes 與修正前的 linux-sony/session/df.wire 完全相同。卡 1 回覆 95 00 00 05 後正常結束同步，回覆 af 00 00 00。依封包獨立換算 ROM 4,030,460、RAM 8,388,608、已用 1,645,154（19%）、可用 6,743,454、合計 12,419,068、合計已用 5,675,614 bytes，與 df.log 一致。另見 df.err、df-end.png、ui.log 和 proxy.log。代理連線 1 已關閉，14238 已釋放。

原 Chromium 頁面及代理保留，控制程序等待 authorize-after。尚未執行末次 list。須另取單次確認後核對同一工作階段，再比較前後清單與檢查釋放。Sony 原版 df 對照仍待驗，整格尚未結案。

### Debian Sony CLIÉ T615C 修正後同一隔離狀態重連，第 3 步及重連結果（2026-12-29），PASS

使用者核准末次單次 list。沿用 `e1c59aa`、Debian 13.8 WSL2 PilotLinkM1、Chromium 156.0.8078.129、CloudpilotEmu 2.3.0、Sony CLIÉ T615C／Palm OS 4.1、DLP 1.2，無擴充卡、防寫不適用。先核對 WSL 開機識別、程序啟動時間、監聽狀態、執行檔與前兩步輸出雜湊。控制程序在操作前後核對原頁面識別，全程未重載快照。經本機 8668 代理連至 14238，只執行一次 `/tmp/pilot-link-m7-target/release/pilot-link list --port net:127.0.0.1 --timeout-secs 15`，退出 0。

在 `target/m7-diagnostics/linux-sony-v2/session-lsbpt553/` 直接比對 before.log 與 after.log，兩份各 626 bytes，SHA-256 均為 `a8f3d75584906800a445bcb95c36812ca0ecbf154520a55543a470832b98b369`。24 筆相異 RAM 資料庫的名稱、類型、建立者、順序及輸出完全一致，未比對庫內記錄。離線核對 before.wire、df.wire、after.wire，兩次 list 各有三次 ReadDBList，df 只有兩次 ReadStorageInfo 及共同的 ReadSysInfo、OpenConduit、EndOfSync。三次均收到 af 00 00 00。proxy.log 顯示三條獨立連線 0、1、2 依序建立及關閉。另見 after.err、after-end.png、ui.log 及上一層 run.log。

控制流程正常釋放，原 Chromium、代理及控制程序均退出，8098、8668、9225、14238 無監聽，原快照 SHA-256 未變。修正後 Rust NetSync 重連通過。Sony 原版 df 仍需另取當次授權，在同一起始映像的隔離副本對照。Debian Sony 整格仍為 UNVERIFIED，Phase 03 未結案。
