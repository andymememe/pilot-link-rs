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

## Phase 04　HandEra 原版基準受阻（2026-12-18）

Status: Blocked。分支 `codex/m7-vfs`，增量前 HEAD `c2d8e13f8906ea62b85ff402bd9936985801a3dd`，既有四項未追蹤內容同上。本次只改 `doc/task/m7-vfs.md`。核准計畫不變，harness-validator planning 以原計畫單檔 --proposed、--allow、--strict 複核 PASS。無執行中的測試。

- 原版 0.12.5 的 pilot-xfer.c 先枚舉磁碟區，依標籤或 cardN 選取，目錄迭代至錯誤或空頁。取檔唯讀開啟、查大小、每次最多 65536 bytes、關閉。dlp.c 的 VFSFileRead (0x47) 固定 PADP txid，DLP 回覆後另以 pi_read 累積至滿額或非正值，解除固定時 padp.c 遞增 next_txid，到 0xfe 回 1。尚未實測讀檔交易。
- 本機 `wsl -d PilotLinkM1 -- bash target/m7-vfs/card.sh` 在新目錄以 dosfstools 4.2、mtools 4.0.48 建 8 MiB FAT M7CARD。重建請另用空目錄。PALM/EMPTY 空目錄，PALM/PAGES/F0000.TXT 至 F0255.TXT 各 0 bytes。PALM/zero.bin 0 bytes，SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。PALM/sample.bin 為 `bytes(range(256))*512+b"\0"`，131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`，mtype 讀回相符。兩份掛卡副本 SHA-256 均為 `554937e831f69bcadf5f1f1c00d23dc73bc987010b9d95417f61f95d704cb19e`。
- Debian WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／3.5.2、Serial PTY。每次以新瀏覽器載入 target/m4/fixture.bin。執行 `wsl -d PilotLinkM1 -- python3 target/m7-vfs/run.py fetch`（掛卡，/tmp/pilot-link-m5.mzzhau60）、參數換成 `none`（無卡，/tmp/pilot-link-m5.3xa61c9d）。初次掛卡列舉在 /tmp/pilot-link-m5.s926vmur。各目錄保留 bridge.log、refroot.log、screen.png，取檔另有 reffetch.log。腳本與映像只留本機 target/m7-vfs/。
- 原版 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer -p <PTY> -D / -l` 掛卡兩次、無卡一次均退出 0，顯示 Not ready reading drive C，未列出卡。掛卡後重連 `pilot-xfer -p <PTY> -D /M7CARD/PALM -f sample.bin` 退出 0，報路徑不存在，未產生檔案。模擬器 isCardMounted 分別為 true、false，四次 0x55 均回 0xd5、錯誤 0x0002（pi-dlp.h 的 dlpErrIllegalReq）。本快照拒絕磁碟區列舉，尚不能證明客體 OS 已掛載檔案系統。
- 此格原版基準 FAIL。Windows HandEra、兩平台 Sony 與 Tungsten 五格未測，六格 VFS 技術驗證均 UNVERIFIED。建議待使用者核准後先試 Sony T615C Serial 替代兩格 HandEra 正向流程，保留 HandEra 作不支援錯誤案例。Sony Serial 可行性未驗證。未改矩陣。待確認後續 Phase 04，仍須確認兩傳輸分段、短讀與下一命令。Phase 05、06 未開始，未改 Rust、未跑 Cargo、未做完工審查或驗收。
## Phase 04　Serial 替代條件核准

Status: In progress。起點 `49ada7614f958bb813aba59d69c91a98e6a75268`，分支與四項既有未追蹤內容不變。本增量限 `doc/milestone/m7-vfs.md`、`doc/task/m7-vfs.md`。使用者同意 Sony Serial 先通過原版基準才替代 HandEra 兩格，保留六格正向與 HandEra 拒絕案例。規劃單檔 harness-validator --stage planning --proposed doc/milestone/m7-vfs.md --allow doc/milestone/m7-vfs.md --plan doc/milestone/m7-vfs.md --strict PASS。接續在本機 target/m7-vfs/ 隔離副本測原版，假設拒絕與裝置 DLP 實作有關，若 Sony 同樣回 0x0002 則不能僅靠換機解決。尚未確認替代可行。
