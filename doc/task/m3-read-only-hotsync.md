# M3 進度與驗證紀錄

使用者於 2026-12-12 核准 [M3 計畫](../milestone/m3-read-only-hotsync.md)並指定 Windows 實機為 HandEra 330 接 `COM8`。起點為 `396baabb1a1125270e6595fb16e9fae9a6a52d80`，分支 `codex/m3-read-only-hotsync`。實作前的新增規劃文件為 `doc/milestone/m3-read-only-hotsync.md`，其餘既有未追蹤檔案見計畫。核准的實作路徑為 `src/protocol/serial.rs`、`src/protocol/padp.rs`、`src/protocol/dlp.rs`、`src/bin/pilot-link.rs`、`README.md` 及本紀錄。

| Phase | Status |
| --- | --- |
| Phase 01 原版 Direct Serial 對照 | Complete |
| Phase 02 Rust 唯讀 DLP 與 CLI | Pending |
| Phase 03 雙平台模擬器與實機驗證 | Pending |

## Phase 01 原版 Direct Serial 對照

Status: Complete

- Verification: `validate_harness.py --stage planning --proposed doc/milestone/m3-read-only-hotsync.md --allow doc/milestone/m3-read-only-hotsync.md --plan doc/milestone/m3-read-only-hotsync.md --json --strict` PASS。規劃檔範圍與章節檢查無發現。
- Verification: `pilot-xfer -p serial:/dev/pts/2 -l` PASS。於 Debian 13.8 WSL2 的獨立 CloudpilotEmu 2.3.0 工作階段操作 HandEra 330／Palm OS 3.5.2。基線 ROM 雜湊為 `3ab421d2cdff39736289ce86d52a2319b1ac9d58f96b092b4e683caf2a506674`，與 M2 相同。原版 0.12.5 列出 12 筆 RAM 資料庫。主機輸出、封包及畫面保存於該 Debian 環境的 `/tmp/pilot-link-m3.zrc9h4i3`。
- 原版第一個 DLP 要求使用 PADP 交易 `01`，一般命令間隔為 2，回應與其要求使用相同交易。`ReadSysInfo` 回傳 ROM `03523000`、DLP 1.2，接續 `OpenConduit`。`ReadDBList` 要求使用第 0 張卡及 `a0`（RAM、批次），回應的下一次查詢索引為 `0054`。原版繼續查詢並收到 `0005`（查無後續資料庫），接著寫同步日誌，再以 `EndOfSync` 狀態 `0000` 結束。M3 Rust 的命令範圍省略同步日誌。
