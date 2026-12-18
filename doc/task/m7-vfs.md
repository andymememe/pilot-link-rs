# M7 第二批 VFS 交接與進度

## 2026-12-18 開發前交接

使用者已核准[第二批計畫](../milestone/m7-vfs.md)（`9c2ee2d9d08212d49f405bed6a09607064121aa8`），指定下一個 session 開發。Phase 04 尚未開始，Phase 05、06 待前階段條件達成。沒有進行中的測試或模擬器操作。第二批尚未驗收。

- 在 `G:\Rust\pilot-link-rs` 的 `codex/m7-vfs` 繼續。首批已合併至 `master`（`333389d`）。本次交接僅更新 `doc/milestone/m7-vfs.md`、新增 `doc/task/m7-vfs.md`。原計畫的 harness-validator planning 提案檢查通過。
- 開始前讀取 `AGENTS.md` 與核准計畫，執行 `git status --short --branch` 和 `git log -2 --oneline` 核對交接提交。保留既有未追蹤的 `.codegraph/`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md`。記下實作前 HEAD、既有變更與本次增量的確切路徑。

## Phase 04 起點

1. 先查 `G:\Reference\pilot-link-0.12.5` 的 `src/pilot-xfer.c`、`libpisock/dlp.c` 和 `include/pi-dlp.h`。對照 [首批環境與證據](m7.md) 還原連線。核對 `dlp_VFSFileRead` 回覆後的資料讀取，以及 PADP 交易編號固定與恢復，實測 Serial 與 NetSync。
2. 按計畫製作可丟棄的合成卡副本與隔離快照。先驗證掛卡，再用原版列舉及取回。兩平台的 HandEra 330／3.5.2、Sony CLIÉ T615C／4.1、Tungsten T／5.0 共六格 VFS 基準均為 `UNVERIFIED`。逐格在本文件追加命令、結果及證據位置。ROM、快照、卡映像和原始封包留在本機。
3. 六格基準可重現且傳輸可行後才進入 Phase 05。必要機型無法掛卡、原版基準無法建立、需更動傳輸架構或縮減矩陣時，保留證據，先向使用者提出調整方案，暫停受影響的工作。

每個可驗證增量連同本紀錄提交並推送 `codex/m7-vfs`。依核准計畫完成 Phase 06 技術驗證及 harness 審查後，交由使用者驗收，驗收後才送 PR。
