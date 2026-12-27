# 測試操作指南

新開 Codex 工作階段或用 Oh My Pi 搭配 Local LLM 時，從儲存庫根目錄讀取 [AGENTS.md](../AGENTS.md)，再依本頁選測。若工具沒有自動載入專案指示，可直接貼上這段話：

> 請先讀取根目錄的 AGENTS.md 和 tools/README.md。依這次改動選擇並執行適用的本機測試，回報命令、結果及未驗證範圍。不要操作實機或讀卡機。

## 選擇測試

在 Windows PowerShell 或 Linux 終端機切換至含有 `Cargo.toml` 的專案根目錄。先用 `cargo --version` 和 `rustc --version` 確認 [Rust 工具鏈](../rust-toolchain.toml) 可用。首次建置可能需要下載依賴。

工具只用 Python 3.9 以上的標準函式庫。Windows 用 `python`，Linux 將下列命令的 `python` 換成 `python3`。先執行 `python tools/test.py list` 查看可用項目。自動化可在 list 或 run 後加 `--json`。

| 工作情境 | 從根目錄執行 | 實際檢查 |
| --- | --- | --- |
| PDB／PRC 離線檢視 | `python tools/test.py run file` | `cargo test --test file` |
| VFS 命令列與本機模擬對端 | `python tools/test.py run vfs --json` | `cargo test --test vfs` |
| 共用程式碼或不確定影響範圍 | `python tools/test.py run quick` | `cargo build` 成功後執行 `cargo test` |
| 既有 m130 串列紀錄 | `python tools/test.py run trace --input "path/to/trace"` | 離線檢查 SLP 框，不需要 Cargo |
| 修改本工具 | `python tools/test_tools.py -v` | 以隔離目錄驗證 CLI、錯誤處理與合成封包。需要 Cargo 和空閒的 14238 埠。 |

先跑相關測試，再依專案要求補齊完整測試及各平台建置。VFS 測試需要空閒的 `127.0.0.1:14238`，請勿與 `net-wakeup.py` 同時執行。若埠被占用，回報阻礙，不要終止其他程序。

## 離線 trace 格式

指定 UTF-8 文字檔。以下是可另存為檔案的合成範例，預期一個框通過。

```text
host to Palm: be ef ed 01 02 02 00 05 01 a5 01 00 00 01 41 6b 72
```

工具分別串接 `host to Palm:` 與 `Palm to host:` 的十六進位資料，忽略其他紀錄。格式錯誤回報行號，框錯誤回報方向與從零起算的位元組位置。比照原 m130 腳本，首次遇到該方向 type 2 且資料開頭為 01 之前，略過 CRC 錯誤的空 type 3 框並列出數量。只有略過框或沒有資料時無法驗證。通過僅代表框長、標頭與 CRC 檢查通過，不代表 HotSync 完整。

## 判讀與交接

逐條記錄平台、Git 版本、實際命令與退出碼。PowerShell 可立即查看 `$LASTEXITCODE`，Linux shell 可查看 `$?`。以下為 run 的退出碼。

- **0 PASS**　指定工作成功。註明測試範圍。
- **1 FAIL**　編譯、測試或資料核對失敗。列出第一個失敗步驟、相關錯誤摘要和可重跑的命令。
- **2 UNVERIFIED**　參數錯誤、缺工具、埠被占用或沒有可驗證輸入。列出原因及尚未覆蓋的項目。

例如文字摘要首行會顯示 `PASS file` 或 `FAIL quick cargo build exit 101, see cargo-build.log`。加上 `--json` 後，標準輸出只有一份 JSON。以下為兩次獨立執行的範例。

```json
{"job":"file","status":"PASS","step":null,"pending":[],"reason":"","evidence":"target/test-tools/file-example","rerun":["python","tools/test.py","run","file","--json"]}
```

```json
{"job":"quick","status":"FAIL","step":"cargo build","pending":["cargo test"],"reason":"exit 101, see cargo-build.log","evidence":"target/test-tools/quick-example","rerun":["python","tools/test.py","run","quick","--json"]}
```

先讀 `status`，再看 `step`、`reason` 和尚未執行的 `pending`。依 `evidence` 相對路徑查看 `result.json` 和各 Cargo 步驟的 `.log`。尚未建立目錄時路徑為 null。排除原因後在根目錄按 `rerun` 參數陣列執行，保留含空格的路徑為單一參數。工具不會自動重試。

原始紀錄留在本機，交接時提供證據路徑。模擬器準備方式見 [Palm OS 測試環境](palm-os/README.md)。本機測試不能代替模擬器或實機驗收，涉及裝置的操作須依根目錄規則逐次確認。

新增工作時同步更新 [工作清單](test.py)、[回歸測試](test_tools.py) 和本頁。範圍及驗收條件見 [T1 規劃](../doc/milestone/t1-test-tools.md)。
