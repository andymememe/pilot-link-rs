# M7 第二批　唯讀瀏覽擴充卡與取回檔案

## 核准關卡

**2026-12-18 使用者已核准計畫 `9c2ee2d`，開發自下一個 session 開始。** 見[交接與進度紀錄](../task/m7-vfs.md)。[首批](m7.md) 已驗收並合併（PR #20）。本批接續[首批紀錄](../task/m7.md)的 Phase 03。規劃基準為 `333389d85e637a6b7dd8c078ab840d9a7b0f43d1`，分支為 `codex/m7-vfs`。規劃只新增 `doc/milestone/m7-vfs.md`。既有未追蹤的 `.codegraph/`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md` 保留。

核准範圍包含以下驗收條件、矩陣及 Phase 04 至 06 的銜接方式。通過規劃檢查後才開始 Phase 04。若必要機型無法掛卡、原版無法建立基準，或需更動傳輸架構、縮減矩陣，先提交證據與調整方案，待確認後再繼續受影響的工作。此批不決定 M7 其餘批次或整體發行範圍。

## 使用情境與界線

使用者在 Windows 或 Linux 先找出卡片，再瀏覽一層目錄，最後把指定檔案取回至全新的本機目錄。提議沿用既有命令及原版 `pilot-xfer --vfsdir`（`-D`）的用途。以下以合成卡標籤 M7CARD 示範，每次命令使用獨立 HotSync 工作階段。

```text
pilot-link list --port COM13 --vfsdir /
pilot-link list --port COM13 -D /M7CARD/PALM
pilot-link fetch --port COM13 -D /M7CARD/PALM --name sample.bin --output ./m7-copy
```

根路徑列出磁碟區，卡名後的路徑指定卡內目錄。`--name` 只接受單一檔名。本批以唯一 ASCII 卡名與路徑為限，無法唯一定位時拒絕操作。沿用既有輸出目錄防護及未完成標記，取回原始位元組。未指定 `-D` 時維持 RAM 流程。不含卡片寫入、刪除、遞迴備份、格式轉換、實機或新增傳輸方式。

## 驗收條件

1. 兩平台的使用者都能從根清單找到測試卡，進入卡根及子目錄，辨認檔案與目錄。名稱、類型與合成清單及原版一致。使用者核准原版列舉崩潰的案例以合成卡內容及封包為準，Rust 仍須完整列舉，跨頁無遺漏或重複，空目錄可辨認。
2. 使用者能分別取回空檔和跨多次讀取的二進位檔。長度與 SHA-256 均符合已知來源及原版取回結果。重連後能再次列目錄，卡上樹狀清單與各檔內容不變。
3. 無卡、路徑不存在、傳輸中斷及輸出衝突均有明確結果。空卡槽可回報無磁碟區，取檔失敗須以非零狀態結束，既有資料保持不變，殘檔不得標成成功。使用者可從 README 查到重跑方式、支援組合及與原版的差異。

## 實作計畫

### Phase 04　建立可重現的讀卡基準

從本機 pilot-link 0.12.5 的 `src/pilot-xfer.c`、`libpisock/dlp.c` 和 `include/pi-dlp.h` 核對磁碟區選擇、目錄迭代終點、檔案大小、讀取及關閉流程。原版 `dlp_VFSFileRead` 在 DLP 回覆後另讀資料，並對 PADP 暫時固定交易編號。先在兩種傳輸核對封包邊界、短讀及下一命令的交易編號，確認現有 Rust 工作階段能否承接。

使用可丟棄的快照及合成卡副本，預建空目錄、足以跨頁的目錄、零位元組檔和 131073 位元組固定內容檔。記錄產生方式、路徑、長度及摘要。逐格確認掛卡、原版列舉與取回，保留實際命令、結果與分段證據。原版可在另一主機對相同映像及機型建立基準，須註明來源。每格均有可重現基準且傳輸可行後進入 Phase 05。

### Phase 05　完成唯讀命令

先在 `src/protocol/dlp.rs` 與 `src/bin/pilot-link.rs` 沿用既有工作階段與參數解析，完成磁碟區及目錄列舉。再加入唯讀開檔、分段取回、核對長度、關閉及結束同步。拒絕無進展的迭代、超長回覆及提早結束。失敗時釋放可關閉的控制代碼，無法恢復的連線直接結束。每項增量附聚焦測試，透過正常 CLI 完成列舉及取回後進入 Phase 06。

### Phase 06　重測與交付

完成下列發行版矩陣，更新 `README.md` 相容性清單。每個可驗證增量在 `doc/task/m7-vfs.md` 記錄基準、實際路徑、結果、證據位置、阻礙與下一步，連同變更提交並推送本分支。僅提交可公開摘要。完成技術檢查及 harness 審查後交使用者驗收，驗收後才送 PR。

## 驗證計畫

**單元與回歸。** 用合成回覆測試空頁、跨頁、重複游標、截斷、分段、零進展、逾時及關閉順序。測試重名卡、路徑穿越、既有輸出、連結、失敗標記、參數衝突和未帶 `-D` 的 RAM 行為。核對請求序列只使用唯讀卡操作。先跑聚焦測試，再於 Windows GNU 與 Debian 13.8 WSL2（PilotLinkM1）各跑 `cargo test`、`cargo build --verbose`、`cargo build --release --bin pilot-link`。PR 的 Ubuntu CI 依 rust.yml 執行 `cargo build --verbose` 與 `cargo test --verbose`。

**整合與使用者流程。** 使用者核准 HandEra 持續拒絕 VFS 列舉時，以 Sony T615C Serial 通過原版基準後替代兩格正向流程，保留 HandEra 為不支援案例。使用者另核准試用其他 Palm OS 4.x ROM 的 Serial 連線，以及具備 SimSlotDrvr／HostFS 的 Treo 650 替代 Tungsten T。兩者均須先通過上述原版基準，仍須六格正向測試。每格用 release CLI 執行根清單、卡根、跨頁及空目錄、兩種取檔、缺檔、既有輸出拒寫、重連與來源複核。每平台另測無卡及中途斷線，確認重新連線可用。

| 模擬器 | 機型／Palm OS | Windows GNU | Debian WSL2 |
| --- | --- | --- | --- |
| CloudpilotEmu 2.3.0 | HandEra 330／3.5.2 → Sony CLIÉ T615C／4.1 或其他 4.x ROM（條件如上） | Edge、SerialLoom COM7 ↔ COM13 | Chromium、Linux PTY |
| CloudpilotEmu 2.3.0 | Sony CLIÉ T615C／4.1 | Edge 代理、NetSync | Chromium 代理、NetSync |
| Palm OS Simulator | Tungsten T／5.0 → Treo 650（候選） | NetLib 回環 | Wine 32 位元、NetLib 回環 |

**成果判定。** 六格初始均為 `UNVERIFIED`。逐格記錄版本、平台、模擬器、機型、OS、掛卡方式、命令、退出碼、清單差異、摘要與重連結果。所有必要格及技術檢查通過後才能宣告完整技術驗證。首批 RAM 成績無法證明 VFS 可用，模擬器缺少掛卡能力時仍列為 `UNVERIFIED`。
