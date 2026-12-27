# M7 第三批 PIM｜離線匯出 Memo Pad

## 核准關卡

**2026-12-27 使用者核准本計畫並指示「開始整個流程」。** [第二批 VFS](m7-vfs.md) 已驗收並經 PR #23 合併。依 [M7 分批提案](m7.md#分批提案)，第三批交付經典 MemoDB 的唯讀匯出。授權涵蓋 Phase 01 至 03，須依序滿足下列推進條件。裝置操作仍須逐次確認，最終驗收另行辦理。規劃變更限 `doc/milestone/m7-pim.md`。

2026-12-27 從與遠端 master 一致的 `85031330ded85d5e863a33d78d90166cb9c8af9b` 建立 `codex/m7-pim`。期初無已追蹤變更，唯一未追蹤檔 `status.md` 的 SHA-256 為 `9228c557fc6d5809992918c69361d6549ef8849dc684cf508b563b55d5c2a36b`，本機副本在 `target/m7-pim/status.before.md`。不修改或納管此檔。實作前另記當時基準、核准路徑及工作樹狀態。

## 使用情境與範圍

使用者以既有 `fetch` 或備份取得 `MemoDB.pdb`，斷線後執行下列命令，在標準輸出讀取依原順序排列的備忘錄，可自行保存結果。匯出本身不開啟連線、不建立檔案。

```text
pilot-link memos --file MemoDB.pdb
pilot-link memos -f MemoDB.pdb
```

- 以 pilot-link 0.12.5 的 `src/pilot-memos.c`、`libpisock/memo.c` 和 `libpisock/pi-file.c` 為對照。只接受經典 Memo Pad 記錄庫（MemoDB、DATA、memo，記錄格式 memo_v1），依內容辨識。重用 `read_database`、既有檔案大小限制及 CLI 錯誤處理。
- 沿用原版預設的 mbox 文字排列。主旨為方括號包住的 AppInfo 分類名稱、空格及首行前 40 bytes，達 40 即加 `...`。正文保留換行及完整首行，去掉記錄結尾 NUL，依原版再加換行。這是文字匯出，不保證郵件軟體可無損匯入。
- 首版只接受可列印 ASCII，正文另允許 LF 與 Tab。分類名稱及主旨不得引入額外標頭。遇不支援的輸出文字須報錯，不猜測中文或其他地區編碼。合成樣本以外不使用個人資料。
- 略過已刪除及私人記錄，後者是相對原版離線模式的刻意差異。不把有效記錄的分類 8–15 誤當封存旗標。錯誤訊息不得包含正文。空庫或全部略過時成功且無輸出。
- 本批不含直接連機匯出、分類或標題篩選、分檔、匯回、刪除、其他 PIM 或新版 MemosDB。沿用既有傳輸及備份行為，不擴充硬體支援。

## 驗收條件

1. Windows 與 Linux 的 release 執行檔均能從合成備份及矩陣中擷取的檔案離線匯出。兩種選項結果等價。逐筆核對筆數、順序、分類、主旨與完整正文，無重漏，無私人內容。僅正規化原版動態時間欄及平台文字換行，私人記錄差異另列。
2. 錯庫、損壞、未終止的文字及不支援編碼均回傳非零，診斷寫入 stderr。即使末筆才出錯，stdout 也不得留下前幾筆。輸出串流失敗須回報失敗，已送出的位元組無法撤回。
3. 匯出前後來源 SHA-256 和輸入目錄清單相同。README 相容性清單列明已驗命令、格式、平台、機型、隱私與編碼差異，使用者能照例重現。

## 實作計畫

| 階段 | 可交付結果 | 推進條件 |
| --- | --- | --- |
| Phase 01　建立原版對照 | 在隔離快照建立可辨識的合成備忘錄，確認兩機型的庫識別、AppInfo、記錄結尾與可擷取性。保存同檔原版 `pilot-memos -f` 輸出、輸入摘要及逐筆預期表。 | 先確認一般、多行、重名、不同分類及私密樣本的預期差異。若機型、資料格式或原版工具不可用，列出缺口，變更範圍前重新核准。 |
| Phase 02　交付離線命令 | 加入命令分派、說明與離線讀取。先驗證全部可匯出記錄，再輸出。以合成資料測試成功及拒絕路徑。 | 通過聚焦測試及同檔原版比對，既有 file 行為不變。 |
| Phase 03　跨平台驗收 | 完成下列矩陣及完整回歸，更新相容性清單與證據。 | 技術驗證與 Harness 審查分列，交使用者驗收後才開 PR。 |

實作路徑為 `src/bin/pilot-link.rs`、`src/bin/memos/mod.rs`、`tests/memos.rs`、`README.md` 和 `doc/task/m7-pim.md`。測試內建立最小合成資料。每個測試群完成後在交接文件彙整結果、阻礙與下一步，依專案規則提交並推送。原始證據只留本機。

## 驗證計畫

**單元與回歸。** 從根目錄執行 `cargo test --test memos`、`cargo test --bin pilot-link`、`python tools/test.py run file --json`。覆蓋空正文、尾端換行、39／40／41 bytes、相同標題、分類 0／8／15、已刪除及私人記錄、錯誤 AppInfo、內嵌或缺失 NUL、非 ASCII、PRC、截斷、超限、缺檔、重複參數及誤傳連線選項。檢查退出碼及兩條輸出串流。危險或損壞輸入只測 Rust。

**整合與建置。** Windows GNU 與 Debian 13.8 WSL2（PilotLinkM1）各跑 `cargo build --verbose`、`cargo test`、`cargo build --release --bin pilot-link`。Linux 的 Python 命令用 `python3`。兩平台以相同合成檔執行 release，捕捉原始 stdout 並與原版及預期表對照，另驗證輸出失敗。保留原始輸出，正規化不得移除正文空白或變更記錄界線。

**使用者流程。** 提議沿用首批兩種連線，覆蓋 Palm OS 3.x 和 4.x。每格從隔離快照開始，確認合成資料後以 `list`、`fetch` 擷取，結束連線，再用兩種選項匯出同檔並依驗收條件核對。原版可在 Linux 讀取摘要相同的副本。四格均為必要提案，未沿用舊批結果。

| CloudpilotEmu 2.3.0 | Windows GNU | Debian WSL2 |
| --- | --- | --- |
| HandEra 330／3.5.2 | Edge、SerialLoom COM7 ↔ COM13，UNVERIFIED | Chromium、Linux PTY，UNVERIFIED |
| Sony CLIÉ T615C／4.1 | Edge 代理、NetSync，UNVERIFIED | Chromium 代理、NetSync，UNVERIFIED |

此批驗證聚焦離線格式，提議不列 OS 5、實機及讀卡機。涉及裝置操作依專案規則事前逐次確認，異常即停，不自動重試。缺格或缺基準標為 UNVERIFIED，不自行替換機型或縮減矩陣。

每格記錄 Git 版本、平台、模擬器、機型、OS、命令、退出碼、來源摘要、差異及本機證據路徑。通過全部必要檢查後仍待使用者驗收，第三批完成不代表整體 M7 結案。
