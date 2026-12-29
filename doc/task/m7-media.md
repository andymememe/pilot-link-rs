# M7 第四批媒體

2026-12-29 使用者核准[計畫](../milestone/m7-media.md)及全流程。分支 `codex/m7-media`，基準 `8141b39bd0b4ac1665882d4905f1d53f491228f2`，實作前僅計畫和 `status.md` 未追蹤。依 AGENTS.md「Local status.md in Harness checks」核對期初副本及摘要一致，規劃檢查 PASS。核准變更限計畫、本紀錄、`src/bin/pilot-link.rs`、`src/bin/foto/mod.rs`、`tests/foto.rs`、`README.md`。證據根目錄為 `target/m7-media/`。

## Phase 01 原版離線對照

Status: Complete

Verification: `make -C /tmp/pilot-link-c.rVUbWk/source/src pilot-foto` PASS，`pilot-foto --version` 確認 0.12.5。Windows System.Drawing 以 `./target/m7-media/image.ps1` 產生 96×64 左紅右藍、左上白色方向標記。Debian 13.8 WSL2 PilotLinkM1 執行 `python3 target/m7-media/ref.py` PASS，退出 0。以 JPEG 註解補長度，獨立封裝 Foto/Foto 記錄，分目錄執行 `pilot-foto -c trip.jpg.pdb`。2048、4096（含空尾塊）、5120 bytes 三份輸出逐位元組等於原圖，來源未變。詳見 make.log、ref.log、各長度目錄下 original.jpg、trip.jpg.pdb、trip.jpg。無阻礙，可進入 CLI 實作。

## Phase 02 離線轉換與聚焦回歸

Status: Complete

基準 `5f97c3db411444cdebb47d3ca73a2cc901afcc35`，期初僅未追蹤的 status.md。變更限上述 CLI、foto 模組、測試與兩份里程碑文件。2026-12-29 使用者補充核准僅調整 `src/lib.rs` 的模組順序，處理基準既有的格式差異。首次 WSL 命令因 PATH 展開失敗未啟動 Cargo，改用固定 Linux PATH。

Verification: Windows GNU、Debian 13.8 WSL2 PilotLinkM1 各執行 `cargo fmt --check` PASS、`cargo test --test foto` PASS（1）、`cargo test --test file --test memos` PASS（5+3），退出 0。見 win-focus.log、linux-focus.log。涵蓋格式、邊界、CLI 參數、庫名隔離、拒絕覆寫及來源保全。可進入完整建置與發行驗證。
