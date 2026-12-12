# M4 資料庫擷取與備份

2026-12-12 提案，待核准。分支 `codex/m4-database-backup`，基準為 M3 合併提交 `b98d4955f46722c45663619a246d207f58b9682d`。依賴 [M3 的跨平台唯讀 HotSync](../task/m3-read-only-hotsync.md)。

## 目標與範圍

讓 Windows 與 Linux 使用者透過 Direct Serial 擷取 card 0 RAM 中的具名資料庫，或一次備份符合條件的資料庫。記錄庫輸出 PDB，資源庫輸出 PRC。以 pilot-link 0.12.5 的 `pilot-xfer -f`、`-b` 和 `pilot-file` 作為對照。

提議沿用 `pilot-link list` 的連接埠、每道命令逾時及最高鮑率選項。兩個命令皆指定尚不存在的輸出目錄。

```text
pilot-link fetch --port COM13 --name MemoDB --output ./memo-01
pilot-link backup --port /dev/pts/1 --output ./backup-01
```

- `fetch` 精確比對 Palm 名稱。找不到、無法無損表示或比對不唯一時明確失敗。批次備份與檔頭保留原始名稱位元組。
- `backup` 依原版預設略過系統 creator、a68k 和 Unsaved Preferences。另列出 M4 未支援的 PQA。逐項說明略過原因，結尾列出成功、略過和失敗數。選入後若無法完整讀取，整批失敗。不得靜默省略私密記錄或把讀取錯誤算作略過。
- 不主動變更裝置資料、設定或同步日誌。允許 Palm 自身更新 HotSync 狀態。ROM、VFS、安裝與還原、同步合併、更新既有備份、其他傳輸和完整原版 CLI 相容性留待後續。

## 核准關卡

本輪僅新增 `doc/milestone/m4-database-backup.md`。起始未追蹤項目 `.codegraph/.gitignore`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md` 原樣保留。使用者核准計畫、輸出與篩選規則及驗證矩陣後才開始實作。

提議以兩組模擬器為必要矩陣。M3 實機 HandEra 330／Palm OS 3.5.3（Windows COM8、Debian WSL2 橋接，9600 baud）可能包含私人資料，列為選測。若要納入，先確認可讀取的測試資料、儲存位置及保留方式。本提案不授權擷取實機私人資料、變更驅動或覆寫檔案。

擬核准實作路徑為 `src/protocol/dlp.rs`、`src/protocol/padp.rs`、`src/lib.rs`、`src/palm_file.rs`、`src/bin/pilot-link.rs`、`README.md` 和 `doc/task/m4-database-backup.md`。測試置於對應模組。若需新增相依套件、擴大路徑或改變資料保全條件，先補核准。

## 驗收條件

1. 兩平台均能以 `fetch` 各取一份非空記錄庫和資源庫。原版工具可開啟並讀出所有項目，與同一快照的原版擷取結果及已知測試內容相符。
2. 兩平台均能以 `backup` 一次產出完整的預期集合。每個檔案通過內容比對，每個未輸出項目可由清單與篩選規則解釋。Palm 正常結束 HotSync，接著能在同一端點再次列舉。
3. 在第二個資料庫傳輸途中中斷，或指定已有備份的目錄，CLI 均回報失敗且舊備份檔名與內容完全不變。未完成的備份可識別，使用新目錄重試可成功。

## 核准後的實作順序

1. **建立對照資料。** 在可拋棄的模擬器副本預置自製 PDB、PRC，包含多筆、跨 PADP 分段、非空應用資訊和不同資源 ID。確認兩種庫均在 RAM 且符合篩選規則。從相同起始快照分別跑原版列舉、擷取與備份，記錄預期清單、欄位及內容摘要。對照參考樹 `src/pilot-xfer.c` 的 `palm_backup`、`palm_fetch_internal` 和 `libpisock/pi-file.c` 的 `pi_file_retrieve`。缺少任一種樣本時對應驗證維持 `UNVERIFIED`。
2. **讀取資料庫。** M3 的 `list_ram_databases` 消耗工作階段並結束同步。抽出共用列舉與收尾流程，保留公開介面，在同一連線內唯讀開庫、讀取數量與資訊區塊、按索引取得記錄或資源、關庫，最後執行一次 EndOfSync。核對分塊偏移與結尾，遵守 PADP 單次回應上限。截短、無進展或數量不符均失敗，保留首個錯誤並限時釋放連線。
3. **產生檔案並接通 fetch。** 依 Palm 大端序編碼檔頭、索引、資訊區塊與內容。檢查長度、項目數與偏移溢位。先以獨立已知位元組驗證，再讓原版工具讀取 CLI 產物。
4. **接通 backup 並保護舊資料。** 兩命令共用輸出流程。驗證父目錄與重導向，安全編碼檔名，拒絕路徑逸出、保留名稱及大小寫碰撞。排他新建目錄與檔案，先建立未完成標記，所有檔案寫入、同步至磁碟及 EndOfSync 成功後才移除標記並宣告成功。失敗回報位置，不清理既有目錄。退出碼沿用成功 0、操作失敗 1、用法錯誤 2。README 說明重試、略過政策及私密資料風險。
5. **完成矩陣。** 每個可驗證增量將版本、命令、結果、剩餘工作與阻礙記入同名 task 文件，與變更一併提交並推送分支。交付前檢查差異與 harness 紀錄，提交證據供使用者驗收。驗收後才開 PR。

## 驗證計畫

| 主機與串列路徑 | 模擬器 | 機型與系統 | 必測流程 | 狀態 |
| --- | --- | --- | --- | --- |
| Windows GNU，SerialLoom 橋接 COM7，CLI COM13 | CloudpilotEmu 2.3.0 | HandEra 330／Palm OS 3.5.2 | 單庫 PDB、單庫 PRC、批次、失敗保全、重連 | UNVERIFIED |
| Debian 13.8 WSL2，Linux PTY | CloudpilotEmu 2.3.0 | HandEra 330／Palm OS 3.5.2 | 單庫 PDB、單庫 PRC、批次、失敗保全、重連 | UNVERIFIED |

- **單元與回歸。** 先測 DLP 回應、空庫、零長記錄、分段邊界、重複索引、錯誤收尾、PDB／PRC 偏移、非法檔名及目錄碰撞。以可拋棄目錄注入寫入與 EndOfSync 失敗。保留 M3 列舉、取消和重連回歸。
- **建置與整合。** 兩平台均從儲存庫根目錄執行 `cargo build --verbose`、`cargo test` 及 CI 的 `cargo test --verbose`，記錄工具鏈、提交、命令及結果。各列用實際 CLI 驗證 Palm 取消、橋接斷線和同埠重試。逐檔核對失敗前後舊備份的相對路徑和 SHA-256，另確認未完成標記與退出碼。
- **內容與驗收證據。** 用原版 pilot-file 讀取兩平台產物，逐庫核對名稱、類型、creator、版本、旗標、AppInfo／SortInfo、項目數及順序。記錄比對 UID、屬性、類別，資源比對類型與 ID，逐項核對長度及內容 SHA-256。原版未保留的欄位另以樣本核對。列明時間、暫態旗標或填充差異的原因，未解釋差異不得判定通過。只提交非敏感摘要，不提交 ROM、快照或私人資料。兩列均通過才具備完整矩陣證據，使用者驗收另行記錄。
