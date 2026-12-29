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
| HandEra 330／3.5.2 | Edge、SerialLoom COM7 ↔ COM13，UNVERIFIED | Chromium、Linux PTY，UNVERIFIED |
| Sony CLIÉ T615C／4.1 | Edge 代理、NetSync，UNVERIFIED | Chromium 代理、NetSync，UNVERIFIED |

待逐次確認。第一項為 Debian HandEra 隔離映像的原版單次 df 對照。裝置證據尚缺，實作回顧、技術驗證結案與使用者驗收均未完成。

### 警告修正整合

2026-12-29 依使用者本次合併及推送授權，從 `2bebcf3` 快轉至 `6324bde`，無衝突。合併前兩份 strict 回顧分開保存於 m7-before-merge.json（原六檔與摘要、兩項完成聲明）及 warnings-before-merge.json（三檔與摘要、一項獨立聲明）。兩份均無發現。整合後沿用本批原基準、計畫和紀錄，三檔僅限核准差異。Phase 03 仍在進行。

沿用與整合後程式相同的 `6324bde` 工作樹測試。Windows GNU 及 Debian 13.8 PilotLinkM1 的 quick 各 75 項通過，debug、測試及 release 均零警告。證據見 `target/library-warnings/review.md`、`target/test-tools/quick-e1swbb_5/`、`target/test-tools/quick-y_retu7f/`。此前 47 則警告屬較早版本。

### Debian HandEra 原版對照，2026-12-29

使用者核准本次模擬器驗證。於 `a036ccb` 執行一次 `wsl -d PilotLinkM1 -- python3 target/m7-diagnostics/hand.py ref`，Debian 13.8、Chromium、CloudpilotEmu 2.3.0、HandEra 330／3.5.2（ROM 0x03523000，DLP 1.2），隔離映像、無卡、防寫不適用。原版 `pilot-dlpsh -p /dev/pts/1 -c df` 與外層腳本均退出 0。見 hand-ref-run.log、hand-h36hb1pe/{bridge.log,ref.log,screen.png}。

從 bridge.log 第 25 行獨立讀取 ROM 2,064,380、RAM 8,388,608、可用 7,818,328 bytes，算得已用 570,280（6%）、合計 10,452,988、合計已用 2,634,660，均符合原版。回覆頁首為 `00 01 00 01`，SDK 的 more 非零，原版只要求卡 0。Rust 會要求下一頁，後續回覆未知，不據此修改解析或宣告通過。

第 28 行 EndOfSync 成功、第 29 行為主機 ACK，第 31 行起見 HTTP GET 回覆 BrokenPipeError（serial-bridge.py 第 41、86 行）。停止，未重試。PTY 已消失，127.0.0.1:8103 拒絕連線。離線 `python3 tools/test.py run trace --input target/m7-diagnostics/hand-h36hb1pe/bridge.log --json` PASS，退出 0，34 框、略過 0（hand-ref-trace.json、target/test-tools/trace-e_rtafdz）。本次用了較早的 PIM 腳本，未等待輪詢結束。現象符合[先前關閉時序實驗](m7-pim.md#brokenpipeerror-原因調查2026-12-27)，本次未直接觀察關閉瞬間。後續改用 PIM 已驗證的等待輪詢方式，須另取一次操作確認。四格仍為 UNVERIFIED。
