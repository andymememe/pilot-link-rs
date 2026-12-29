# M7 第四批媒體

2026-12-29 使用者核准[計畫](../milestone/m7-media.md)及全流程。分支 `codex/m7-media`，基準 `8141b39bd0b4ac1665882d4905f1d53f491228f2`，實作前僅計畫和 `status.md` 未追蹤。依 AGENTS.md「Local status.md in Harness checks」核對期初副本及摘要一致，規劃檢查 PASS。核准變更限計畫、本紀錄、`src/bin/pilot-link.rs`、`src/bin/foto/mod.rs`、`tests/foto.rs`、`README.md`。證據根目錄為 `target/m7-media/`。

## Phase 01 原版離線對照

Status: Complete

Verification: `make -C /tmp/pilot-link-c.rVUbWk/source/src pilot-foto` PASS，`pilot-foto --version` 確認 0.12.5。Windows System.Drawing 以 `./target/m7-media/image.ps1` 產生 96×64 左紅右藍、左上白色方向標記。Debian 13.8 WSL2 PilotLinkM1 執行 `python3 target/m7-media/ref.py` PASS，退出 0。以 JPEG 註解補長度，獨立封裝 Foto/Foto 記錄，分目錄執行 `pilot-foto -c trip.jpg.pdb`。2048、4096（含空尾塊）、5120 bytes 三份輸出逐位元組等於原圖，來源未變。詳見 make.log、ref.log、各長度目錄下 original.jpg、trip.jpg.pdb、trip.jpg。無阻礙，可進入 CLI 實作。

## Phase 02 離線轉換與聚焦回歸

Status: Complete

基準 `5f97c3db411444cdebb47d3ca73a2cc901afcc35`，期初僅未追蹤的 status.md。變更限上述 CLI、foto 模組、測試與兩份里程碑文件。2026-12-29 使用者補充核准僅調整 `src/lib.rs` 的模組順序，處理基準既有的格式差異。首次 WSL 命令因 PATH 展開失敗未啟動 Cargo，改用固定 Linux PATH。

Windows GNU、Debian 13.8 WSL2 PilotLinkM1 各執行以下檢查。

Verification: `cargo fmt --check` PASS、`cargo test --test foto` PASS（1）、`cargo test --test file --test memos` PASS（5+3），退出 0。見 win-focus.log、linux-focus.log。涵蓋格式、邊界、CLI 參數、庫名隔離、拒絕覆寫及來源保全。可進入完整建置與發行驗證。

## Phase 03 發行版驗證

Status: Complete

2026-12-29 基準及受測程式版本 `6a2aa8030735a03c45647cbcca2edf19c867004d`，期初只有未追蹤的 status.md。本階段只更新 README.md、計畫及本紀錄。Windows GNU 與 Debian 13.8 WSL2 PilotLinkM1 各確認本機 14238 埠可用後依序測試。Linux 使用 `/tmp/pilot-link-m11.YDKEXM/{cargo,rustup}`、`CARGO_TARGET_DIR=/tmp/pilot-link-m7-target`。

Verification: `cargo build --verbose` PASS、`cargo test` PASS（各 72 項）、`cargo build --release --bin pilot-link` PASS，退出 0。見 win、linux 各自的 -build.log、-test.log、-release.log。函式庫仍有 47 項編譯警告。

Verification: `python target/m7-media/check.py target/release/pilot-link.exe` PASS、`./target/m7-media/decode.ps1` PASS，Linux `python3 target/m7-media/check.py /tmp/pilot-link-m7-target/release/pilot-link` PASS，皆退出 0。見 win-runtime.log、linux-runtime.log、decode.log。以各平台 release 執行 `foto --convert trip.jpg.pdb --output "win32 photo.jpg"` 或 Linux 的 `linux photo.jpg`，4096 使用 -c。每份成功退出 0，與原圖及原版逐位元組相同。System.Drawing 和 GdkPixbuf 各解碼三份，皆為 96×64，左上白、左紅、右藍。

| JPEG bytes | 原圖、原版與兩平台輸出的 SHA-256 |
| --- | --- |
| 2048 | `e60183e524ad8d8e019f8426af7973250c794e050db732b34b216fc62ddd544e` |
| 4096 | `7afb3bb1c30030faad212e8cbc692b75971d44ecaf39eb38a0d4f47d03eac4e6` |
| 5120 | `d5a3247e07303d8a5e87be751895373a1b8cf7e0549cbffa51ec82e174f906fa` |

既有目標、來源同路徑、父目錄不存在、輸入截斷共 24 次皆退出 1 且 stderr 有訊息。逐次比對目錄及檔案，僅新增指定照片。另於 Linux 執行 `python3 target/m7-media/limit.py` PASS（limit.log），限制檔案 1024 bytes，5120 bytes 轉換退出 1，回報 EFBIG，殘檔已清除，來源不變。

本批限離線合成備份，未操作裝置。CLI 只檢查 JPEG 起訖標記，無法保證內部壓縮資料完整。待使用者驗收後再開 PR。
