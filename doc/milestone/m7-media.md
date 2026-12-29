# M7 第四批媒體｜從 Palm Foto 備份取回 JPEG

## 核准關卡

**2026-12-29 使用者核准 M7 第四批計畫並指示「請開始整個流程」。** [第三批 PIM](m7-pim.md) 已經 PR #24 合併。依 [M7 分批提案](m7.md#分批提案)，本批從備份離線轉換單張照片。授權涵蓋 Phase 01 至 03，依下列條件推進，最終驗收另行辦理。

從 `8141b39bd0b4ac1665882d4905f1d53f491228f2` 建立 `codex/m7-media`。期初無已追蹤變更，`git ls-files --others --exclude-standard -- status.md` 僅列出 `status.md`。依 AGENTS.md「Local status.md in Harness checks」，保留本機副本 `target/m7-media/status.before.md`，SHA-256 為 `f31a639de909c756f30d6e87bae4c503959545030f63a35700463e2f0b41f503`。規劃只新增 `doc/milestone/m7-media.md`。實作前重核基準、工作樹、核准路徑與規劃檢查，禁止納管本機摘要。

## 使用情境與範圍

使用者已持有一份 Palm Foto 備份，斷線後執行 `pilot-link foto --convert trip.jpg.pdb --output trip.jpg`（短選項 `-c`），即可在看圖工具開啟照片。一次一檔，不需連接埠。只處理 type 和 creator 均為 `Foto` 的經典記錄庫，以內容判定格式。

對照 `G:\Reference\pilot-link-0.12.5\src\pilot-foto.c` 的建檔與轉換流程（約 567、624–632、699–732 行）。原版每筆略過 8 bytes，按索引順序串接，不重新編碼。Rust 限定原版寫出的 DBLK 子集，並要求明示新檔路徑。原版用庫名開檔，Rust 不採用庫名作為路徑，也不覆寫。相容性以 JPEG 內容為準，不要求相同訊息或多檔語法。

不含線上抓取、安裝、刪除、縮圖庫、Treo 專用格式、PalmPix、VFS、批次處理或影像修復。只檢查封裝及 JPEG 起訖標記，不保證偵測所有壓縮資料損壞。完整解碼由驗證工具執行。

## 驗收條件

1. Windows 與 Linux 使用 release 執行檔，從同一批單筆及跨筆備份取回可解碼的 JPEG。尺寸及畫面符合合成原圖，輸出與原圖、原版轉換結果三者逐位元組一致，保留中繼資料。
2. 使用者可指定含空格的輸出路徑。來源摘要不變，僅新增指定照片。既有目標、同一路徑、錯誤格式或截斷輸入均以非零狀態及可辨識的 stderr 錯誤結束，不改動既有檔案，不把不完整照片報成成功。
3. README 相容性清單列出可重現命令、支援格式、與原版的差異、兩平台結果及證據連結。驗收僅涵蓋這條備份流程。

## 實作計畫

1. **建立對照。** 自製有色塊與方向標記的 JPEG，用獨立於待測解析器的方式封裝成 PDB。記錄來源、產生方式、尺寸與摘要。以 0.12.5 的 `pilot-foto -c trip.jpg.pdb` 在隔離空目錄轉換，只用安全且固定的合成庫名。確認原版輸出等於原圖後才進入實作。若無法取得原版結果或格式不符，記為 UNVERIFIED 並停在此階段。
2. **實作與回歸。** 沿用 memos 的離線分派、大小上限與 `read_database`。逐筆驗證 `DBLK`、兩個零位元組及大端序 16 位元長度，實際載荷須吻合且不超過 4096 bytes。允許整塊結尾後有一筆空尾塊（原版依 EOF 結束讀取），拒絕中間空塊及空圖。驗完再以 `File::create_new` 建檔，寫入失敗回報並清理本次產生的殘檔，清理失敗須告知路徑。聚焦測試通過後才進入跨平台驗證。
3. **驗證與交付。** 完成下表、更新相容性清單及證據。每組完成後彙整結果、阻礙與下一步，依專案規則提交並推送。全部必要檢查及 Harness 回顧通過後交使用者驗收，驗收後才開 PR。

提議實作路徑限 `src/bin/pilot-link.rs`、`src/bin/foto/mod.rs`、`tests/foto.rs`、`README.md`、`doc/task/m7-media.md`。測試內建構小型樣本，完整照片及原始證據只留本機。若需改共用讀取器、相依套件或擴大範圍，先提請核准。

2026-12-29 補充核准限 `src/lib.rs` 的兩行模組宣告排序，以通過既有格式檢查。不變更模組內容或驗收條件。

## 驗證計畫

| 必要工作 | Windows GNU | Debian 13.8 WSL2（PilotLinkM1） |
| --- | --- | --- |
| 聚焦 CLI 回歸及既有 file、memos 測試 | UNVERIFIED | UNVERIFIED |
| 完整建置、測試與 release 建置 | UNVERIFIED | UNVERIFIED |
| release 離線轉換、原版比對、解碼及檔案保全 | UNVERIFIED | UNVERIFIED |

- 在根目錄執行 `cargo test --test foto`、`cargo test --test file --test memos`。涵蓋長短選項、缺參數、錯誤庫型或 creator、PRC、超限、壞標頭、長度不符、錯序造成的標記錯誤、缺尾、空尾塊及輸出衝突。測試庫名含路徑時只執行 Rust，檢查未產生額外檔案。
- 各平台執行 `cargo build --verbose`、`cargo test`、`cargo build --release --bin pilot-link`，確認 VFS 測試所需的本機 14238 埠空閒。另跑 `cargo fmt --check`。現有測試工具沒有 foto 專項，直接使用 Cargo。
- 兩平台共用一份已核實的原版二進位輸出作對照。至少測小於、等於及大於 4096 bytes 的有效 JPEG，可用合法 JPEG 註解段調整長度。逐檔比對內容、長度、SHA-256、解碼尺寸及方向，核對來源和目錄前後狀態。以既有目標、無效父目錄及截斷檔驗證失敗路徑。
- 起點為本機備份，提議不列模擬器、實機及讀卡機，不宣稱已驗證裝置擷取或原生 Linux。若需納入裝置，先重核矩陣，操作前逐次確認。記錄版本、平台、命令、退出碼、解碼工具及結果於 `doc/task/m7-media.md`，原始證據置於 `target/m7-media/`。缺項標為 UNVERIFIED，不以單元測試替代。
