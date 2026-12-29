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
