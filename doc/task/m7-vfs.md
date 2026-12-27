# M7 第二批 VFS 交接與進度

## 最新交接（2026-12-27，06-67）

Phase 06 技術工作已完工。新 HEAD 的最終 Harness 審議（C）待執行，尚未驗收，不開 PR。下方較早的交接保留當時判定。

### Phase 06　06-67 技術完工與偏差處置

Status: Complete

Verification: `cargo test` PASS，`cargo build --verbose` PASS，`cargo build --release --bin pilot-link` PASS，`cargo test --release --test vfs -- --nocapture` PASS。沿用 06-17 Windows GNU、Debian 13.8 WSL2 PilotLinkM1 各 66 項測試及建置。實機 3/3、模擬器 6/6、雙平台負向案例見 06-55。06-57 至 06-65 補齊 Windows 游標、成功輪分段與尾段、SJ30 原生 USB 及 NET 交握、雙卡各 1538 檔來源比對及獨立技術複核。驗收條件與證據路徑見 06-64 及各輪紀錄。保留首次 SJ30 異常原因、當輪系統移除事件及自動復原的驗證限制。

**A、B 核准。** 2026-12-27 10:21 臺北時間，使用者接受 06-60 至 06-63 的技術結果與剩餘風險，並核准本次完工紀錄、簽章提交與推送。四次操作未逐次取得新確認的偏差永久保留，不追溯補正、不重做、不列入 Harness 歷史例外。後續每次設備操作、退出或重試均須重新取得單次確認。核准前 HEAD `5a05026`，僅既有未追蹤 status.md，本組僅修改本檔。

**06-66 審議結果及更正。** 沿用 `c6e422b` 及 06-56 原四條路徑。獨立 reviewer 核對至 `5a05026` 的 52 個提交、78 筆變更全部 MATCH（54 筆本階段、24 筆外部）。OMP 原始訊息 `35c3b7ed` 於 12/24 00:18 已要求交接並更新 milestone，早於 `23ff279` 於 04:34 提交。更正先前僅有事後追認的判斷，無須例外。status.md 期初存在已證實，期初內容及歷史修改仍 UNVERIFIED。唯一 MISSING_BASELINE_EVIDENCE 決定限原受審摘要。

原始 strict 11 項 OUTSIDE_APPROVAL，指定階段另有 PHASE_NOT_COMPLETE。舊 HEAD 歸屬及例外審議後僅缺本階段完工聲明，結果 BLOCKED。外部證據目錄 `H3/review-5a05026-nbkb29h8/` 保留四份結果及獨立摘要來源。新提交改變 HEAD，須另行授權 C，重新獨立核對、固定兩份摘要並重驗。不得將歷史例外處置視為 strict PASS 或使用者驗收。

### 06-57 至 06-59　Windows GNU 協定補測

組前 `codex/m7-vfs`、`e9bc33d`，僅既有未追蹤 status.md。本組受版控變更限本檔。以下目錄相對 `target/m7-vfs/p06-3q0cw_f9/`。原基準、核准路徑與驗收條件維持 06-56。使用者核准隔離副本內 dlp.rs、usb.rs、net.rs 的診斷變更，通過等價性驗證後採認 release 診斷版與應用層 WinUSB／NET 直接觀測。正式版及工作樹原始碼未改，未安裝擷取驅動。

- `offline-06-dot4f5xl/` 的 baseline.json、三份 diff、checks.jsonl、comparison.json。Windows GNU 七項 Cargo 檢查通過，含完整 66 項測試、SJ30 與 PADP replay、release VFS。正式版與診斷版各 20 個合成 CLI 情境，stdout、退出碼、輸出檔、失敗標記及主機送出的 228 個 NET 框相同。診斷版 `src-copy/target/release/pilot-link.exe` SHA-256 `f604a1e0266adfde67d5b113737df422bfc0d0ea754593ba06731e55dad68bf5`。未注入 stderr 寫入故障。
- **06-57** Palm m130／4.1.2，防寫 SD，AX99100 COM8，預設 30 秒。兩次預檢腳本異常均未開埠。執行 `pilot-link.exe list --port COM8 --max-baud 9600 -D /card1/PALM/PAGES`，首次交握逾時退出 1，見 `m130-pages-06-57-b327fcf0bb/`。人工取消回待機，另獲授權後同命令退出 0，18 筆事件，見 `m130-pages-06-57-retry-e7a87bd355/`。
- **06-58** 同機同卡，`pilot-link.exe fetch --port COM8 --max-baud 9600 -D /card1/PALM --name SAMPLE.BIN --output ./m130-tail-new`，退出 0。47 筆事件，逐段 0x47 請求、0xc7 宣告與實收均為 9 × 14400 加 1473，餘量歸零。131073 bytes 與 Phase 04 來源逐位元組相符，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`，無 .incomplete。見 `m130-tail-06-58-b3ac438d00/`。
- **06-59** Sony CLIÉ PEG-SJ30／4.1，防寫 16 MB Memory Stick，原生 USB，`pilot-link.exe list --port usb: -D /SmallCard/PALM/PAGES`。第一次按鍵立即 Fatal Exception，掌機重啟回桌面，主機未記到描述資訊即逾時退出 1，原因 UNVERIFIED。見 `sj30-pages-06-59-f44d9c4dca/`。另獲授權重試一次，退出 0，33 筆事件，見 `sj30-pages-06-59-retry-987f78628a/`。054c:0066，介面 0、替代設定 0，81/01 各 16、82/02 各 64 bytes，使用 82/02。Control IN 03 回覆 02 00 00 01 02 02，01 回覆 01 00。NET 有標頭，五筆交易編號均 ff，依序 RX 90 01（22）、TX 12 01（50）、RX 92 01（50）、TX 13 01（46）、RX 93 00（8），接收驗證及送出均成功。06-46 有 WINUSB 與 PnP 移除證據，本次僅確認協定結束與程序退出，未另取得當輪 Windows 服務及移除事件。
- **兩次成功列舉** 均以容量 16648 自零取得 1188 筆，0x94c0 續頁遭 0x0004 拒絕，自零擴至 33296 重讀，前綴 1188 筆相符，終止 0xffffffff。逐行符合 F0000.TXT 至 F1535.TXT 各一次，與正式版輸出相符。三次成功輪皆確認 FileClose、EndOfSync 及連續事件序號。原始記錄見各輪 precheck.json、start.json、stdout.txt、stderr.txt、exit.json。無自動重試。

### 06-60 至 06-63　兩張卡測後來源核對與安全退出

使用者確認原測試卡未更換或另行寫入，SJ30 重開機後仍使用同張防寫卡。補測前沿用原三格的來源核對及保管說明，沒有補測當下的新讀卡快照。使用者將兩張卡同時插入 USB 讀卡機並一次核准剩餘步驟。本次先查兩張卡再逐槽退出，執行順序為 06-60、62、61、63。未在每次操作之間再次取得確認。

- **06-60、62** Windows PowerShell 以 Get-Disk、Get-Partition、Get-Volume 核對前後身分、唯讀、容量、分割區與 FAT。SD/MMC 磁碟 6 K: 14745600 bytes，MS/MS-Pro 磁碟 7 L: 16220160 bytes。Python 唯讀比對 SD 的 m130-presync-lxzw9fmn/tree.json 及 Memory Stick 的 sj30-ms-gw0youw7/baseline.json，後者沿用 prepare.py 前 57 行。各卡 EMPTY 空、PAGES 1536 筆，連同兩個 BIN 共 1538 檔，長度、SHA-256 及內容均符合合成來源，與 06-30、06-52 清單相符。原有非測試檔只比對中繼資料，未讀其內容。
- **06-61、63** 分別重核識別與唯讀狀態後，對 K:、L: 各執行一次 Shell.Application InvokeVerb('Eject')，均確認 No Media、0 bytes、0 分割區、未就緒。見 `cards-06-60-5iy35qsn/` 的 custody.json、兩組 before、after、verified、eject、單次鎖及 review.json。

### 06-64　驗收條件對照與交接

1. 列卡、名稱、類型、空目錄與完整跨頁清單沿用 06-55，兩格 Windows 新增上述游標證據，Linux 直接封包見 06-26。
2. 兩檔、重連及來源未變見原三格、06-58 和兩卡測後複核。原版差異沿用 Phase 04 核准例外。Linux 分段見 06-27。
3. 無卡、缺項、衝突、中斷保護及人工取消後重連沿用 06-55。README 有重跑方式、限制與原版差異。未主張自動復原。

補測離線核對見 `offline-review-57-59-l8fyaual/review.md`、audit.json、event-check.json。保留兩次逾時與掌機異常。

### 06-65　獨立唯讀複核

使用者明確授權一位 reviewer。受審程式 HEAD `e9bc33d`、本檔審查時 Git blob `268cf02144b69793fa291796e689cd515127f45c`。獨立核對診斷差異、摘要、等價性、五輪原始紀錄、兩卡清單與來源、唯讀身分及退出。三項補測及雙卡測後核對 PASS。初次 SJ30 異常原因與成功輪的作業系統移除事件仍未證實。組前至本組 `git diff --check` 通過。

**程序偏差。** 06-60 至 63 未分別取得 AGENTS.md 要求的當次新確認。保留事前確認缺口，無法以重測或 Harness 歷史例外補正。後續每次操作先列具體命令、目標、防寫及停止條件，收到該次確認後才執行。

**06-66 待審議。** 定稿後沿用 06-56 的 `c6e422b` 與四條路徑，原 strict 與指定 Phase 6 結果見本機 `harness-06-66-*/` 的 original.json、phase.json 及對應 run.json。缺獨立核准的完整逐筆 review JSON 與可信摘要，另須審議 `23ff279` 事前授權及 status.md 期初證據缺口。技術複核不替代授權核驗。保留 Phase 06 未完工狀態。

## 前次交接（2026-12-26，06-56）

Phase 06 的實機 3/3、模擬器 6/6 結果沿用 06-55。11 個路徑均已查明來源，完工審查仍受阻。未驗收，不送 PR。

### 06-56　Harness 範圍及授權核對

組前 `a757c89`，本組只更新本檔。保留原基準 `c6e422b` 及核准的 README.md、doc/task/m7-vfs.md、src/protocol/dlp.rs、tests/vfs.rs。後兩檔核准見 06-9、06-17。以 `git diff --no-renames` 核對端點、逐筆第一親本及兩次合併的第二親本樹。14 個追蹤路徑加 1 個未追蹤路徑，扣除 4 個核准路徑，與 06-55 的 11 項 OUTSIDE_APPROVAL 完全相符。以下時間均為 UTC+8。

| 路徑 | 來源與授權判定 |
|---|---|
| AGENTS.md | 12/25 18:14 要求精簡，12/26 19:12 要求加入測試指引，隨 T1 納管。 |
| Cargo.toml | 12/26 19:24 單獨核准 Win32_System_Com 及雙平台重驗，差異限該旗標。 |
| doc/milestone/t1-test-tools.md | 12/26 19:06 要求獨立規劃，19:14 核准 T1。 |
| doc/task/t1-test-tools.md | T1 核准的實作與驗證紀錄。 |
| tools/README.md | T1 測試指南，另有 19:12 文件指示。 |
| tools/palm-os/check_trace.py | T1 離線串列 trace 檢查。 |
| tools/test.py | T1 測試入口。 |
| tools/test_tools.py | T1 工具回歸。 |
| .github/workflows/rust.yml | 12/26 19:32 明確核准 `0076bec` 擴充 PR 觸發分支。19:38 要求更新 checkout，`689513e` 僅升級 v2 至 v7。兩筆 CI 通過後依指示分別合併。 |
| doc/milestone/m7-vfs.md | `0835418` 有 12/23 08:56 明確指定 milestone 的交接要求。`23ff279` 更新進度、下一步與成果判定文字，三格實機、六格模擬器及技術要求未降低。未找到後一次指定該檔的當次授權，保留 UNVERIFIED。 |
| status.md | 06-1 已記載未追蹤。12/23、12/25、12/26 均有更新指示。無期初內容摘要，無法逐段核對完整歷史，僅記本次摘要，不認定內容未變。 |

前八項均由 `47507b1` 引入，見 [T1 紀錄](t1-test-tools.md)。12/26 19:30 驗收，19:31 要求 CI 通過後合併 [PR #21](https://github.com/andymememe/pilot-link-rs/pull/21)，19:40 要求合併 [PR #22](https://github.com/andymememe/pilot-link-rs/pull/22)。[CI #21](https://github.com/andymememe/pilot-link-rs/actions/runs/51941646943)、[CI #22](https://github.com/andymememe/pilot-link-rs/actions/runs/51942372266) 的受測提交符合各分支尖端。合併 `a5aeb9e`、`c91df79` 的樹各與其第二親本完全一致。另查共同路徑 README.md，T1 僅新增測試指南入口兩行，其他變更來自 M7 的 `f65449e`、`8b27483`、`3a4c40b`、`a757c89`。

本機證據在 target/m7-vfs/p06-3q0cw_f9/scope-06-56/。attribution.json 記錄比對版本、路徑及物件，approval-excerpts.json 保留相關使用者指示摘錄。核對結果不替代原檢查。原兩筆完成聲明分屬 Phase 04、05。後續需釐清交接授權及既存檔證據，獨立審議 Validator 改善方案。不得以改基準、加白名單或既有階段聲明通過 Phase 06。

## 前次交接（2026-12-26，06-55）

Phase 06 三格實機及六格模擬器均已通過。Windows T615C 已補齊，服務已退出。06-54 的歷史阻礙保留，矩陣更新至本輪。Harness 範圍問題待處理，未驗收，不送 PR。

### 06-55　Windows T615C 七次獨立 NetSync PASS

組前 3a4c40b，僅改 README.md、本檔。status.md 既存未追蹤。Windows GNU、CloudpilotEmu 2.3.0、Edge、Sony CLIÉ T615C／Palm OS 4.1。使用者手動執行 06-54 相同代理命令。Get-NetTCPConnection、Get-CimInstance 及 Get-FileHash 確認代理 PID 28728、執行檔符合官方包、僅監聽 127.0.0.1:8670、外連限回環、來源限 http://127.0.0.1:8108。8108、14238 原先空閒。沿用 06-17 Windows 發行檔，SHA-256 相符。

- 本機證據在 target/m7-vfs/p06-3q0cw_f9/win-06-55/。p04/sony.img 新副本與來源摘要一致。用 tools/palm-os/serve.py 及 win615-g9pegex4/prepare.cjs 啟動隔離環境。見 hashes.json、proxy.json、page.log、sony.log、net.png。代理由使用者在前景管理，未取得代理自身的標準輸出。
- 各輪 `pilot-link.exe list -D PATH --port net:127.0.0.1 --timeout-secs 15` 或 `pilot-link.exe fetch -D /M7CARD/PALM --name NAME --output NAME-out --port net:127.0.0.1 --timeout-secs 15`。依序為 /、/M7CARD、/M7CARD/PALM、其下 EMPTY、zero.bin、sample.bin、重連列 PALM。七個不同的回環來源埠，各退出 0。見 vol、root、palm、empty、zero.bin、sample.bin、again 各自 .command、.log、.err、.exit。
- 七份輸出逐行符合 06-17 回歸基準。唯一磁碟區 M7CARD，卡根 File M7CARD 及 Directory PALM。PALM 依序為 EMPTY、PAGES、SAMPLE.BIN、ZERO.BIN、Launcher，重連清單逐位元組相同。EMPTY 顯示 Empty directory。兩個全新輸出目錄各只有目標檔，無 .incomplete。與合成來源和 06-17 取回檔逐位元組相同，0、131073 bytes，SHA-256 分別為 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855、59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff。
- 控制程式正常退出，網頁服務結束。使用者停止代理後，確認三個 PID 均不存在，8108、8670、14238 均無監聽。見 pids、shutdown.json。保留手動啟動及測前核對方式，先前自動審核的拒絕原因仍未確定。

- git diff --check 通過。依 06-54 原基準及核准清單重跑 harness-validator retrospective，退出 1，11 項 OUTSIDE_APPROVAL 與前次逐項相同，無新增項目。見 win-06-55/validator.json。完工關卡仍受阻。

## 前次交接（2026-12-26，06-54）

Phase 06 進行中。三格實機流程 PASS，模擬器 5/6。Windows T615C 尚缺獲准的代理啟動方式。無同步或代理執行中，讀卡機已安全退出。未達完整技術驗證，未驗收，不送 PR。

### 06-54　Windows T615C 阻礙及 Phase 06 矩陣

組前 f48f09d，更新 README.md 及本檔。保留未追蹤 status.md。核對 Windows 官方 cloudpilot-server 2.3.0 壓縮檔 SHA-256 與 tools/palm-os/README.md 一致，執行檔與包內相符。在本次工作階段核對 06-17 限制能否正常啟動。自動審核在 PowerShell 執行前拒絕整組啟動命令（blocked by policy），其中代理參數為 `cloudpilot-server.exe serve --bind 127.0.0.1 --force-bind 127.0.0.1 --port 8670 --insecure --trusted-origins http://127.0.0.1:8108`。無程序退出碼，未建立 win-06-54，未啟動同步。未重試。待有獲准的啟動方式，再依 06-9、06-17 以 sony.img 新副本完成七次獨立連線及服務退出核對。

| 組合 | Windows GNU | Debian 13.8 WSL2 PilotLinkM1 |
|---|---|---|
| m130 4.1.2，RS-232，SD | PASS 06-4、06-17 至 24 | PASS 06-24 至 30 |
| SJ30 4.1，WinUSB，Memory Stick | PASS 06-36 至 53，含換回原埠後的列舉、取檔、重連及來源複核 | 已核准移除 |
| 無卡、主機中止、手動取消後重連 | PASS m130 06-20 至 23 | PASS m130 06-28 至 30 |
| 缺項、已有輸出拒寫 | PASS 06-18、19、49、50 | PASS 06-18、28 |
| CloudpilotEmu 2.3.0 HandEra 330 3.5.2 Serial 拒絕 VFS | PASS 06-2 | PASS 06-2 |
| CloudpilotEmu 2.3.0 T615C 4.1 NetSync | PASS 06-55 | PASS 06-9、17 |
| Palm OS Simulator Tungsten T 5.0 NetLib RAM | PASS 06-2 | PASS 06-2 |
| 受測發行版建置、66 項測試、20 個 release CLI 情境 | PASS 06-17 | PASS 06-17 |

**驗收條件對照。** 1. 實機名稱、類型、空目錄與跨頁完整性相符。Windows 僅有清單，游標及重讀細節未驗證，勿套用 Linux 封包。2. 三格兩檔比對、重連與來源複核通過，原版例外依核准計畫。3. 兩平台失敗案例及 README 重跑方式已涵蓋，未驗證自動復原。Windows T615C 仍是必要獨立格。

**階段複核仍受阻。** git diff --check 通過。本次自 c91df79 僅改 README.md、doc/task/m7-vfs.md。harness-validator retrospective 以 c6e422b 為基準，核准清單為這兩檔與 06-9、17 的 src/protocol/dlp.rs、tests/vfs.rs。嚴格檢查退出 1，11 項 OUTSIDE_APPROVAL。逐檔對照 23ff279 至 c91df79，九項為另行整合的 T1 與 CI（.github/workflows/rust.yml、AGENTS.md、Cargo.toml、doc/milestone/t1-test-tools.md、doc/task/t1-test-tools.md、tools/README.md、tools/palm-os/check_trace.py、tools/test.py、tools/test_tools.py）。另有既存未追蹤 status.md 與 0835418、23ff279 更新的 doc/milestone/m7-vfs.md。未放寬清單。保留逐次授權、依執行個體單查 PnP 與來源前後比對。後續需釐清分支合併及既存檔的審查範圍，補 Windows T615C 後再做完工審查。見 target/m7-vfs/p06-3q0cw_f9/review-06-54/。

## 前次交接（2026-12-26，06-53）

三格實機流程已完成。SJ30 已結束同步，Memory Stick 已安全退出。Windows T615C 回歸、README、矩陣與完工複核待完成。未驗收，不送 PR。

### 06-47 至 06-53　SJ30 取檔、拒絕、重連與來源複核 PASS

組前 7cb1ecf，僅更新本檔，保留 status.md。各輪逐次授權，環境、執行檔與證據根目錄同 06-42。06-47 至 51 見各 connect-06-N/ 的 list.out、list.err、exit、times、pnp-1.txt。每次 Windows 原生 WinUSB 獨立連線後均已釋放。

- 06-47、48 各執行 target/release/pilot-link.exe fetch --port usb: -D /SmallCard/PALM --name NAME --output NEW_DIR，依序 ZERO.BIN、SAMPLE.BIN，輸出到該輪新建的 files/。均退出 0，無 .incomplete。與 m515-sd-bm78d71y/PALM 合成來源逐位元組相符，0、131073 bytes，SHA-256 分別為 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855、59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff。
- 06-49 list --port usb: -D /SmallCard/PALM/M7NONE、06-50 同上 fetch 取 M7NONE.BIN，均退出 1，回報完整路徑與 VFSFileOpen 0x2a08。後者保留 .incomplete、M7NONE.BIN，均為 0 bytes。輸出衝突沿用 06-18。06-51 重連執行 06-44 命令退出 0，七筆輸出逐位元組一致。
- 06-52 原 USB 讀卡機 disk 7、L:，沿用已核准名稱差異。Get-Disk、Get-Partition、Get-Volume 身分、容量及唯讀相符。Python 僅載入 prepare.py 前 57 行，inventory(True) 與 verify(palm) 通過。baseline、source、write、verify 相符，原有中繼資料與 1538 個合成檔未變。06-53 重核後單次 Shell.Application 對 L: 執行 Eject，Get-Disk 確認 No Media、0 bytes、0 分割區。兩次均退出 0，見 post-06-52/、eject-06-53/。

## 前次交接（2026-12-26，06-46）

SJ30 Windows 已列卡及列完四個目錄，已釋放。下一步逐次取得確認取回 ZERO.BIN、SAMPLE.BIN，再測缺項、重連及來源複核。Windows T615C、最終複核及驗收仍待完成。依新版 AGENTS.md 按組提交。

### 06-39 至 06-46　SJ30 Windows 原生 WinUSB 列舉

組前 c91df79，僅更新本檔，保留未追蹤 status.md。沿用 06-17 Windows GNU 發行檔，SHA-256 相符。T1 加入 Windows COM 功能旗標，src、tests 未變。Windows 執行 python tools/test.py run vfs --json 退出 0（target/test-tools/vfs-40fl8ici）。以下證據相對 target/m7-vfs/sj30-ms-gw0youw7/。各輪獨立授權，Sony CLIÉ PEG-SJ30／4.1，同張防寫 16 MB Memory Stick（06-36 FAT 16154624 bytes）。未改驅動。

- 06-38 離線核對（offline-06-38/）只見 CLI 結束後兩筆移除事件，未能確定當時到達時間或逾時原因。06-39 用同一列卡命令退出 1，逾時停止。等待約 15 秒時 054c:0066 到達，2 號埠綁定 AceecaUSBDx64，非 WinUSB。06-40 批次查詢重複回傳 1 號埠，未確認 2 號埠。06-41 單獨查得 2 號埠已移除。見 connect-06-39/、release-06-40/、release-06-41/ 的 PnP 紀錄。
- 06-42 改回同一 Hub 的 1 號埠，約 15 秒到達。06-42 至 46 各執行 target/release/pilot-link.exe list --port usb: -D PATH，預設 30 秒。依序為 /、/SmallCard、/SmallCard/PALM、其下 EMPTY、PAGES。各退出 0，Get-PnpDeviceProperty 確認 054c:0066、WINUSB 及釋放。依發行版 Visor 檢查及成功列卡可推知 82/02 各 64 bytes、帶標頭 NET，無獨立封包。見 connect-06-42/ 至 connect-06-46/。
- 列舉 PASS。唯一卡 SmallCard，卡根四項與 Phase 04 4B 相符。PALM 的 volInfo.txt、Launcher、PROGRAMS、EMPTY、PAGES、SAMPLE.BIN、ZERO.BIN 名稱和類型符合 5B。EMPTY 顯示 Empty directory。PAGES 逐行比對 File F0000.TXT 至 F1535.TXT 順序相符，各一次。游標、終頁值及是否擴大重讀 UNVERIFIED。

## 前次交接（2026-12-23）

**依使用者指示，Phase 06 的 SJ30 唯讀預檢於 06-36 PASS；06-37 安全退出 PASS（No Media、0 bytes、0 分割區）；06-38 SJ30 Windows native WinUSB HotSync 逾時停止。FriendlyName 的 USB/Generic 名稱差異經使用者放行並記錄。SJ30 連接未成功。** m130 的 SD 已安全退出。沒有進行中的同步或轉送；實機、讀卡機、安全退出、傳輸中斷須逐次取得當次確認。

### 下一個 session

1. 先核對 AGENTS.md、status.md、[核准計畫及矩陣](../milestone/m7-vfs.md#驗證計畫)、本檔 06-17 至 06-30 及 Phase 04 的 SJ30 來源與 WinUSB 證據。status.md 與計畫中的舊進度快照早於本次交接，執行進度以本節為準。沿用 `codex/m7-vfs`，交接前 HEAD 與 origin 為 `f0dd8eb`。核對最新 Git 狀態及 06-17 發行檔 SHA-256。保留未追蹤 AGENTS.md、status.md、所有原始證據與鎖檔。
2. **SJ30 唯讀預檢已 PASS（06-36），安全退出已 PASS（06-37）。** 使用者放行現 `Generic- MS/MS-Pro` 與歷史 `USB MS/MS-Pro` 的名稱差異；disk 7、L:、唯讀、16220160 bytes、分割區 16174592、FAT 容量 16154624、可用 15794176 已核對。只載入 prepare.py 第 1–57 行，inventory(True) 與 verify(palm) 通過，1538 個合成檔與三份 manifest 相符。06-37 已核准一次安全退出；SJ30 連接仍需另行授權。
3. 06-38 的第一條 `list` 已執行並 HotSync 逾時，命令退出 1；下一步需另行授權，不自動重試。只測 Windows 原生 WinUSB，預期 054c:0066、82/02 各 64 bytes，不改驅動，不經方案 C。每次列出命令、裝置、連線、卡片和停止條件並取得單次授權。依實際卡名及拼法逐次完成卡根、PALM、EMPTY、PAGES、兩檔、缺項、重連及來源複核。無卡及中斷的兩平台分工已由 m130 完成。若逾時、裝置不符、未釋放或結果異常，留證停該輪，不自動重試。

### 已有證據與剩餘工作

- **m130／4.1.2。** Windows 見 06-4、06-17 至 06-24，PilotLinkM1 見 06-24 至 06-30。兩平台 PAGES 均完整列出 1536 筆，兩檔逐位元組相符。兩次主機中止均命中 14400 bytes，使用者手動取消 Palm 同步後重連成功，來源未變。未驗證自動復原。Linux 封包證實原游標被拒、擴大重讀成功，Windows 只有清單證據，勿推定其封包。保留原驗收條件。
- **未完成。** 06-17 兩平台各 66 項測試、20 個 release CLI 情境及建置，06-18 本機輸出衝突均 PASS。模擬器 5／6 通過，Windows T615C 代理啟動遭自動審核拒絕（blocked by policy），仍為 UNVERIFIED。不得以其他平台、原版或實機替代。SJ30 完成後補 README、完整矩陣、技術及 harness-validator 完工複核。每個可驗證增量更新本檔、提交並推送。若需改程式、擴大路徑或改測試條件，先提證據待核准。尚未驗收，不送 PR。

## 前次交接（2026-12-22，06-11）

**停在 Phase 06 的 06-11。** 使用者指定本次只記錄交接，診斷實驗留到另一個 session。交接前 `codex/m7-vfs` 與 origin 同為 `ce7929255888d58d167c5cc7102fda4513d46620`，本次只改本檔。既有未追蹤 `AGENTS.md`、`status.md` 保留，後者仍停在 Phase 04。續作先核對 Git 狀態、[核准計畫與矩陣](../milestone/m7-vfs.md#驗證計畫)及下方 06-9 至 06-11。

- **已確認。** `a80691c` 修正首次目錄列舉回傳 0x290d 的處理，後頁同碼仍報錯。兩平台各 66 項測試、16 個 release CLI 情境及建置通過，新發行檔摘要見 06-9。模擬器回歸通過五格，Windows T615C 代理啟動受阻。m130 Windows 已完成 SD 來源預檢、列卡、卡根及 PALM，修正後 EMPTY 實機重測通過（`696a325`）。
- **目前阻礙。** m130／4.1.2、Windows、COM8、9600 baud 列 `/card1/PALM/PAGES` 收到 0x0004，退出 1，無清單。實機未擷取逐框資料，失敗頁次與參數未知。首頁 1188 筆、下一游標 0x94c0 及第二次請求被拒來自 **T615C 原版**。合成對照只證實 Rust 可接收完整兩頁並拒絕錯誤回覆。不得將 0x0004 當成終頁。
- **本機證據。** 相對 `target/m7-vfs/`，先看 `p06-3q0cw_f9/m130-win-pages/`、`p06-3q0cw_f9/pages-control/` 和 `p04/slarge/trace`。跨頁實驗用 `p04/pages.img` 的新副本，SHA-256 `b69cff5e7c697a4c9c3798b3b14cd3a06a6ec3f30989d0b7e5b58320063fc97b`。06-9 的 `p06-3q0cw_f9/sl-fix/` 可供參考，該輪使用的是另一份 sony.img，未測跨頁。保留舊目錄、鎖檔和原始證據。
- **下次起點。** 06-11 的實驗提案尚待確認。先確認授權與條件，再以 PilotLinkM1、CloudpilotEmu 2.3.0、T615C／4.1 NetSync 建立 Rust 對照，記錄 0x51 請求量、各頁游標、筆數、狀態和退出碼。若重現，再只改診斷副本的每頁請求量。以 F0000.TXT 至 F1535.TXT 各一次、類型正確、無缺漏或重複判定完整性。未核准新的產品修正。
- **操作界線與剩餘工作。** 上次命令已退出，無進行中的測試。所有單次實機授權已用完，掌機、卡片及連線現況待重新確認。任何實機操作前先向使用者確認。三格 Rust 實機均未完成，另待兩平台無卡及主機中斷、Windows T615C、README、最終技術與 Harness 複核、使用者驗收及 PR。

## Phase 06　發行版重測與交付（2026-12-22）

### 06-30　PilotLinkM1 重連、來源複核與交接（2026-12-23）

增量前 `f0dd8eb92ece385bf9ef38d8a3982efb872cd1c8`，本增量只改 README.md 和 doc/task/m7-vfs.md，保留未追蹤 AGENTS.md、status.md。使用者逐次確認，證據相對 target/m7-vfs/。

- **重連 PASS。** 使用者手動取消 Palm 同步並回到待機，m130／4.1.2、同張防寫 SD，沿用 06-25 發行檔及 COM8 → /dev/pts/1。執行 `list --port /dev/pts/1 --max-baud 9600 -D /card1/PALM`，m130-linux-htx4y_nw/ 退出 0，result.log 與 06-25 的 m130-linux-1l19n0vy/ 六筆逐位元組一致。
- **來源複核與安全退出 PASS。** 同步結束後按 06-24 流程核對磁碟 6、K:、識別、防寫、容量、目錄及既有中繼資料。m130-linux-after-mkvqedt_/ 的 check.txt 及 files.json 記錄 1538 個合成檔與來源逐位元組相同，清單與 m130-linux-before-bsuz96z6/ 完全一致。另獲授權核對識別後執行一次 Shell Eject，eject.json 為 No Media、0 bytes、0 分割區、Ready=false。
- README 已補 m130 雙平台實測、PTY 前提、中止後處置及游標限制。git diff --check PASS。未改產品，沿用 06-17 建置測試。依使用者要求交接並暫停，未開始 SJ30 預檢。
### 06-31　SJ30 預檢身分複核異常（2026-12-23）

- 使用者核准一次唯讀預檢。先執行唯讀 `Get-Disk -Number 7`、`Get-Partition -DiskNumber 7`、`Get-Volume -FilePath 'L:\'`。回報 disk 7、`Generic- MS/MS-Pro`、IsReadOnly=True、16220160 bytes；partition 16174592、L:、FAT、volumeSize 16154624。先前識別為 USB MS/MS-Pro，現名稱不符；Health、Free、IsReadOnly 未回傳，可用空間 15794176 無法重核。依「差異即停」停止，未執行 prepare.py 第 1–57 行的 inventory(True)/verify(palm)，未執行 copy 或模式分派，未重試。
- 證據：`target/m7-vfs/sj30-ms-gw0youw7/precheck-06-31-anomaly.json`。原 baseline.json、verify.json、prepare.py、lock 與未追蹤 AGENTS.md/status.md 均保留。Phase 06 未結案，不送 PR。
### 06-32　SJ30 修正預檢無輸出（2026-12-23）

- 使用者核准一次修正的唯讀身分複核。改用 PowerShell 7 `pwsh -NoProfile -Command -` 並以 here-doc 執行 `Get-Disk`、`Get-Partition`、`Get-Volume` 嚴格比對；工具回報 no output、exit code 0。未取得身分、容量或防寫證據，未執行 prepare.py 第 1–57 行的 inventory(True)/verify(palm)，未自動重試。
- 根因未確認；依系統性排查，不猜測修補。證據：`target/m7-vfs/sj30-ms-gw0youw7/precheck-06-32-no-output.json`。原證據、lock 與未追蹤 AGENTS.md/status.md 保留。Phase 06 未結案，不送 PR。
### 06-33　SJ30 修正複核仍有身分差異（2026-12-23）

- 使用者直接確認 LOCKED 與 Drive L 並要求繼續。改用 Context Mode PowerShell 唯讀查詢 `Get-Disk`、`Get-Partition`、`Get-Volume`；回報 disk 7、`Generic- MS/MS-Pro`、Model `MS/MS-Pro`、IsReadOnly=True、16220160 bytes；partition 1、L:、16174592；volume L:、FAT、16154624、OperationalStatus OK。FriendlyName 仍與先前 USB MS/MS-Pro 不符，Free/Health/IsReadOnly 為 null，可用空間 15794176 無法重核。依差異即停，未執行 inventory(True)/verify(palm)，未自動重試。
- 證據：`target/m7-vfs/sj30-ms-gw0youw7/precheck-06-33-identity-recheck.json`。Phase 06 未結案，不送 PR。
### 06-34　SJ30 使用者指定的管道命令（2026-12-23）

- 使用者要求試 `Get-Partition -DriveLetter L | Get-Disk`。回報 disk 7、`Generic- M...`、serial number `20070818000000003`、HealthStatus `Healthy`、OperationalStatus `Online`、Total Size `15.47 MB`、Partition Style `MBR`。名稱仍與先前 USB MS/MS-Pro 不符，且先前 volume 查詢的 Free/Health/IsReadOnly 為 null，可用空間 15794176 仍未重核。依差異即停，未執行 inventory(True)/verify(palm)，未自動重試。
- 證據：`target/m7-vfs/sj30-ms-gw0youw7/precheck-06-34-pipeline.json`。Phase 06 未結案，不送 PR。
### 06-35　SJ30 查詢根因診斷（2026-12-23）

- 使用 Python 唯讀診斷確認：先前 `Free`／`Health`／`IsReadOnly` 是錯誤的 volume 屬性選擇；正確屬性為 `SizeRemaining`／`HealthStatus`。`Get-Volume -DriveLetter L` 回報 L:、Size 16154624、SizeRemaining 15794176、HealthStatus Healthy、OperationalStatus OK、FAT、SMALLCARD，容量與健康狀態對上歷史預期。Python 的 `GetDiskFreeSpaceW` 簤名錯誤，回報的 `free_bytes=32` 無效。
- 管道 `Get-Partition -DriveLetter L | Get-Disk` 與直接 disk 查詢回報同一 disk 7 物件：`Generic- MS/MS-Pro`、Model `MS/MS-Pro`、serial `20070818000000003`、IsReadOnly=true、16220160 bytes、Healthy、Online。歷史「USB MS/MS-Pro」標籤仍與現回報名稱不同，身分未完全確認；未執行 inventory(True)/verify(palm)，未自動重試。
- 證據：`target/m7-vfs/sj30-ms-gw0youw7/precheck-06-35-root-cause.json`。Phase 06 未結案，不送 PR。
### 06-36　SJ30 唯讀預檢 PASS（2026-12-23）

- 使用者明確放行 FriendlyName 名稱差異並要求繼續；記錄現 `Generic- MS/MS-Pro` 與歷史 `USB MS/MS-Pro` 的差異，不視為身分完全一致。
- Context Mode Python 只載入 prepare.py 第 1–57 行：inventory(True) 與 baseline.json PASS；verify(palm) 對 source.json、write.json、verify.json PASS。1538 檔內容相符，EMPTY 為空，PAGES 1536 個連號空檔，sample SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`。
- 未執行 copy/mode dispatch、安全退出或 SJ30 連接。證據：`target/m7-vfs/sj30-ms-gw0youw7/precheck-06-36-pass.json`。Phase 06 未結案，不送 PR。
### 06-37　SJ30 Windows 安全退出 PASS（2026-12-23）

- 使用者核准一次安全退出。退出前以 Windows PowerShell 核對 disk 7、L:、IsReadOnly=true、serial `20070818000000003`、16220160 bytes、partition 16174592、FAT 容量 16154624、可用 15794176；現 FriendlyName `Generic- MS/MS-Pro` 與已放行差異一致，無其他差異。
- 執行一次 `Shell.Application Namespace(17).ParseName('L:').InvokeVerb('Eject')`，exit 0。退出後 disk 7 為 `No Media`、0 bytes、0 partitions；未寫卡、未執行 copy/mode dispatch 或 SJ30 連接，未自動重試。
- 證據：`target/m7-vfs/sj30-ms-gw0youw7/eject-06-37.json`。Phase 06 未結案，不送 PR；下一步需使用者重新插入同張防寫卡並另行授權 SJ30 連接。

### 06-38　SJ30 Windows native WinUSB HotSync 逾時（2026-12-24）

- 使用者授權 SJ30 連接並確認同張防寫卡已重新插入。執行唯一的 `target/release/pilot-link.exe list --port usb: -D /`；stdout 為空，stderr 為 `Waiting for USB HotSync; connect one handheld and press HotSync` 及 `USB HotSync setup: timed out waiting for HotSync`，命令退出 1。
- 未取得 054c:0066、82/02 或 HotSync 交握證據；依逾時即停，不自動重試，未執行 copy/mode dispatch、Phase 06 驗收或 PR。
- 證據：`target/m7-vfs/sj30-ms-gw0youw7/connect-06-38/connect-06-38-timeout.json` 及原始 `list.out`、`list.err`、`exit`。Phase 06 未結案；下一步需另行授權。

### 06-29　PilotLinkM1 主機中止（2026-12-23）

增量前 `6f76226`，只改本檔。使用者確認同張 LOCK SD 已放回 m130 且掛載，單次核准取檔及中止。沿用 06-25 環境、COM8 → /dev/pts/1 及 06-27 SAMPLE.BIN 命令，全新目錄。只在 .incomplete 存在且 0 < 檔長 < 131073 時由主機送 SIGTERM 給本次 Linux CLI。

**中止 PASS。** target/m7-vfs/m130-linux-ruw5ft0r/ 留存 trace、err、result.log、hit、exit、files/。hit 14400，Python 記錄 CLI -15，WSL 外層退出 1。殘檔 14400 bytes，逐位元組符合來源前綴，摘要同 06-22，.incomplete 保留。不可使用殘檔。

### 06-28　PilotLinkM1 缺項、無卡及中斷預演（2026-12-23）

增量前 `ccd2a8d`，只改本檔。沿用 06-25 條件，實機各次逐次授權，COM8 → /dev/pts/1，9600 baud。下列實機證據目錄前綴 target/m7-vfs/m130-linux-。

- **缺目錄及缺檔 PASS。** `list -D /card1/PALM/M7NONE`（lupiyw__）和 `fetch -D /card1/PALM --name M7NONE.BIN --output files`（3vhawwrl）各退出 1、stdout 空、err 為完整路徑和 VFSFileOpen 0x2a08。後者僅 .incomplete 和 M7NONE.BIN，均 0 bytes。輸出衝突沿用 06-18。
- **無卡重測 PASS。** `list -D /` 首輪 wavp0a8z 退出 0，Volume /card1，當即停止。trace 之 0x55、0x56、0x57 回覆與有卡 rn5hpkwe 相同，ID 0x000a。使用者補充未退出 SD，首輪無卡條件未成立。確認完全取出並重新授權後，5yywpw17 相同命令回 d5 00 29 0d，退出 0，No volumes。
- **合成中止 PASS。** 獨立授權，沿用 06-21 合成端，PilotLinkM1 本機 127.0.0.1，Popen.terminate() 送 SIGTERM。target/m7-vfs/linux-stop-lab-bp54pnw6/，hit 65536、exit -15，殘檔符合來源前綴且保留 .incomplete。

### 06-27　m130 PilotLinkM1 完整取檔（2026-12-23）

增量前 `e0f2c81`，只改本檔。沿用 06-25 環境及發行檔，分別取得單次授權。COM8 → /dev/pts/1，執行 `fetch --port /dev/pts/1 --max-baud 9600 -D /card1/PALM --name NAME --output files`，每次新目錄。證據在 target/m7-vfs/m130-linux-w0yv4mz2/（ZERO.BIN）、m130-linux-3ae2m2cc/（SAMPLE.BIN）。

**兩檔 PASS。** 退出皆 0，files 各只有指定檔，無 .incomplete。Python 逐位元組核對 m515-sd-bm78d71y/PALM 來源，0、131073 bytes，SHA-256 均同 06-3。解析 trace 的 0x47 請求與 0xc7 回覆均為 9 次 14400 bytes 及尾段 1473 bytes。

### 06-26　m130 PilotLinkM1 跨頁實機封包（2026-12-23）

增量前 `e442cfc`，只改本檔。依 06-25 條件另獲單次授權，COM8 → /dev/pts/1，執行 `list --port /dev/pts/1 --max-baud 9600 -D /card1/PALM/PAGES`。target/m7-vfs/m130-linux-ykgwoeml/ 的 exit 為 0，result.log 由 Python 逐行斷言恰為 File F0000.TXT 至 File F1535.TXT 各一次。

**完整列舉 PASS，原游標續頁 FAIL，擴大重讀 PASS。** 依 trace 分方向串接 SLP 資料，解析 PADP 首框。0x51 首次游標 0、請求 0x4108，回 1188 筆及 0x94c0。沿用 0x94c0 得 d1 00 00 04，改從 0 請求 0x8210，回 1536 筆及 ffffffff。這是 m130 在 PilotLinkM1 的直接證據，Windows 未擷取封包。

### 06-25　m130 PilotLinkM1 列卡及目錄（2026-12-23）

增量前 `e8ec379`，只改本檔。使用者確認 m130／4.1.2、同張防寫 SD 已掛載、Direct Serial，每次另行授權。AX99100 COM8 經 target/m3-com-relay.py 原樣轉送至 Debian WSL2 PilotLinkM1。以記憶體副本沿用 m130-serial-jjs8ig01/baseline.py 的 PTY 及轉送迴圈，改用 06-17 SHA-256 相符的 /tmp/pilot-link-m7-target/release/pilot-link。每次獨立建立 PTY，實際均為 /dev/pts/1。預設請求期限 30 秒。證據在 target/m7-vfs/m130-linux- 下列各後綴目錄，含 trace、result.log、err、exit。

**PASS。** `list --port /dev/pts/1 --max-baud 9600 -D PATH` 分別為 /（rn5hpkwe）、/card1（qau60ovf）、/card1/PALM（1l19n0vy）、/card1/PALM/EMPTY（px_ixb64）。全部退出 0，Python 逐行與 Windows vol、root、palm、empty-fixed 相符。唯一 /card1，卡根三目錄，PALM 四目錄兩檔，EMPTY 顯示 Empty directory。

### 06-24　Windows 來源複核、PilotLinkM1 預檢（2026-12-23）

增量前 `bf9d93a`，只改本檔。使用者確認同步結束、同張 SD LOCK，逐次授權兩次唯讀檢查及一次安全退出。均以 Get-Disk、Get-Partition、Get-Volume 核對磁碟 6、SD/MMC、K:、唯讀、分割區、容量、可用量及識別同 06-4。Python 核對讀取前後序號、tree.json 清單、既有 programs 檔路徑摘要與中繼資料，不讀其內容，不進入系統目錄。1538 個合成檔大小、SHA-256 及逐位元組內容均符合 06-4 與 m515-sd-bm78d71y/PALM。證據在 target/m7-vfs/。

- **Windows 來源複核 PASS。** m130-win-after-ap3twt91/ 的 check.txt、files.json。JSON 與原清單只差 LF／CRLF，統一換行後逐位元組相同。Windows 使用者流程完成，跨頁僅驗輸出，實機游標仍 UNVERIFIED。
- **PilotLinkM1 同步前預檢 PASS。** 卡未移動，另行重讀。m130-linux-before-bsuz96z6/ 的 files.json 與 06-4 原清單逐位元組相同。核對後 Shell Eject 一次，eject.json 為 No Media、0 bytes、0 分割區、Ready=false，安全退出 PASS。

### 06-23　m130 Windows 中止後重連（2026-12-23）

增量前 `adbfbd3`，只改本檔。06-22 主機中止後，使用者手動取消 Palm 端同步，確認已結束並回到 Direct Serial 待機。同張防寫 SD card1，m130／4.1.2、AX99100 COM8 狀態 OK，Windows SHA-256 同 06-17。另獲單次授權，執行 `pilot-link.exe list --port COM8 --max-baud 9600 -D /card1/PALM`，預設 30 秒。

**手動取消後重連 PASS。** target/m7-vfs/m130-win-reconnect-l8xvwvdn/ 的 exit 為 0。Python 逐行核對 out 與 p06-3q0cw_f9/m130-win-palm/stdout.log 相同，依序為 Launcher、programs、EMPTY、PAGES 四目錄與 ZERO.BIN、SAMPLE.BIN 兩檔。未驗證 Palm 自動結束同步。

### 06-22　m130 Windows 主機中止（2026-12-23）

增量前 `e4aa0d4`，只改本檔，保留既有未追蹤 AGENTS.md、status.md。使用者確認 Palm m130／4.1.2 Direct Serial 待機、同張防寫 SD card1，另行授權單次取檔與中止。核對 AX99100 COM8 狀態 OK、HotSync Manager 已退出、06-17 Windows SHA-256 相符。執行一次 `pilot-link.exe fetch --port COM8 --max-baud 9600 -D /card1/PALM --name SAMPLE.BIN --output NEW_DIR`，預設 30 秒，沿用 06-21 監看與停止方法。

**中止 PASS。** target/m7-vfs/m130-win-stop-lebol8sb/ 留存 out、err、exit、hit、files/。主機於 14400 bytes 終止本次 CLI，退出 1。殘檔 14400 bytes，SHA-256 `b8eaefe0cfdb56bfb68dc5dbdc87efcd0af33ff6b2de6bc0f48783735f5d5e76`，逐位元組符合 06-18 已核對完整摘要的 SAMPLE.BIN 前綴，.incomplete 為 0 bytes。殘檔不可當成完整取檔。主機程序已退出。使用者表示仍在同步或尚未就緒，要求暫停。未再開埠，未操作讀卡機。**復原 UNVERIFIED。**

### 06-21　Windows 主機中止預演（2026-12-23）

增量前 `6663cab`，只改本檔。使用者確認無卡同步已結束，同張防寫 SD 重新掛載，核准中止方法及單次本機合成測試。**合成 PASS。** 從 tests/vfs.rs 的 sample 案例在記憶體取出對端，以 rustc --edition=2024 - 編譯，送完第一段後暫停。06-17 Windows CLI 執行 `fetch --port net:127.0.0.1 -D /SmallCard/PALM --name SAMPLE.BIN --output NEW_DIR`。每 25 ms 檢查 .incomplete 及檔長，僅在 0 < 檔長 < 131073 時 Popen.terminate()。target/m7-vfs/win-stop-lab-5lemgn0n/ 的 hit、exit 為 65536、1。殘檔逐位元組符合 06-18 來源前綴，標記保留。未連實機。

### 06-20　m130 Windows 無卡（2026-12-23）

增量前 HEAD 與 origin 同為 `0835418`，只改 doc/task/m7-vfs.md。保留未追蹤 AGENTS.md、status.md。兩平台發行檔 SHA-256 與 06-17 相符，沿用該次建置與測試。使用者確認 m130／4.1.2 空槽、Direct Serial，逐次授權。AX99100 COM8 狀態 OK。兩次均為 `pilot-link.exe list --port COM8 --max-baud 9600 -D /`，預設 30 秒。證據在 target/m7-vfs/ 各目錄的 out、err、exit。

- 首次 m130-win-nocard-ox6866e0 退出 1，Serial handshake 存取被拒，未通知按鍵即停止。主機有 Hotsync.exe，未直接證實占用。
- **無卡 PASS。** 使用者退出 HotSync Manager 並重新授權後確認程序已退出。m130-win-nocard-d_miaxn9 退出 0，Python 斷言 stdout 去除行尾後為 No volumes。未改設定或產品。

### 06-19　m130 Windows 缺目錄及缺檔重測（2026-12-23）

增量前 `codex/m7-vfs` 與 origin 均為 `c8b1692`。只改本檔，保留既有未追蹤 AGENTS.md、status.md。使用者確認同張防寫 SD 掛載，逐次核准。沿用 06-18 證據目錄，核對 06-17 Windows 發行檔 SHA-256 相符及 AX99100 COM8 狀態 OK。各次均為 9600 baud、預設 30 秒。

- **缺目錄 PASS。** 12 月 22 日重新待機後執行一次 `pilot-link list --port COM8 --max-baud 9600 -D /card1/PALM/M7NONE`。m130-missing-path2/ 記錄 VFSFileOpen 0x2a08，退出 1，stdout 空白。
- **缺檔首次交握逾時。** 12 月 22 日 m130-missing-file/ 在 Serial handshake 退出 1，未送達缺檔請求，該輪停止。保留原始輸出。
- **缺檔重測 PASS。** 12 月 23 日依使用者新指示只執行一次 `pilot-link fetch --port COM8 --max-baud 9600 -D /card1/PALM --name M7NONE.BIN --output NEW_DIR`。m130-missing-file2/ 記錄完整路徑及 VFSFileOpen 0x2a08，退出 1，stdout 空白。Python 斷言兩次缺項回覆、退出碼及 stdout 符合預期，新的 files/ 僅含 .incomplete 和 M7NONE.BIN，皆為 0 bytes。不可使用此空檔。CLI 只顯示數值碼，依 [Palm OS 4 SDK VFSMgr.h](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Extensions/ExpansionMgr/VFSMgr.h#L246) 對應 vfsErrFileNotFound。未改產品、未重跑 Cargo。

### 06-18　m130 Windows 取檔及負向測試（2026-12-22）

增量前 `f65449e`。只改本檔，保留既有未追蹤 AGENTS.md、status.md。以下沿用 06-17 發行檔與同張防寫 SD，證據相對 target/m7-vfs/p06-3q0cw_f9/retry-yMOXM1Mw/。使用者逐次核准，啟動前核對 SHA-256 與 AX99100 COM8。

- **取檔 PASS。** 分別執行 `pilot-link fetch --port COM8 --max-baud 9600 -D /card1/PALM --name ZERO.BIN --output NEW_DIR` 及改用 SAMPLE.BIN 的命令，各自獨立連線及全新目錄，均退出 0。m130-zero/files、m130-sample/files 無 .incomplete，0、131073 bytes 與合成來源逐位元組相符，SHA-256 皆同 06-3。
- **輸出衝突 PASS（本機）。** Windows 與 PilotLinkM1 各執行 `pilot-link fetch --port net:127.0.0.1 -D /card1/PALM --name SAMPLE.BIN --output EXISTING_DIR`。兩者在開啟連線前退出 1，只有原有 SAMPLE.BIN，內容未變。見 conflict-nt-292v5vxy、conflict-posix-ot37e92w。
- **交握逾時。** `pilot-link list --port COM8 --max-baud 9600 -D /card1/PALM/M7NONE` 首次在 Serial handshake 退出 1，未測到缺目錄即停止（m130-missing-path/）。

### 06-17　續頁錯誤後核對前綴並擴大重讀（2026-12-22）

增量前 `codex/m7-vfs` 與 origin 同為 `661ba31`。使用者核准續作 Phase 06，另核准隔離驗證後修改 src/protocol/dlp.rs、tests/vfs.rs，保留原驗收條件。依計畫同步更新 README.md 及本檔。AGENTS.md、status.md 仍為既有未追蹤檔。證據相對 target/m7-vfs/p06-3q0cw_f9/。

- **回歸。** retry-yMOXM1Mw/copy/ 先用原產品搭配新增案例，`cargo test --locked --offline --release --test vfs` 在預期的重讀命令斷言失敗，收到 0x45 關檔，預期 0x51（before.log）。副本修正後相同案例 PASS（after.log）。只在非零游標被拒 0x0004 時由零加倍重讀，按順序核對已列名稱、類型，僅追加新項目。重讀前綴變更、沒有進展或達上限再遭拒即失敗。上限為 16 位元 PADP 框扣 8 bytes DLP 標頭後取偶數 65526。正常續頁與原錯誤處理保留。
- **隔離 T615C／4.1。** 依 06-12 同環境，以 pages.img 新副本和修正後副本 CLI 列 PAGES。control/trace、out、err、exit 顯示 0x4108 首批 1188 筆，0x94c0 被拒，0x8210 從零重讀回 1536 筆、ffffffff。退出 0，逐行比對 File F0000.TXT 至 F1535.TXT 全符。重讀 PASS，原游標續頁仍 FAIL。兩檔與套用後工作樹以 cmp 比對相符。
- **雙平台。** Windows GNU 與 PilotLinkM1 均在倉庫根目錄依序執行 `cargo test --test vfs`、`cargo test`、`cargo build --verbose`、`cargo build --release --bin pilot-link`、`cargo test --release --test vfs -- --nocapture` PASS，各 66 項測試、20 個 CLI 情境，既有警告仍在。見 retry-yMOXM1Mw/ 下 win、linux 各 0 至 4.log。Windows 發行檔 SHA-256 `4a69361e994242cacb71da6e02c81cd0a29637b653b1b40ff5341ee145732285`，Linux `4159b80a87240481dd49aa75551588f3b40deabababffd07d65f551585c2743b` 與隔離驗證相同。
- **回歸矩陣。** Linux 新發行版以 sony.img 新副本重跑 06-9 七次 T615C 操作，退出皆 0，清單及二進位內容與 06-9 逐位元組相符，無未完成標記（regress-bAMcmN7l/sony/）。控制程式及服務已退出。Windows T615C 代理加上 --force-bind 127.0.0.1 後自動審核仍拒絕啟動，原因僅 blocked by policy，未驗證。HandEra 拒絕與 Tungsten T RAM 四格未進入修改路徑，沿用 06-2。

**m130 Windows。** 各次均已獲使用者核准。第一次預檢未見讀卡機即停，重新確認後第二次檢查通過。磁碟 6、K:、SD/MMC、防寫、容量、分割區、識別及可用量均同 06-4，核對 tree.json 及既有非測試檔中繼資料，未讀其內容。1538 個合成檔逐位元組與來源及 files.json 相符。另獲准後核對識別並安全退出一次，No Media、0 bytes、0 分割區。使用者確認同卡已放回 m130，COM8、9600，預設 30 秒。Win32_SerialPort 未列此埠，以 PnP 核對 AX99100 正常後才啟動。新發行版逐次執行 `pilot-link list --port COM8 --max-baud 9600 -D PATH`。/、/card1、/card1/PALM、/card1/PALM/EMPTY 皆退出 0，卡根三項、PALM 六項與預檢相符（兩檔名為大寫），空目錄正確。/card1/PALM/PAGES 等待 HotSync 交握逾時，退出 1，未進入列舉，已停止。見 retry-yMOXM1Mw/m130-{vol,root,palm,empty,pages}/。尚無實機游標紀錄。

**PAGES 再測 PASS。** 使用者重新確認掌機待機並核准一次同命令重測（m130-pages2/）。退出 0，Python 核對 1536 行均為 File，每個 F0000.TXT 至 F1535.TXT 各一次。僅證明輸出，未擷取 m130 的實際游標及重讀次數。`rustfmt --check --edition 2024 --config skip_children=true src/protocol/dlp.rs tests/vfs.rs`、`git diff --check`、harness-validator retrospective --base 661ba31 --strict PASS，含既有兩份保留檔。工具的兩筆完工聲明均屬先前階段，尚未完成 Phase 06。

### 06-1　固定發行版

使用者核准 [Phase 06 計畫](../milestone/m7-vfs.md)，實機操作前另行確認。分支 `codex/m7-vfs`，規劃前 `304a351`，執行前 `c6e422b583bf749a13ba4518c16ed38d758b9255`。Planning Harness PASS。執行期只改本檔及 README.md，起點未追蹤 AGENTS.md、status.md 保持原狀。本增量只改本檔。

兩平台均從倉庫根目錄重驗。依序執行 `cargo test --test vfs`、`cargo test`、`cargo build --verbose`、`cargo build --release --bin pilot-link`、`cargo test --release --test vfs -- --nocapture`，全部 PASS。各 66 項測試及 14 個 release CLI 情境通過，仍有既有未使用項目警告。證據相對 `target/m7-vfs/p06-3q0cw_f9/`，依序 0 至 4。

| 平台 | 記錄 | release pilot-link SHA-256 |
|---|---|---|
| Windows GNU | win0.log 至 win4.log | `088da78433ff3bb220f442694d26d9fdc0b15349696a1beb0fd161d9be448f0b` |
| Debian 13.8 WSL2 PilotLinkM1 | linux0.log 至 linux4.log | `ac0e685fe9472fce738e97a115bae283ef0da6818b72e0f079777fdb2aae1885` |

沿用 05-4 建置路徑。合成 NET 端在收到 131072 bytes 後，short 由對端關閉寫入方向，timeout 保持連線但不再送資料。兩平台均退出 1，殘檔符合前綴且保留 `.incomplete`，重連退出 0。此檢查只驗證失敗判讀，實機須另確認主機中止方法。下一步為獨立模擬器回歸。三格實機、平台負向實測與六格回歸均為 UNVERIFIED，尚未驗收。

### 06-2　HandEra 與 Tungsten T 回歸

增量前 `94c7f8d`，只改本檔。使用 06-1 發行版及同一證據目錄，四格皆 PASS。實機未操作。

| 平台與隔離環境 | 命令、觀察與證據 |
|---|---|
| Windows GNU，CloudpilotEmu 2.3.0 Edge，HandEra 330／3.5.2 | 使用者啟動既有 SerialLoom，確認 COM7、COM13 均為虛擬埠。橋接 COM7，`pilot-link list -D / --port COM13 --timeout-secs 15` 退出 1，DLP 0x0002 明示 VFS not supported。handwin.log、m4-win-tl1cdQ/。 |
| PilotLinkM1，CloudpilotEmu 2.3.0 Chromium，HandEra 330／3.5.2 | `pilot-link list -D / --port /dev/pts/1 --timeout-secs 8` 同樣退出 1 並回報不支援。handlin.log、WSL /tmp/pilot-link-m5.qp9m5mba/。 |
| Windows GNU，Palm OS Simulator Tungsten T／5.0 NetLib | 46 庫、NetworkDB 取回 1 份，twlist.log、twfetch.log、twfetch/、tw-*.txt。 |
| PilotLinkM1，Wine 32 位元 Palm OS Simulator Tungsten T／5.0 NetLib | 初次 tllist.log 逾時，隔離副本的主機名含誤輸入的自動化指令且位址空白。修正後核對主機名 !! 及 127.0.0.1，重測 46 庫、取回 1 份。tl2list.log、tl2fetch.log、tl2fetch/、tl2-*.txt。 |

兩平台各執行 `pilot-link list --port net:127.0.0.1 --timeout-secs 15`、`pilot-link fetch --name NetworkDB --output NEW_DIR --port net:127.0.0.1 --timeout-secs 15`，再以 `file --header --list`、`file -H`、`file -l` 檢視取回的 NetworkDB.pdb。五條命令均退出 0，標頭與 8 筆項目對照首批同平台檔案完全相同。待辦為 T615C 兩格、三格實機、平台負向案例及交付。

### 06-3　T615C NetSync 回歸

增量前 `277ed5e`，只改本檔。沿用 06-1 發行版及證據目錄。

**PilotLinkM1 PASS。** CloudpilotEmu 2.3.0、Chromium、Sony T615C／4.1、NetSync 回環代理。以 Phase 04 的 p04/sony.img 副本掛載 M7CARD。每次獨立執行 `pilot-link list --port net:127.0.0.1 --timeout-secs 15 -D PATH`，依序列 /、/M7CARD、/M7CARD/PALM，再以 `pilot-link fetch --port net:127.0.0.1 --timeout-secs 15 -D /M7CARD/PALM --name NAME --output NEW_DIR` 分別取回 zero.bin、sample.bin，最後重連列 PALM。六次均退出 0。卡根有 PALM，PALM 前後均列出 EMPTY、PAGES、SAMPLE.BIN、ZERO.BIN、Launcher，類型相同。兩檔無殘留標記，與本機合成來源及 `mtype` 從映像讀出的內容逐位元組相同。

- zero.bin 0 bytes，SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。
- sample.bin 131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`。
- 證據 sl/ 下的 vol、root、palm、zero.bin、sample.bin、again 各 .log 及兩個 .bin-out/。WSL 同檔重導使部分等待訊息被 stdout 覆蓋，保留原始記錄，列舉內容完整，取檔另核對實體輸出。

**Windows GNU UNVERIFIED。** 自動審核拒絕啟動限 127.0.0.1:8670 的 Cloudpilot 代理，改用獨立的一日 TLS 憑證仍被拒，未提供具體原因。未安裝憑證或變更系統設定。Windows 未開始 HotSync。已結束本輪服務。共五格回歸通過。實機尚未操作，下一步待確認 m130 專用 SD 卡唯讀預檢。三格實機、兩平台負向實測、Windows T615C 及最終交付仍待完成。

### 06-4　m130 Windows 同步前唯讀預檢

增量前 `2ba2076`，只改本檔。使用者確認專用 SD 已 LOCK 並核准一次唯讀核對。Windows `Get-Disk`、`Get-Partition`、`Get-Volume` PASS，唯一有媒體的 SD/MMC 插槽，磁碟 6、K:、唯讀，14745600 bytes，分割區偏移 29184、長度 14716416，FAT 容量 14696448、可用 14319616。識別與 Phase 04 相符。

Python 逐層核對路徑、目錄、原有檔案中繼資料及合成檔大小與 SHA-256，讀取前後核對磁碟區識別，PASS。EMPTY 為空，PAGES 1536 個連號檔案，兩個 bin 符合 06-3 所列長度及摘要。共 1538 筆，清單與 m130-presync-lxzw9fmn/files.json 逐位元組一致，SHA-256 `2ed95ae9f647e06d1ad5dd92cbc5452bb1f006b948ec4d6f12ec745cdf822ac4`。本機證據見 06-1 目錄 sd-check.json、sd-files.json。未讀其他檔案內容、未寫卡或啟動 HotSync。預檢不抵 Rust 實測。使用者另核准一次安全退出。複核裝置、防寫及磁碟區相符後，Windows Shell `InvokeVerb('Eject')` 一次。sd-eject.json 的 Mounted=1 表示仍有一筆磁碟區物件，複查 K: 僅留空槽，磁碟 6 為 No Media、0 bytes、0 分割區，無檔案系統，退出 PASS。下一步為 m130 Windows 單次列卡，待確認。

### 06-5　m130 Windows 列卡

增量前 `6debcfa`，只改本檔。使用者確認 Palm m130／Palm OS 4.1.2、同張 LOCK SD、RS-232、COM8 已就緒並核准單次列卡。核對 AX99100 COM8 狀態 OK 及 06-1 發行檔摘要。從根目錄執行 `target/release/pilot-link.exe list --port COM8 --max-baud 9600 -D /`，退出 0，唯一結果 `Volume /card1`，PASS。證據在 06-1 目錄 m130-win-vol/，含命令、stdout、stderr、退出碼。未取檔。下一步為已另行核准的單次卡根列舉。

### 06-6　m130 Windows 卡根

增量前 `fa74e41`，只改本檔。使用者確認 06-5 裝置與防寫卡維持原狀，核准一次。執行 `target/release/pilot-link.exe list --port COM8 --max-baud 9600 -D /card1`，退出 0。PALM、Audio、System Volume Information 均為目錄，與 06-4 根清單一致，PASS。未進入任何子目錄。證據見 m130-win-root/。下一步確認 PALM 第一層。

### 06-7　m130 Windows PALM

增量前 `d848799`，只改本檔。使用者確認 06-5 裝置與防寫卡維持原狀，核准一次。執行 `target/release/pilot-link.exe list --port COM8 --max-baud 9600 -D /card1/PALM`，退出 0。四個目錄 Launcher、programs、EMPTY、PAGES 及兩檔 ZERO.BIN、SAMPLE.BIN，與原版 run-_wqigh0r 一致，與讀卡機相較僅兩檔大小寫不同，PASS。證據見 m130-win-palm/。下一步確認 EMPTY。

### 06-8　m130 Windows 空目錄阻礙

增量前 `8c3bed5`，只改本檔。使用者確認 06-5 裝置與防寫卡維持原狀，核准一次。執行 `target/release/pilot-link.exe list --port COM8 --max-baud 9600 -D /card1/PALM/EMPTY`，預期退出 0 並顯示 Empty directory，實際退出 1，stdout 空白，stderr 為 `VFSDirEntryEnumerate: Palm DLP status 0x290d`，FAIL。見 m130-win-empty/。已停止實測，未重試。掌機畫面及實際封包未確認。

**離線定位。** 06-4 已證實目錄為空。對照本檔 Phase 04 引用的 Palm OS 4 SDK expErrEnumerationEmpty。src/protocol/dlp.rs 第 451 行只在列磁碟區時接受 0x290d，directory 第 533 行將首個 0x51 的同一狀態直接傳回。tests/vfs.rs 第 226 行只給成功空頁。從記憶體擷取該測試 empty 案例，以 `rustc --edition=2024 --test -` 建立本機合成端，保持同一 06-1 Windows release CLI、請求及關檔和 EndOfSync 檢查。只切換 0x51 的回覆，成功空頁退出 0 且輸出符合預期，0x290d 重現同一錯誤，測試在預期成功斷言失敗。見 empty-control/ok.log、290d.log。未改追蹤的測試或程式。

**待核准修正。** 建議只在首次列目錄且游標為零時將 0x290d 視為空目錄，後續頁及其他錯誤維持失敗。提請擴充至 src/protocol/dlp.rs、tests/vfs.rs，沿用本檔記錄。驗收條件與矩陣不變。先確認修正前回歸在預期斷言失敗，再驗成功空頁、首筆 0x290d、後頁錯誤不交付部分結果及關檔收尾。重跑兩平台測試、建置及受影響回歸，記錄新摘要。實機重測另行確認。Windows T615C 仍受 06-3 的代理啟動限制，三格實機均未通過，README、完整技術驗證、驗收與 PR 尚待完成。

### 06-9　m130 空目錄修正

使用者核准 06-8 所提修正。增量前 `f2ad786493dac8286ca4f0e74a5f4a4ea9dff017`，分支 `codex/m7-vfs`，核准路徑為 `src/protocol/dlp.rs`、`tests/vfs.rs` 和本檔。保留未追蹤 AGENTS.md、status.md。先重現首筆 0x290d，確認後頁錯誤不交付部分結果，再執行兩平台回歸與建置。實機重測另行確認。

**離線修正與回歸。** 兩平台以同一份新增的 tests/vfs.rs 執行 `cargo test --test vfs -- --nocapture`。修正前均在 empty-status 成功斷言失敗，明示 0x290d。初次在 request 層比對仍同樣失敗，因傳輸回傳原始框，one 解析時才產生 Palm 錯誤。改在 directory 解析首筆回覆時辨認 0x290d。游標 0 已加入防重集合，不會在後頁再次發出。成功空頁及首筆 0x290d 均顯示 Empty directory 並退出 0。首頁有一檔、第二頁回同一錯誤時退出 1，stdout 為空且 stderr 保留錯誤碼。均核對關檔與 EndOfSync。

Verification: Windows GNU 與 Debian 13.8 WSL2 PilotLinkM1 於倉庫根目錄依序執行 `cargo test --test vfs -- --nocapture` PASS、`cargo test` PASS（各 66 項）、`cargo build --verbose` PASS、`cargo build --release --bin pilot-link` PASS、`cargo test --release --test vfs -- --nocapture` PASS（各 16 個情境）。既有未使用項目警告仍在。Windows `rustfmt --check --edition 2024 --config skip_children=true src/protocol/dlp.rs tests/vfs.rs` PASS。06-1 證據目錄 empty-fix/ 下 win、linux 各有 before-0.log、after-0.log（首次未生效）、fixed-0.log 至 fixed-4.log（最終五項檢查）。

| 發行版 | 修正後 SHA-256 |
|---|---|
| Windows GNU | `3628c4374fce60ff26bc7585d33025e462225f9e3ee0becee730b34145795794` |
| PilotLinkM1 | `35d2afd4b65ad7926f9f69181e4d8fc924a48f751f8ed3def7f511d625704b21` |

**受影響的模擬器回歸。** PilotLinkM1 使用新發行版，依 06-3 相同的 CloudpilotEmu 2.3.0 T615C／4.1 NetSync 隔離環境與命令重測，在列 PALM 後增加 `pilot-link list --port net:127.0.0.1 --timeout-secs 15 -D /M7CARD/PALM/EMPTY`。共七次退出 0，空目錄顯示 Empty directory，兩檔逐位元組符合來源，長度及 SHA-256 同 06-3，重連後 PALM 五項一致。證據見 sl-fix/ 下各 .log、.err、.exit 及兩個 .bin-out/。Windows T615C 仍因 06-3 代理限制為 UNVERIFIED。06-2 的拒絕與 RAM 路徑未進入 directory，沿用原結果。m130 實機尚未重測，先前失敗紀錄保留，下一步另請確認一次 Windows EMPTY。

**增量審查。** `git diff --check`、`harness-validator retrospective --base f2ad786 --strict` PASS。五條路徑含原有未追蹤兩檔，實際差異僅核准三檔。工具辨識的兩筆完工聲明屬先前階段，本次另人工複核修正前後斷言、測試及模擬器結果。Phase 06 尚未完成。

### 06-10　m130 Windows 空目錄重測

增量前 `a80691c`，只改本檔。使用者確認 m130／4.1.2 已待機、同張防寫 SD 卡正常掛載及 COM8 不變，核准單次重測。核對 AX99100 COM8 狀態 OK，Windows 發行版 SHA-256 符合 06-9。執行 `target/release/pilot-link.exe list --port COM8 --max-baud 9600 -D /card1/PALM/EMPTY` PASS，退出 0，stdout 為 Empty directory。與 06-8 同一入口，未擷取實機封包。證據見 06-1 目錄 m130-win-empty-fixed/。下一步為 PAGES 跨頁列舉，需另行確認。

### 06-11　m130 Windows PAGES 阻礙

增量前 `696a325`，只改本檔。使用者確認同張防寫卡、COM8、9600 baud，核准單次列舉。06-9 Windows 發行版執行 `target/release/pilot-link.exe list --port COM8 --max-baud 9600 -D /card1/PALM/PAGES`，預期 F0000.TXT 至 F1535.TXT 各一次。實際退出 1，VFSDirEntryEnumerate 回報 0x0004，stdout 0 bytes，FAIL。見 m130-win-pages/。未重試，未取檔。未擷取本次逐框資料，m130 失敗頁次、游標及拒絕原因均 UNVERIFIED。

**離線對照。** 0.12.5 include/pi-dlp.h 將 0x0004 列為 dlpErrParam。Phase 04 的 p04/slarge/trace 是 T615C 的原版記錄，首次請求 0x4108 bytes，首批 1188 筆、游標 0x94c0，沿用游標及請求量後收到 d1 00 00 04。用記憶體中的 tests/vfs.rs pages 合成端、`rustc --edition=2024 --test -` 與 06-9 Windows CLI 核對首批 1188 筆、游標 0x94c0 及下一請求。第二頁正常回 348 筆時清單 1536 筆完整通過，僅將第二頁換成 0x0004 即在成功斷言重現失敗。見 pages-control/ok.log、param.log。此對照只能確認 CLI 的處理，不能解釋裝置為何拒絕。不可將錯誤當作列舉終點。

**待決策。** 06-9 空目錄修正已通過實機重測。建議先在隔離 T615C／4.1 載入 Phase 04 pages.img 副本，擷取 Rust 發行版列舉的請求與回覆，再以本機診斷副本只改每頁請求量，比較游標、筆數及結束狀態，保留原驗收條件。改變實驗條件前待核准。未核准修改產品程式或再次操作實機。三格實機、Windows T615C、平台負向實測、README 與驗收仍待完成。

### 06-12　PAGES 跨頁列舉診斷（2026-12-22）

增量前 `codex/m7-vfs` 與 origin 同為 `9d909f6`。核准 06-11 實驗，只提交本檔，保留未追蹤 AGENTS.md、status.md。證據在 `target/m7-vfs/p06-3q0cw_f9/pages-5LGz3B0B/`。PilotLinkM1、CloudpilotEmu 2.3.0、T615C／4.1、NetSync 回環代理，同一隔離工作階段掛載 p04/pages.img 新副本。原圖及副本實驗後 SHA-256 均符合前次交接。首次插卡後畫面轉到卡片啟動器，等待交握逾時，未送 0x51（release/），回到 HotSync 後開始對照。

假設請求過大導致續頁遭拒，縮小後應能取得第二頁。基準為 06-9 Linux 發行檔，摘要相符。在 copy/ 只改 src/protocol/dlp.rs 的 0x4108u32 請求常數，保留回覆上限。以 Rust 1.100.1 執行 `cargo build --release --locked --offline --bin pilot-link`，兩次成功，差異見 size.diff、short.diff，摘要見 small/hash、short-hash。各自獨立連線執行 `pilot-link list --port net:127.0.0.1 --timeout-secs 15 -D /M7CARD/PALM/PAGES`，以 strace -xx -s 40 保留網路呼叫前段。

| 證據目錄 | 每次 0x51 請求 bytes | 首頁狀態／筆數 | 回傳及次頁送出游標 | 次頁狀態 | 退出碼 |
| --- | --- | --- | --- | --- | --- |
| base | 0x4108 | 0x0000／1188 | 0x94c0 | 0x0004 | 1 |
| small | 0x2008 | 0x0000／585 | 0x4960 | 0x0004 | 1 |
| short | 0x00e8 | 0x0000／16 | 0x0240 | 0x0004 | 1 |

**三組完整性均 FAIL。** Python 複核各組 trace、out、err、exit。初始游標皆為零，同次連線第二次請求只替換游標，回覆均為 `d1 00 00 04`。stdout 全空，無法核對 1536 筆名稱及類型。short 首頁已使用短參數格式 20 e8，仍在第二次失敗。縮小請求量未解決問題，停止調整。尚無法判定哪個參數遭拒，不將錯誤視為終頁。建議先比對可信的成功續頁紀錄或協定定義，再決定下一個單變因實驗。未啟動新實驗，控制程式與實驗服務均已退出。未變更產品或重跑整套測試，未操作實機，維持 Phase 06。

### 06-13　續頁協定與既有封包比對（2026-12-22）

增量前 `codex/m7-vfs` 與 origin 同為 `daadb64`。使用者核准離線比對，只更新本檔。保留未追蹤 AGENTS.md、status.md。假設 Rust 送錯欄位或游標，應可從 SDK、原版與封包找出差異。若第二次呼叫一律被拒，則終止游標也應失敗。

**協定。** Palm OS 4 SDK [DLCommon.h](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Core/System/DLCommon.h#L3467-L3517) 定義請求依序為 FileRef、UInt32 游標、UInt32 回覆緩衝區上限，偏移 0、4、8。[VFSMgr.h](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Extensions/ExpansionMgr/VFSMgr.h#L125-L191) 定義 FileRef 為 UInt32，起訖為 0、0xffffffff。依欄位共 12 bytes，與 SDK 的 4 bytes 總長註解矛盾。封包 51 01 20 0c、0.12.5 libpisock/dlp.c:4488 與 src/protocol/dlp.rs:532 都用 12 bytes。回覆先給游標再給筆數。SDK 留有狀態處理待釐清的註解，[0x0004](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Core/System/DLCommon.h#L233-L237) 只表示參數無效。[上游 #9](https://github.com/desrod/pilot-link/issues/9) 處理 C 端誤判負值，無法解釋裝置已送出的錯誤。

**封包複核 PASS，真正續頁成功仍為 UNVERIFIED。** 下列相對 target/m7-vfs/。Python 逐組抽取兩次 0x51 及 0xd1，斷言起始游標為零、第二次沿用目錄參照與緩衝區大小、原樣送回首批游標。確認以下差異。

- p04/spages/trace 首頁 256 筆已達 0xffffffff。第二次仍用參照 00100000、上限 4108，送 ffffffff，回 d1 01 00 00 20 08 ff ff ff ff 00 00 00 00，成功但零筆。這排除所有第二次呼叫必定失敗的說法。此組目錄較小，無法單獨歸因於游標。
- p04/slarge/trace 在兩次請求間查詢檔案，p04/senum/trace 直接續頁，均為 1188 筆、0x94c0、d1 00 00 04。06-12 的 base、small、short 也都在第二次收到相同錯誤。無須插入逐檔操作就能重現。tests/vfs.rs:228 的 0 → 7 → 終止及 06-11 pages-control 成功例均為合成回覆。既有 trace 和本次公開資料檢索均未找到非終止游標成功取回下一批的裝置證據。另有兩份 SJ30 live.log 無法讀取。
- 重驗 p04/pages.img 摘要。從 p04 執行 `../pkg/usr/bin/mshowfat -i pages.img ::PALM/PAGES` 得叢集 4–8、74–93。依開機磁區算得每叢集 2048 bytes，串接目錄後核對前兩項為 . 和 ..，後續 1536 個短檔名逐一相符。三組游標均等於 (筆數 + 2) × 32。0x94c0、0x4960、0x0240 分別對準 F1188.TXT、F0585.TXT、F0016.TXT。最小案例仍在首個叢集，失敗不要求跨叢集。此對應限本映像，不能自行推算或改寫正式游標。

**判讀與提案。** 未觀察到 Rust 欄位錯置或游標傳遞錯誤。待區分裝置對非終止游標的檢查與首頁未列完後的內部狀態。建議待核准後在隔離 T615C 重建 short 對照，每次從相同初始副本開始，僅將實驗組第二次請求的游標換成 0xffffffff。若僅實驗組成功回零筆，支持游標值影響拒絕。若均被拒，優先檢查未列完時的狀態。無論結果均不計為完整列舉。未執行此提案，未改產品、跑 Cargo 或操作實機，未推定 m130 同因。

### 06-14　第二次請求的游標對照（2026-12-22）

增量前 `codex/m7-vfs` 與 origin 均為 `dfcbfa6`。使用者核准 06-13 提案，只提交本檔。保留未追蹤 AGENTS.md、status.md。證據相對 `target/m7-vfs/p06-3q0cw_f9/cursor-Snl2krYP/`。PilotLinkM1、CloudpilotEmu 2.3.0、T615C／4.1、NetSync 回環代理。依 lab.sh、prepare.cjs 分別建立新瀏覽器上下文，從同一 sony-test-browser.json 載入，各掛載獨立的 p04/pages.img 副本，前後摘要均符合 06-12。

**條件。** 只在 copy/ 診斷副本沿用 short 的 0x00e8，加入第二次請求且原游標為 0x0240 時才生效的實驗開關（arm.diff）。`cargo build --release --locked --offline --bin pilot-link` PASS。兩組均核對同一執行檔 SHA-256 `207c0e1dc2d636fdc08f3d4236fd4340943c1d15fc97b1514184ce1aba7df5b7`。依序以 M7_ARM=control、stop 執行 `pilot-link list --port net:127.0.0.1 --timeout-secs 15 -D /M7CARD/PALM/PAGES`，各一次。以 strace -xx -s 512 記錄，兩目錄各保留 trace、out、err、exit、before.png。

**單變因核對 PASS。** Python 逐位元組斷言兩組首頁請求相同，回覆 238 bytes 完全一致（SHA-256 `dfaac99eaaddbdc39fce261b837d0eadb3cbcd4074537a7ec0123ebeb2795c8c`），游標 0x0240、16 筆、屬性 0x20、F0000.TXT 至 F0015.TXT。第二次 DLP 請求均 16 bytes，只有偏移 8 至 11 不同。

| 組別 | 第二次 DLP 請求（hex） | 回覆（hex） | CLI |
| --- | --- | --- | --- |
| control | 5101200c 00030000 00000240 000000e8 | d1000004 | 退出 1，stdout 空白 |
| stop | 5101200c 00030000 ffffffff 000000e8 | d1010000 2008 ffffffff 00000000 | 退出 0，僅首頁 16 個 File |

**完整列舉兩組均 FAIL。** 首頁未列完時，改成終止游標就成功回零筆，符合 06-13 第一項預測。未列完本身不足以解釋所有第二次請求遭拒。終止可能走不同的處理流程，尚不清楚為何拒絕原游標。stop 漏掉 F0016.TXT 至 F1535.TXT 共 1520 筆，不採作產品修正。下一步建議在相同隔離條件下，只把第二次游標設為起始值 0，檢查是否重回首頁、接續下一批或被拒，分辨裝置是否保留列舉位置。待核准，未執行。控制程式和服務已退出，四個監聽埠均關閉。未改產品、未跑完整套件、未操作實機，m130 未驗證。

### 06-15　第二次請求改送起始游標（2026-12-22）

增量前 `codex/m7-vfs` 與 origin 同為 `4aa1f21`。使用者核准 06-14 提案，只提交本檔，保留未追蹤 AGENTS.md、status.md。證據在 `target/m7-vfs/p06-3q0cw_f9/zero-CKkSfOEy/`。若零游標能依目錄參照自動續列，應從 F0016.TXT 開始。若重列，應再收到 F0000.TXT 起的 16 筆。

**條件。** 沿用 06-14 的 PilotLinkM1、CloudpilotEmu 2.3.0、T615C／4.1、NetSync 回環代理、lab.sh、prepare.cjs、初始瀏覽器狀態與獨立卡片副本。兩組各用新瀏覽器上下文。copy/ 僅變更診斷開關及替換值，見 arm.diff。獨立目錄執行 `cargo build --release --locked --offline --bin pilot-link` PASS。兩次均核對同一執行檔 SHA-256 `942679432a789bb68299a46c5c0253346151915004243486b28afb992a24e2cb`。按 06-14 相同 CLI 及 strace 參數，以 M7_ARM=control、zero 各跑一次，證據見各組 trace、out、err、exit、before.png。

**單變因核對 PASS。** Python 斷言兩組首頁請求與回覆逐位元組相同，238 bytes 回覆摘要與 06-14 一致，含 16 筆屬性 0x20 的 F0000.TXT 至 F0015.TXT。第二次 DLP 請求僅游標欄位內偏移 10、11 兩個位元組改變（從封包開頭以 0 起算）。

| 組別 | 第二次 DLP 請求（hex） | 第二次回覆 | CLI |
| --- | --- | --- | --- |
| control | 5101200c 00030000 00000240 000000e8 | d1000004 | 退出 1，Palm DLP status 0x0004 |
| zero | 5101200c 00030000 00000000 000000e8 | 0x0000，16 筆，游標 0x0240，全部 238 bytes 與首頁相同 | 退出 1，repeated directory cursor |

**完整列舉兩組均 FAIL。** 兩組 stdout 空白，均無第三次 0x51。零游標重列首頁，排除在此條件下靠同一目錄參照加零游標自動續列。仍無法判定裝置內部是否保留位置或為何拒絕 0x0240。建議下一步在隔離模擬器唯讀追蹤 0x51 的參數檢查及 VFS 呼叫結果，定位 0x0004 產生處，待核准。未改產品、未跑完整套件、未操作實機。兩卡片副本摘要複核通過，控制程式與服務均已退出，四個監聽埠已關閉。

**證據異動。** 準備時誤在 06-14 副本重跑建置，cursor-Snl2krYP/build.log 已被增量建置輸出覆寫，原建置日誌未復原。hash 重新產生，執行檔摘要與 06-14 紀錄一致。未重跑舊實驗，已用 06-14 原始 trace 重新核對兩組請求與回覆通過。

### 06-16　T615C 唯讀追蹤 0x51（2026-12-22）

增量前 `codex/m7-vfs` 與 origin 均為 `c638af8`。使用者核准隔離模擬器唯讀追蹤，只提交本檔，保留未追蹤 AGENTS.md、status.md。要區分 DLP 入口參數檢查直接拒絕與 VFS 回錯後由 DLP 轉碼。未改產品、ROM、原始模擬器或卡片來源。

**條件與證據。** PilotLinkM1、CloudpilotEmu 2.3.0、Sony T615C／4.1、NetSync 回環代理。沿用 06-15 的診斷執行檔（摘要相符）、M7_ARM=control、0x00e8、獨立瀏覽器上下文與 pages.img 新副本。每次以 `pilot-link list --port net:127.0.0.1 --timeout-secs 15 -D /M7CARD/PALM/PAGES` 重現 0x0004，退出 1、stdout 空白。證據位於 `target/m7-vfs/p06-3q0cw_f9/trace51-kem5xSFA/`。以暫存目錄解出的 WABT 及 m68k objdump 檢查副本，Playwright 只對測試頁提供加入觀測點的 WASM。記錄指令位址、暫存器與既有讀取的回傳值，未改來賓資料、分支或回傳值。原始 WASM 前後 SHA-256 一致。

- control/ 首輪含模擬器輔助呼叫，90000 筆上限只涵蓋前 5 次 VFS 返回，無法判定。pass2/control/ 收窄觸發條件，捕獲兩次請求及錯誤路徑。pass3/control/ 進一步記錄驅動程式比較與回寫游標時讀到的數值。各輪保留 cpu.log、trace、err、exit、out。pass2、pass3 的 DLP 首頁摘要與 06-14 相同，第二次均原樣送回 0x0240。
- 在證據目錄執行 `sha256sum -c checks.sha` 與 `python3 verify.py` PASS。後者以本機初始狀態中的 ROM 核對 pass3 指令碼、分支與數值，並核對封包及 CLI。cpu.log 為十六進位 PC、函式參數、D0–D7、A0–A4。一般列依 PC 和 ROM 指令碼篩選。pass3 第二欄 ffffffff 表示額外觀測，第三欄是函式回傳值。

**定位結果 PASS。** 以下為本次 ROM 的執行位址，不能直接套用其他版本。

1. 兩次均從 0x10051F7E 進入，通過非空與長度至少 12 bytes 的檢查到達 0x10051FC6，未走 0x10051FC0 的參數錯誤。0x1005206A 執行 A348、D2=20，對應 [VFSMgr.h 的 VFSDirEntryEnumerate](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Extensions/ExpansionMgr/VFSMgr.h#L286)。
2. 首頁 17 次 VFS 呼叫均成功。16 筆加標頭已用完 232 bytes（8 + 16 × 14）。第 17 次呼叫前 A4 保存 0x0240。MSFSDirEntryEnumerate 在 0x1024EFC4 讀出的內部位置已前進至 0x0260。DLP 回來才在 0x100520B4 發現 14 bytes 放不進剩餘的 0 bytes，跳至 0x100520EE。0x100520F6、0x100520F8 寫入先前保存的 0x0240 和筆數 16。封包只含 F0000.TXT 至 F0015.TXT。
3. 第二次的第一次 VFS 呼叫，0x1024E544 比較 D7=0x0240 與 A2+0x12A 讀出的 0x0260。0x1024E548 未跳往相等分支，經 0x1024E54A 到 0x1024E554，驅動程式設定 D0.w=0x0502（[sysErrorClass](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Core/System/ErrorBase.h#L123) 加 [sysErrParamErr 的 2](https://github.com/jichu4n/palm-os-sdk/blob/1fa22066/sdk-4/include/Core/System/SystemMgr.h#L697)）。0x101DAB02 和 0x1005206E 都觀察到 0x0502。
4. DLP 錯誤轉換函式在 0x10050C70 比對 0x0502，0x10050C76 設定 4。0x10052168 取得 D3.w=4，送出 d1 00 00 04。驅動程式的游標不一致已足以解釋本次拒絕。

**完整列舉仍 FAIL。** 直接改送 0x0260 有漏掉 F0016.TXT 的風險，不推算正式游標、不吞錯。下一步建議先離線評估 DLP 回覆大小上限及無遺漏的列舉方案，單頁容納合成目錄仍不算跨頁成功。未改驗收條件，未重跑 Cargo、未操作實機，m130 同因與否 UNVERIFIED。控制程式及服務已退出，四個監聽埠已關閉。

## Phase 05 交接（2026-12-22）

**停在 Phase 05 完成、Phase 06 待授權。** 使用者要求先記錄交接。本次僅更新本檔。交接前 `codex/m7-vfs` 本機與 origin 均為 `599ea7007ead713ad97ef1545d916b7be22bd596`。既有 `AGENTS.md`、`status.md` 未追蹤且保留原狀。後者仍記載 Phase 04，續作以本節和下方 Phase 05 紀錄為準。

- **已交付。** 核准計畫 `f6a88d8`。列舉 `c7164bc`、多框接收 `869bef9`、取檔及 CLI 回歸 `c6f07a4`、SJ30 與離線驗證 `599ea70` 均已推送。兩平台各 66 項測試、開發版與發行版建置、release CLI 14 個合成情境及 Harness 複核通過。指令、摘要與限制見下方 05-3、05-4。
- **尚待驗證。** Phase 04 的三格為原版及核准替代基準。Rust 三格實機及模擬器回歸均為 `UNVERIFIED`。尤其要核對 m130 在 9600 baud 的分段讀取、真實跨頁游標及 SJ30 原生 WinUSB 交握。未進入里程碑驗收或 PR。
- **下次起點。** 先核對分支與工作樹，閱讀[核准計畫與矩陣](../milestone/m7-vfs.md#驗證計畫)及下方 Phase 06 重測清單。先確認授權範圍，再從 m130／4.1.2 Windows RS-232 開始，逐次確認裝置、實際連接埠與測試卡防寫。先前單次授權已用完。保留 `target/m7-vfs/` 原始證據與所有鎖檔，不重跑寫卡或單次程序。

## Phase 05　唯讀命令

### 05-1　列卡與列目錄

使用者已核准計畫，規劃基準 73889a5，實作前 f6a88d8，codex/m7-vfs。既有 AGENTS.md、status.md 未追蹤且未改動。核准修改 src/bin/pilot-link.rs、src/protocol/dlp.rs、src/protocol/padp.rs、src/protocol/net.rs、src/protocol/usb.rs、tests/vfs.rs、doc/task/m7-vfs.md。規劃 harness-validator planning --strict 提案檢查 PASS。

本次改 CLI、dlp.rs 及本紀錄。對照 Phase 04 m130 run-4b51opw2/trace 空標籤與槽 1、SJ30 5B 的 d9 和非零填補。Windows `cargo test vfs` 3 項 PASS，`git diff --check` PASS。下一步處理 FileRead。三格實機、模擬器及完整雙平台檢查仍為 UNVERIFIED。

### 05-2　讀檔資料框

增量前 c7164bc，修改 dlp.rs、net.rs、padp.rs、usb.rs 與本紀錄。Windows `cargo test --lib` 42 項 PASS，`git diff --check` PASS。合成 NET 測試 09、4a、8b、8d 與回繞，拒絕超量、錯號與空框。USB PADP 重播涵蓋 12 至 15、同號重送、長標頭與一般步進恢復。9600 baud、30 秒計算上限 14400 bytes，實際吞吐 UNVERIFIED。下一步接上 fetch、失敗收尾與正常 CLI。

### 05-3　取檔及 CLI 回歸

增量前 869bef9。修改 src/bin/pilot-link.rs、dlp.rs、usb.rs、tests/vfs.rs 及本紀錄。Windows `cargo test vfs` 8 項聚焦案例通過。Windows GNU 及 Debian PilotLinkM1 `cargo test --test vfs -- --nocapture` 各 14 個情境 PASS，`git diff --check` PASS。僅本機 NET 合成端，逐框核對命令。退出 0 含無卡、列卡、根、PALM、空目錄、1536 筆跨頁、兩次取檔及重連。退出 1 含不支援、缺檔、關檔失敗、短讀及逾時。既有輸出拒寫。兩個尾段故障以合成檔長 131074 模擬剩餘 2 bytes，均保留 131072 bytes 正確前綴與標記，未再送命令。

輸出與來源逐位元組相等。Node crypto 另算同一合成序列的 SHA-256，空檔 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855，131073 bytes 為 59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff，符合步驟 8。下一步 SJ30 原生初始化。

### Phase 05　05-4 SJ30 與離線交付

Status: Complete

Verification: `cargo test` PASS，`cargo build --verbose` PASS，`cargo build --release --bin pilot-link` PASS，`cargo test --release --test vfs -- --nocapture` PASS。四條指令均於專案根目錄在下列兩平台執行。完成狀態只涵蓋 Phase 05。

增量前 c6f07a4，修改 src/protocol/usb.rs 與本紀錄。對照 Phase 04 的 sj30-delay-iwflrjnx/delay.py 描述元及 6C 轉送紀錄。先以 `cargo test --lib vfs_sj30` 確認原程式在 SJ30 profile 斷言失敗。加入 054c:0066 的 Visor 識別，允許其第一對 16 bytes 端點，核對 03、01，僅使用第二對 82/02、64 bytes 端點與有標頭的 NET 喚醒。Windows `cargo test --lib protocol::usb` 11 項 PASS，含標準機型、歧義、異常回覆與分段喚醒。未連接 USB 裝置。

| 環境 | 測試 | 建置 | release CLI |
|---|---|---|---|
| Windows GNU x86_64-pc-windows-gnu | 44 + 16 + 5 + 1，共 66 項通過 | dev、release 通過 | 05-3 的 14 個情境通過 |
| Debian 13.8 WSL2 PilotLinkM1 x86_64-unknown-linux-gnu | 44 + 16 + 5 + 1，共 66 項通過 | dev、release 通過 | 05-3 的 14 個情境通過 |

Linux 使用既有 /tmp/pilot-link-m11.YDKEXM 下 cargo 與 rustup、CARGO_TARGET_DIR=/tmp/pilot-link-m7-target。兩平台 Rust 1.100.1。六個 Rust 檔案 `rustfmt --check --edition 2024 --config skip_children=true` 及 `git diff --check f6a88d8` 通過。編譯仍有既有未使用項目警告。

**Harness 複核。** `harness-validator retrospective --base f6a88d8 --strict` PASS，9 條路徑、1 份計畫、2 筆完成紀錄（含既有 Phase 04），無發現。7 條實作與進度路徑另以 Git 差異核對。另兩條為起點即存在且先前已核准保留的 AGENTS.md、status.md，仍未追蹤，不提交。可保留逐框合成回放及先驗證實機描述元的做法。合成端能核對命令順序與資料完整性，無法判定實機速度、跨頁回覆或原生 WinUSB 連線結果。

**Phase 06 重測清單，待授權。** 依[驗證計畫](../milestone/m7-vfs.md#驗證計畫)先驗 m130／4.1.2 RS-232 Windows、PilotLinkM1，再驗 SJ30／4.1 Windows WinUSB。三格 release CLI 逐一重測列卡、根和子目錄、跨頁、空目錄、空檔與二進位檔、缺檔、衝突、重連及來源不變。每平台另測無卡與主機中止傳輸。兩平台回歸 CloudpilotEmu 2.3.0 T615C／4.1 NetSync、HandEra 330／3.5.2 Serial 及 Palm OS Simulator Tungsten T／5.0 NetLib RAM。實機與模擬器均 UNVERIFIED，未重用前次授權。README、里程碑驗收、PR 及 Ubuntu CI 待後續階段。

## 實機交接

### Phase 04　步驟 9 基準結論（2026-12-22）

Status: Complete

Verification: `python -B target/m7-vfs/sj30-6a-pusvd8wt/review.py` PASS。複核 m130 兩平台紀錄、來源與短讀前綴、SJ30 三次轉送及輸出。`git diff --check 761fb75` PASS。此狀態僅指 Phase 04 基準工作。

使用者核准 6A～9，基準 `761fb75`，步驟 9 前 `631fdde`。**Phase 04 三格基準與連線條件已達成。** 6A～8 已完成，三次單次 HotSync 均已用完，裝置正常結束，卡已退出並由使用者取出保持 LOCK。保留所有鎖及原始證據。停止於 Phase 04，未進入 Phase 05。三格 Rust VFS、Phase 06 與里程碑驗收仍待辦。下方較早的提案、待驗與格數以本節為準。

| 必要格 | 連線及基準證據（相對 target/m7-vfs/） |
|---|---|
| m130 Windows | `offline-p04-qKHTHtzM/rust-od8fgado/windows-real-1.log` 原生 COM8 CMP 9600、DLP 1.2、結束及關埠通過。依核准規則引用下列相同裝置、卡及傳輸的基準。 |
| m130 PilotLinkM1 | `m130-serial-jjs8ig01/check-m130-final.log` 清單、空檔、取檔與重連通過。原版長標頭失敗仍保留，僅 sample.bin 引用核准隔離副本 `diag-rmh41ndy`。前後 tree.json、files.json 再比對一致。 |
| SJ30 Windows | 方案 C 原版回環至 WinUSB。3D、4B、5B 列卡及目錄，6B、6C 取回兩檔，7 重連、8 來源複核均通過，詳見下方同編號紀錄。 |

**傳輸可行性與 Phase 05 缺口。** Graphify 定位後核對 src/protocol 原始碼。現有連線可承載協定，但 `dlp.rs` 的 requests 及兩種 request 只接單一回覆。需在同一工作階段驗證 c7 計數、接足同號資料並核對最終檔長。空檔不讀，錯號、零進展、越界、缺框或逾時均不得算成功。傳輸失步即停止使用該連線。

- Serial 實測 12、13、14（十六進位）每次 c7 與另一則 PADP 資料同號，15 關檔。`padp.rs` 平常加 2，整則上限 65535。需處理固定編號及恢復，按剩餘檔長和期限縮小請求。原版 65536 bytes 在 9600 baud 超出預設 30 秒。較小請求仍待 Rust 實測。
- NET 實測 09、4a、8b → 8d。每個完整資料框與回覆均計入下一命令編號，資料框沿用請求號。`net.rs` 每次只推進 1。`usb.rs` 已分流至 NetSession，但 profile 未匹配 SJ30 的 054c:0066，現有 Standard 查詢 04 也不同於實測 Visor 03、01。Phase 05 需納入該機型辨識與初始化，保留其他機型行為。方案 C 不代表 Rust 已支援此裝置。
- 短讀反例：m130 實機 `real-short-0iu0jfvu` 尾段請求 2、回報 1、未見資料框。僅 PTY 合成收到 1 byte。T615C 模擬器 `net-short-EpukJque` 宣告 2 後逾時。兩次失敗實驗均僅留 131072 bytes，不能推定裝置內部原因或 SJ30 短讀行為。未另做實機故障注入。

**Harness 最終複核 PASS（2026-12-22）。** 增量前 `f0a1eb2`。先前四項 OUTSIDE_APPROVAL 已解決。使用者核准 `.gitignore`、`AGENTS.md`、`status.md`，連同本檔共四個核准路徑。附件與工作區設定依核准規則忽略。AGENTS.md 未改動，status.md 同步本機進度，兩者保持未追蹤。以 `761fb75` 為基準執行 harness-validator retrospective --strict，指定第二批計畫與本紀錄，辨識一項完成紀錄，exit 0。重跑 review.py 與 git diff --check 通過。僅複核既有證據，未重跑實機、Cargo、雙平台建置或模擬器。

### 交接與原始證據

- **本機證據。** 以下路徑相對於 `target/m7-vfs/`。先看 `sj30-ms-gw0youw7/verify.json` 與下方來源摘要，保留 started.lock，勿重跑 write。已驗證 1538 個新增檔案，保留原有目錄、MEMSTICK.IND、PALM/volInfo.txt 及 Windows 系統目錄。核對既有項目只看中繼資料。沿用 Phase 04 的 sample.bin，勿混用 2A 合成端的不同內容。
- **轉送限制。** 重用 `sj30-msys-m0zcics_/pilot-link-0.12.5/src/pilot-xfer.exe`，建置與雜湊見下文。`sj30-2b-fix-l6t0lbti/bridge.py` 的 volume 檢查只接受零筆或 0x290D。它會攔下正常掛卡回覆，不能直接用於掛卡。保留 once.lock 和原始證據。
- **現行矩陣。** 2026-12-21 使用者核准移除全部實機 Wi-Fi 測試。Tungsten C 兩格因[硬體限制](#tungsten-c-無線網路硬體限制)排除，不計通過，不再要求 AP 或阻擋 Phase 04。以下舊紀錄的五格、六格及暫停說法已由[三格計畫](../milestone/m7-vfs.md#驗證計畫)取代。

### 接手時先確認

1. 在 `G:\Rust\pilot-link-rs` 重讀全域、專案及適用目錄的 AGENTS.md、[第二批核准計畫](../milestone/m7-vfs.md#核准關卡)、本節和本機 `status.md` 的 Hardware Limitation。執行 `git status -sb`、`git log -3 --oneline`。分支 `codex/m7-vfs`，本次矩陣修訂前 HEAD 為 `45c9db5`，既有四項未追蹤內容如下。本次提交第二批計畫與本檔，本機 `status.md` 同步修訂並維持未追蹤，接手以實際 HEAD 為準。
2. 保留未追蹤的 `.codex-attachments/`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md`，以及已忽略的 `graphify-out/`、`target/`。照片、ROM、快照、私人資料、封包和本機實驗副本不提交。先前 m130 交接時已確認沒有進行中的 Windows 轉送或 WSL pilot-xfer 程序，COM8 已釋放，SD 卡已從 Windows 安全退出。
3. 先複核下方 SJ30 紀錄，不重跑 m130、T615C 或其他機型。大型紀錄與封包用 Context Mode 分析。跨模組分析依 AGENTS.md 使用 Graphify，優先重用本機圖譜，再對照原始碼。每個可驗證增量更新本檔並提交推送。未經核准不改傳輸架構、矩陣或驗收條件。

### Phase 04 剩餘工作執行順序

**2026-12-21 計畫修訂。** 基準 `45c9db5`，沿用接手時兩份文件的三格修訂。[6A 至 9 一次核准提案](../milestone/m7-vfs.md#phase-04-剩餘步驟待一次核准)待使用者確認。兩份 Markdown 的 harness-validator planning（proposed）、三格矩陣與步驟核對、`git diff --check` 均通過。未操作裝置，未開始 6A。

以下編號是 Phase 04 內的工作步驟。若使用者在新對話一次核准整段，前一步通過、證據已記錄且沒有異常即可續行，不必逐步再問授權。實體操作仍須逐次等使用者回覆。中斷後先核對最新紀錄、程序、監聽、鎖、輸出及退出碼，已有啟動跡象就不得重跑該次實測。

**重置前唯讀核對。** 以下六個本機檔案的 SHA-256 均符合下方各節紀錄。路徑相對於 `target/m7-vfs/`，Git 不含這些檔案。重置後先複核，缺件先查同機證據，不能以重跑舊實測取代。

| 用途 | 相對路徑及使用限制 |
|---|---|
| 原版 0.12.5 | `sj30-msys-m0zcics_/pilot-link-0.12.5/src/pilot-xfer.exe`，沿用隔離子程序 PATH |
| 取檔合成參考 | `sj30-2a-kohopwgt/check.py`，舊 M7CARD 與 SHAKE-256 樣本均不同，勿當作本卡來源 |
| 已驗證 PALM 列舉 | `sj30-5a-jrz5k3_p/bridge.py`，僅供列舉及重連，不可直接取檔 |
| 單次保護與實機封包 | `sj30-5b-4r9osyu7/mounted.py`、同目錄 `live.log`，沿用安全檢查，勿在舊目錄執行。核對相依的 net.py、diagnostic.py |
| 來源 | `sj30-ms-gw0youw7/verify.json`，另參照 baseline.json 及 3C；prepare.py 含寫入模式及舊磁碟代號，不直接執行 |

1. **6A 離線取檔。** 先核對原版 CLI、dlp.c、既有 2A 與 5B。新隔離目錄只使用合成端及 `127.0.0.1:14238`，只允許原版子程序監聽。分別實跑 `pilot-xfer.exe -p net:127.0.0.1 -D /SmallCard/PALM -f ZERO.BIN` 和同命令的 `SAMPLE.BIN`。每次全新空白輸出目錄，禁止覆蓋。精確限制當次卡名、動態參照、唯讀模式、單一檔名、控制代碼、長度與順序。保留 0x56 回 d9 的例外。驗證正常、分段合併、錯號、短讀、截斷、逾時、越界與錯檔拒絕，失敗殘檔不可算成功。不要把 5B 的列舉序列直接套用到取檔。
2. **6B 空檔、6C 二進位檔。** 6A 通過後，依序各一次 Windows 方案 C 實測。每次須完成關檔、EndOfSync(0)、原版與外層 exit 0、主機回復、逐框比對，並核對輸出與來源。ZERO.BIN 必須實際建立、0 bytes，核對空檔摘要。SAMPLE.BIN 須 131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`，從資料框獨立重組核對。2A 空檔沒有 0x47，二進位檔在 09、4a、8b 的 c7 後另有同交易 ID 資料框，8d 關檔。實際分段及下一命令 ID 以本次證據為準，勿在掌機刻意製造短讀或斷線。
3. **7 取檔後重連。** 兩檔均通過後，另開一次全新 HotSync，重用 5A 執行 `-D /SmallCard/PALM -l`，限七項唯讀中繼資料。這是新的重連證據。比對 5B 名稱、類型、三檔大小、列舉終點與收尾，區分大小寫及非零填充差異；不採信 0x2A12 的目錄大小。不得列舉 EMPTY、PAGES 或讀既有檔案內容。
4. **8 最終來源複核。** 掌機待機且橘燈熄滅後安全取卡，保持 LOCK。依 3C 重新辨認 Windows 讀卡機、唯讀狀態、磁碟與分割區。先核對目錄、既有項目中繼資料及重新導向，再只讀 1538 個測試檔，逐項比對名稱、長度與摘要，確認 EMPTY 為空、PAGES 連號 1536 筆。既有檔案不讀內容，不進入 Windows 系統目錄。記錄差異，不修復。正常完成後安全退出，確認 No Media 及使用者取卡。
5. **9 彙整與關卡。** 逐格核對 m130 Windows、m130 Linux、SJ30 Windows 的基準與連線證據，整理 Serial／NET 的框界線、短讀、下一筆交易 ID、現有 Rust 工作階段可行性與缺口。分清實機、模擬器及合成證據，依下方門檻判定 Phase 04 是否可結案。不得以合成測試或 harness 結果代替實機驗收。

**每次實機共同限制。** 只有 6B、6C、7 需要各一次 HotSync。確認同一 SmallCard、15.0MB、LOCK、掌機唯讀、USB 與主機就緒；新目錄、獨立排他 once.lock，保留期限、身分、競用、回環 PID 與清理檢查。見到該次 READY 才通知使用者按一次 Local USB HotSync。遇非預期命令、裝置異常、私人資料、來源不符或逾時立即停止，不重試、不代答、不補造收尾；先確認安全回復、保存證據並交接。同步中不拔線、拔卡或斷電。每個增量只提交本檔公開摘要並推送本分支。

**本次交接檢查。** 基準 `3271318`，僅更新本檔。六個本機檔案雜湊與 `git diff --check` PASS。harness-validator retrospective（allow 僅本檔）exit 1，四項 OUTSIDE_APPROVAL 為接手前的未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。未啟動監聽或實測，6A 尚未開始。

### SJ30 下一輪工作與授權界線

#### P04-SJ30-8　最終來源複核（2026-12-22）

- 增量前 `20d328b`。使用者確認保持 LOCK 插入及退出後取卡，無異常。`Get-Disk`、`Get-Partition`、`Get-Volume` PASS。唯一 USB MS/MS-Pro 磁碟 7、唯讀、16220160 bytes，單一 FAT12 分割區 16174592 bytes，GUID 與 3C 相符，L: FAT Healthy，容量 16154624、可用 15794176 bytes。
- Context Mode Python 只載入 `sj30-ms-gw0youw7/prepare.py` 第 1–57 行，`inventory(True)` 對 baseline.json、`verify(palm)` 對 source.json、write.json、verify.json 全部 PASS。1538 檔內容相符，EMPTY 為空、PAGES 1536 個連號空檔，清單 SHA-256 `2ed95ae9f647e06d1ad5dd92cbc5452bb1f006b948ec4d6f12ec745cdf822ac4`。既有項目僅核對中繼資料，未進入系統目錄。再次核對裝置與防寫後 Shell Eject，No Media、0 bytes。

#### P04-SJ30-7　Windows 實測（2026-12-22）

- Verification: `python -B target/m7-vfs/sj30-7-y9293b94/mounted.py once` PASS。單次 Local USB HotSync，原版及外層 exit 0，EndOfSync(0)、WinUSB 釋放、主機回復及監聽清理通過。USB 與轉送雙向逐位元組一致。
- 增量前 `74330ff`。07:51:14 偵測，SmallCard 0009，PID 60456。OUT 41 框 776 bytes，IN 42 框 794 bytes。與 5B 比對，七項名稱、大小寫、類型、三個檔案大小、四個目錄的 2A12 及列舉終點一致。列舉框僅偏移 49、63、99、113 的填充改成零。未讀檔案內容或列子目錄。live.log SHA-256 `1c6902e95010ac8a23c8d8283960852f1cb05066a18b7d054f05bb639fbc04d9`。

#### P04-SJ30-6C　Windows 實測（2026-12-22）

- Verification: `python -B target/m7-vfs/sj30-6c-xuya78zz/mounted.py once` PASS。單次 Local USB HotSync，原版及外層 exit 0，EndOfSync(0)、WinUSB 釋放、主機回復及監聽清理通過。USB 與轉送雙向逐位元組一致。
- 增量前 `c964b7c`。07:49:25 偵測，重新列卡 0009，PID 53860。唯讀 SAMPLE.BIN，09、4a 各 c7 後同 ID 64 × 1024 bytes，8b 同 ID 1 × 1 byte，8d 關檔。由原始 USB IN 獨立拆框重組、輸出檔及來源均為 131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`。OUT 16 框 309 bytes，IN 146 框 132199 bytes。live.log SHA-256 `8bdeed7c9dd91f33ebab9833fbfcce8e4d4e97b5a8ec449d186496215afff116`。

#### P04-SJ30-6B　Windows 實測（2026-12-22）

- Verification: `python -B target/m7-vfs/sj30-6b-jgwatl4v/mounted.py once` PASS。單次 Local USB HotSync，原版及外層 exit 0，EndOfSync(0)、WinUSB 釋放、主機回復及監聽清理通過。USB 與轉送雙向逐位元組一致。
- 增量前 `7220108`。07:48:13 偵測，SmallCard 0009，原版 PID 44712，唯讀 ZERO.BIN，無 47，09 關檔。實際輸出 0 bytes，SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。OUT 13 框 253 bytes，IN 14 框 304 bytes。live.log SHA-256 `61c557ec28f2503311260d291184bd480ae26930a83fd99be19ac6af0cbacb39`。使用者確認正常結束，防寫及 USB 就緒。

#### P04-SJ30-6A　離線取檔（2026-12-22）

- 增量前 `761fb75`。使用者核准 Phase 04 全部剩餘步驟 6A～9，逐步通過才續行，異常即停、不重試。以下先前待核准文字為歷史狀態。僅提交本檔，四項未追蹤內容保留。六個交接檔案及 net.py、diagnostic.py 雜湊均符合。
- Verification: `python -u -B target/m7-vfs/sj30-6a-pusvd8wt/check.py` PASS。原版 pilot-xfer.c 728–799、dlp.c 4154–4206 及合成探測確認取檔兩次 2e，再 55、56（接受 d9）、57、44 唯讀、4c、5c。原版回環 PID 63048、44712 分別取 ZERO.BIN 0 bytes、SAMPLE.BIN 131073 bytes，與 verify.json 一致。空檔直接 09 關檔，合成 1024 bytes 分框時讀取 09、4a、8b，8d 關檔，兩次均正常結束。非實機分段證據。
- 分拆、合併、錯號、截斷、超長、錯檔及模擬逾時符合預期。短讀宣告被拒，原版退出 1，0 bytes 殘檔隔離。未接觸實機，無殘留監聽。目錄內 bridge.py SHA-256 `d199a2b9bbdcacb15e549c4019c080a4b65a3b9d0a35c8aa3e523a2bea7ea3a8`，check.py `7517a0e7e83d93e5e98fd0223b37de6cf38fd7a047a51badd1997c7267755352`，tmpy2v8ycad.log `fc83806579c201ebc8856bfec8dd966e97282df71e9aafff940449da9d6e779e`。

#### P04-SJ30-5B　單次 Windows PALM 單層列舉（2026-12-21）

- 使用者核准一次，限 PALM 七個直屬項目的唯讀開啟與中繼資料查詢。使用者確認 16 MB Memory Stick 保持 LOCK，SJ30 Card Info 顯示 SmallCard、15.0MB、唯讀。僅本機 `target/m7-vfs/sj30-5b-4r9osyu7/` 保留獨立 once.lock、live.log、live.err、result.txt。bridge.py 與 5A 雜湊相同，mounted.py 僅替換預期雜湊，SHA-256 `af0e4f40d2275086c67273a7b82b93c77d5cf9ead924f9870bab092ddead1fee`。
- Verification: `python -B target/m7-vfs/sj30-5b-4r9osyu7/mounted.py once` PASS。UTC+8 22:15:06 READY 後通知使用者按一次 Local USB HotSync，22:15:32 偵測唯一 SJ30。描述元、alt、身分、WinUSB、競用、分享及 Visor 檢查通過。原版 `pilot-xfer.exe -p net:127.0.0.1 -D /SmallCard/PALM -l` PID 66952 僅監聽 127.0.0.1:14238。02 列舉 0007、03 資訊 d9、04 標籤 SmallCard、05 唯讀開 /PALM、06 查屬性。交易 0x07 的 51 使用游標 0、預算 16648，回 ffffffff 及七筆。交易 0x24 使用同一目錄控制代碼、游標 ffffffff、預算 1828，回 ffffffff 及零筆。關閉 PALM，ff EndOfSync(0) 成功。
- 依序為 volInfo.txt（屬性 07，15 bytes）、Launcher、PROGRAMS、EMPTY、PAGES（目錄，屬性 10）、SAMPLE.BIN（131073 bytes）、ZERO.BIN（0 bytes，兩個測試檔屬性 20）。屬性以十六進位記錄，均在低位。名稱忽略 ASCII 大小寫後與 3C 來源一致，各一次，逐項開啟保留實際拼法。四個目錄大小均回 0x2A12，原版印出的 4 不採用。Launcher、PROGRAMS、SAMPLE.BIN、ZERO.BIN 在名稱 NUL 後的對齊位元組依序為 2a、20、66、2a，解析時不能假設填零。
- live.log SHA-256 `592d99fd3dcc27a2bf71884ef1656b3011ad5d168b5930cf8063a3391d0329db`。USB 與轉送逐位元組一致，含 NET 標頭 OUT 41 框 776 bytes、IN 42 框 794 bytes。交易順序、控制代碼、唯讀模式 0002、路徑、寫出長度與原版 exe 雜湊相符。22:15:35 WinUsb_Free、CloseHandle 成功，22:15:36 host restored PASS。原版、子程序及外層均 exit 0，live.err 空，無殘留程序或監聽。使用者確認同步成功並安全取卡，保持 LOCK。未重試，未讀檔案內容、列更深層目錄或寫卡，未修改原版或 Rust。

- `git diff --check` PASS。harness-validator retrospective（base 388beb6，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-5A　PALM 單層列舉離線合成（2026-12-21）

- 使用者核准離線實作、合成回歸與紀錄提交推送。僅本機 `target/m7-vfs/sj30-5a-jrz5k3_p/`，bridge.py SHA-256 `05703f53f15383439d2825c7d30f8b0c2dfeb91b9932466a9334703e60bb7ef2`。核對 4B live.log 雜湊及雙向資料，重播交握至交易 04、沿用結束框，PALM 目錄、控制代碼、日期與大小回覆均為合成。未接觸裝置，未改原版或 Rust。
- 只允許 0002 開啟 /PALM 及其七個直屬項目，依 3C 的 baseline.json 和 verify.json 要求 Launcher、PROGRAMS、EMPTY、PAGES 為目錄，volInfo.txt、zero.bin、sample.bin 分別為 15、0、131073 bytes。ASCII 大小寫不敏感比對名稱，實際開啟須逐位元組沿用列舉拼法。拒絕缺項、重名或額外項目。只有目錄大小可接受 2a12，忽略原版此時印出的無效大小。僅允許對 PALM 目錄控制代碼送兩次 51，首次單頁七筆及 ffffffff，第二次沿用停止游標及 1828 bytes 預算，要求零筆。逐項關閉後關目錄及 EndOfSync。
- Verification: `python -u -B target/m7-vfs/sj30-5a-jrz5k3_p/check.py` PASS，run1.log。原版 `pilot-xfer.exe -p net:127.0.0.1 -D /SmallCard/PALM -l` 僅監聽回環 14238。一般、目錄大小 2a12、倒序大寫加 Sony 高位屬性與 2a12 三例皆列七項，檔案大小正確，exit 0。逐框比對含 NET 標頭 OUT 41 框 776 bytes、IN 42 框分別 818、794、794 bytes，全符。第四例缺隱藏檔 volInfo.txt，清單未交給原版，未逐項開啟，清理 exit 1，符合預期。無殘留程序或監聽，原版 exe 與 4A 程式雜湊不變。
- Verification: `python -u -B target/m7-vfs/sj30-5a-jrz5k3_p/limits.py` PASS，limits1.log。合併、逐 byte 及合成裝置 3-byte 分段雙向一致，47 項負例均在違規框送出前攔截，含路徑穿越、大小寫重名、錯誤類型與大小、內容讀寫、列舉 EMPTY 或 PAGES、控制代碼、游標及收尾。SJ30 實際可見項目（含隱藏檔）、拼法與收尾仍為 `UNVERIFIED`。

- `git diff --check` PASS。harness-validator retrospective（base 3e87762，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-4B　單次 Windows 卡根列舉（2026-12-21）

- 使用者核准一次，允許唯讀開啟已知卡根項目及查詢中繼資料。使用者確認 16 MB Memory Stick 保持 LOCK，Card Info 顯示 SmallCard、15.0MB、唯讀。僅本機 `target/m7-vfs/sj30-4b-s26mjy6e/`，保留獨立 once.lock、live.log、live.err、result.txt。bridge.py 與 4A 雜湊相同，mounted.py 僅替換預期雜湊，SHA-256 `1bf20c7d08e9fa380d6e88b6f827b30a87f188c0cdca8c49f55c37a876347bdf`。
- Verification: `python -B target/m7-vfs/sj30-4b-s26mjy6e/mounted.py once` PASS。UTC+8 22:07:26 READY 後通知使用者按一次 Local USB HotSync，22:07:47 偵測唯一 SJ30。描述元、alt、身分、WinUSB、競用、分享及 Visor 檢查通過。原版 `pilot-xfer.exe -p net:127.0.0.1 -D /SmallCard -l` PID 61428 僅監聽 127.0.0.1:14238。02 列舉 0006、03 資訊 d9、04 標籤 SmallCard、05 唯讀開 /、06 查屬性。交易 07 的 51 使用游標 0、預算 16648，回 ffffffff 及四筆。交易 18（十六進位）同一卡根控制代碼、游標 ffffffff、預算 1048，回 ffffffff 及零筆。關閉卡根，ff EndOfSync(0) 成功。
- 名稱及類型符合 3C 來源，各一次。依序為 MEMSTICK.IND（檔案，屬性 0x03，0 bytes）、PALM、Mp3（目錄，均 0x10）、System Volume Information（目錄，0x16）。屬性在低位。各項依序唯讀開啟、查大小、查修改日期、關閉。三個目錄查大小均回 0x2A12，符合 4A 已驗證例外，原版印出的 4 不採用。僅卡根收到兩次 51，無子目錄列舉、檔案內容讀取或寫卡命令。
- live.log SHA-256 `fe5325ebf305ffa55901f91be436b5a7fbef451a1de4055dba02fdac03ee757e`。USB 與轉送資料逐位元組一致，含 NET 標頭 OUT 29 框 546 bytes、IN 30 框 598 bytes。命令順序、交易 ID、唯讀模式 0002、路徑、寫出長度及原版 exe 雜湊核對通過。22:07:50 WinUsb_Free、CloseHandle 成功，22:07:51 host restored PASS。原版、子程序、外層均 exit 0，live.err 空，無殘留程序或監聽。使用者確認同步成功並安全取卡，維持 LOCK。未重試，未修改原版或 Rust。

- `git diff --check` PASS。harness-validator retrospective（base 0240116，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-4A　卡根列舉離線合成（2026-12-21）

- 使用者核准離線實作與合成驗證。僅本機 `target/m7-vfs/sj30-4a-431bsmso/`，bridge.py SHA-256 `9c43e4499b3cdcff973c3ea04689d02787969c356e0245fe1e8848ace673e4c4`。核對 3D 成功 live.log 雜湊，合成端重播交握至交易 03 的 d9，取實機標籤回覆改用列目錄所需交易 04，目錄資料全為合成，結束沿用成功回覆。轉送本身不改寫。未接觸裝置，原版 exe、3D 修正版雜湊不變，未改 Rust。
- Verification: `python -u -B target/m7-vfs/sj30-4a-431bsmso/check.py` PASS，final.log。原版 `pilot-xfer.exe -p net:127.0.0.1 -D /SmallCard -l` 僅回環 14238，02 列卡、03 資訊、04 標籤、05 唯讀開 /、06 查目錄屬性、07 首次 51（游標 0，預算 16648）。只允許單頁 ffffffff、含 PALM 的已知名稱子集，逐項 44 唯讀開啟、5c 大小、4e 修改日期、45 關閉，再以停止游標和前次筆數查零筆、關根目錄、ff EndOfSync。列舉可見項目仍須對照來源，不能僅看 exit 0。
- 一般案例列 MEMSTICK.IND、Mp3、PALM、System Volume Information，OUT/IN 含標頭 29/30 框、546/616 bytes。Sony 高位屬性搭配目錄大小錯誤 2a12 為 546/598 bytes，原版仍印 4，不能用作大小。另加 SmallCard 磁碟區標籤及合成開啟錯誤 0005，原版印 No such file or directory 後正常收尾，30/31 框、571/640 bytes。三例逐框一致、原版 exit 0。第四例未知名稱在交給原版前攔截，未逐項開啟，清理 exit 1。均無殘留程序或監聽。
- Verification: `python -u -B target/m7-vfs/sj30-4a-431bsmso/limits.py` PASS，limits1.log。合併、逐 byte 及合成裝置每段 3 bytes 均雙向一致，33 項負例在違規框送出前攔截，含未知與穿越路徑、讀寫內容、子目錄列舉、錯誤控制代碼、游標、錯號及收尾。實際 SJ30 可見名稱、屬性排列、錯誤碼與迭代終點仍為 `UNVERIFIED`，合成案例不代表實機行為。

- `git diff --check` PASS。harness-validator retrospective（base 1189141，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-3D　修正後單次 Windows 掛卡列卡（2026-12-21）

- 使用者另行核准一次，確認 PEG-SJ30 的 Card Info 顯示 SmallCard、15.0MB、唯讀，16 MB Memory Stick 保持 LOCK。僅本機 `target/m7-vfs/sj30-3d-once-1u_7qtx8/`，保留獨立 once.lock、live.log、live.err、result.txt。bridge.py 與下方離線修正版逐位元組相同，mounted.py 僅更新預期雜湊，SHA-256 `ff84f686370bcc32e32c53da41f7f190e04b3b8596a1f6731e8c01c85d6fc2ce`。
- Verification: `python -B target/m7-vfs/sj30-3d-once-1u_7qtx8/mounted.py once` PASS。UTC+8 21:45:01 READY 後通知使用者按一次 Local USB HotSync，21:45:22 偵測唯一 SJ30，描述元、alt、WinUSB 身分、競用、分享及 Visor 檢查通過。原版 `pilot-xfer.exe -p net:127.0.0.1 -C` PID 68212 僅監聽 127.0.0.1:14238。交握、00 ReadSysInfo、01 OpenConduit 成功。02 列舉唯一參照 0005，03–05 均沿用該參照。03 VolumeInfo 收 d9 及 28 bytes（vfat、插槽 1、mstk），04 VolumeSize 收 d9 及 8 bytes，05 GetLabel 收 SmallCard，原版輸出 VFAT on MS、1、/SmallCard。依 DLP 判讀總量 16154624、已用 360448、可用 15794176 bytes，符合 Step 3。原版 Size、Used 欄仍對調。
- ff EndOfSync(0) 收成功回覆，21:45:24 WinUsb_Free、CloseHandle 成功，21:45:26 host restored PASS。原版、子程序與外層均 exit 0，live.err 空，未殘留 pilot-xfer 或監聽。使用者確認掌機顯示同步成功、卡已安全取出並保持 LOCK。未重試、未送寫卡或目錄命令，未修改原版或 Rust。
- live.log SHA-256 `ea429b394f3d6b04d0fb433a2698495a39fca83c675f8487d0d8a6ab66b823f5`。離線逐框比對 USB 讀寫與轉送紀錄，含 NET 標頭 OUT 9 框 186 bytes、IN 10 框 256 bytes 均完全一致，寫入長度與交易順序相符。核對原版 exe 雜湊不變。此結果僅建立 Windows 列卡基準，未複核本次同步後的卡上內容。

- `git diff --check` PASS。harness-validator retrospective（base 39a983c，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-3D　VolumeInfo 允許條件離線修正（2026-12-21）

- 使用者核准離線修正、合成回歸及紀錄提交推送。僅本機 `target/m7-vfs/sj30-3d-fix-om_qhfyz/`，bridge.py SHA-256 `7d42651c099c5a6942d5998923428868abcbecb20eecf1c47336d9ecf4a34d73`。交易 03 的 56 查詢接受 d6 或 d9，仍要求單一成功參數 20、28 bytes 及 mstk。交易 04 的 59 仍只接受 d9 與 8-byte 容量，不改寫回覆。未接觸 USB、卡片或掌機，未改原版、Rust、先前紀錄或單次鎖。
- Verification: `python -u -B target/m7-vfs/sj30-3d-fix-om_qhfyz/replay.py`，先核對下方 3D live.log 雜湊，逐段重播至交易 03，後續才合成容量、標籤及結束回覆。修正前 before.log exit 1，原版 -C 送出查詢後精確重現 ValueError: DLP header，OUT 150、IN 164 bytes。相同測例修正後 after.log PASS，exit 0。逐框核對 OUT 9 框 186 bytes、IN 10 框 256 bytes 完全一致，含未改寫的 40-byte 實機 d9 框。原版繼續查同一參照 0004 的容量及標籤，印出 VFAT on MS、插槽 1、/SmallCard，ff EndOfSync(0) 正常。容量及卡名為合成值，實機後半段仍為 `UNVERIFIED`。
- Verification: `python -u -B target/m7-vfs/sj30-3d-fix-om_qhfyz/check.py` PASS（original.log），原 d6 有標籤、空標籤均 exit 0，零筆拒絕並回收。`python -u -B target/m7-vfs/sj30-3d-fix-om_qhfyz/limits.py` PASS（limits.log），合併、分段雙向一致，41 項拒絕均未送出違規框，含錯交易、錯長、狀態、媒體及兩種 d9 互換。所有原版程序只監聽 127.0.0.1:14238，完成後無殘留程序或監聽，exe 雜湊不變。

- `git diff --check` PASS。harness-validator retrospective（base 9a8a3fc，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-3D　Step 4 單次 Windows 掛卡列卡（2026-12-21）

- 使用者核准一次。專用卡 LOCK，使用者確認 SJ30 顯示 SmallCard、15.0MB、唯讀。新隔離目錄 `target/m7-vfs/sj30-3d-qytedbpl/` 保留 once.lock、live.log、live.err、result.txt。mounted.py SHA-256 `311d9c7d6488911d956fb5d5675d757299ffa3b7600fd5db54f37e90f58ff3e3`，bridge.py 與 3A 雜湊相同，沿用已核對的原版 exe 及 WinUSB 診斷與清理。
- Verification: `python -B target/m7-vfs/sj30-3d-qytedbpl/mounted.py once` FAILED，exit 1。UTC+8 21:37:48 READY，使用者按一次，21:38:17 偵測。描述元、alt、身分、WinUSB、競用、分享與 Visor 檢查通過。原版 `pilot-xfer.exe -p net:127.0.0.1 -C` PID 10244 只監聽回環。交握、系統資訊及 OpenConduit 通過。02 列舉唯一參照 0004，03 送 56 查該參照，裝置回 d9、成功、參數 20 長 28、vfat、插槽 1、mstk。bridge.volume 拒絕 DLP header，未轉送此框，未查容量、標籤或送 EndOfSync。原版無輸出，清理 exit 1。不重試。
- live.log SHA-256 `18261495a62d0258897aa03a6ba6fb69980f5c1b8c854dfbd0beb50b4e627082`。已轉送的 OUT 六框 150 bytes、IN 六框 164 bytes 均與 USB 紀錄相同。末框另 40 bytes。離線只呼叫原 volume(0x56, body)，實際 d9 重現 ValueError，僅將記憶體對照樣本首位元組改 d6 即通過。原版 libpisock/dlp.c:732 已允許 VolumeInfo 回 VolumeSize 命令碼。3A 只測 d6，轉送條件漏掉此例外。未改原始封包、原版、Rust 或放行條件。
- 21:38:20 WinUsb_Free、CloseHandle 成功。21:38:35 首次回復檢查逾時 still present/shared，不能據此認定分享。使用者更正當時未結束，其後回報錯誤提示並結束。21:39:48 僅重查 d.recover()、listeners() PASS，無殘留程序、裝置或監聽。使用者確認安全取卡。此回復不抵正常收尾，掛卡列卡仍未通過。

- `git diff --check` PASS。harness-validator retrospective（base ba783fd，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為接手前的未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-3C　Step 3 初次掛卡後來源複核（2026-12-21）

- 使用者核准 Windows 唯讀複核、安全退出及紀錄提交推送。插卡前唯一 USB MS/MS-Pro 為 No Media，使用者確認專用卡 LOCK 後插入，無異常。Verification: `Get-Disk`、`Get-Partition`、`Get-Volume` PASS。本次重新辨認為磁碟 7、L:，IsReadOnly=True，實體 16220160 bytes、單一 MBR FAT12 分割區 16174592 bytes、磁碟區 GUID 符合原紀錄，FAT Healthy，容量 16154624、可用 15794176 bytes。
- Verification: Context Mode Python 唯讀執行 `target/m7-vfs/sj30-ms-gw0youw7/prepare.py` 第 1–57 行的宣告及函式，未執行 copy 或模式分派。`inventory(True)` 對 baseline.json PASS，含根目錄共六個目錄的清單與屬性相符，MEMSTICK.IND、PALM/volInfo.txt 的大小、修改時間與屬性相同。未讀既有檔案內容，未進入 System Volume Information。檢查範圍內無掌機新增項目。
- `verify(palm)` PASS。EMPTY 為空，PAGES 恰有 F0000.TXT 至 F1535.TXT 共 1536 個空檔，zero.bin 為空，sample.bin 131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`。1538 筆逐檔內容、長度與 SHA-256 全符，重建清單與 source.json、write.json、verify.json 逐位元組相同，SHA-256 `2ed95ae9f647e06d1ad5dd92cbc5452bb1f006b948ec4d6f12ec745cdf822ac4`。
- 退出前再次確認同卡、防寫與剩餘空間。Windows Shell `InvokeVerb('Eject')` 後 `Get-Disk` 顯示 MS/MS-Pro No Media、0 bytes。使用者確認已取出並保持 LOCK，無異常。未寫卡、啟動監聽或 HotSync。Step 4 未核准。

- `git diff --check` PASS。harness-validator retrospective（base 4cbdd10，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為接手前的未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-3B　Step 2 首次掌機防寫掛卡（2026-12-21）

- 使用者僅核准首次掌機掛卡及紀錄提交推送。Verification: 使用者現場操作並逐步回報 PASS。確認為上次驗證的專用卡，已離開讀卡機且開關在 LOCK。PEG-SJ30 卡槽空、掌機正常、未同步。插入一次後出現卡片或卡片分類，橘色存取燈熄滅，無異常提示。
- 內建 Card Info 顯示卡名 `SmallCard`、容量 `15.0MB`，使用者再次確認唯讀。未回報可用空間。使用者確認待橘燈熄滅後安全取出並保持 LOCK。未啟動監聽、HotSync 或執行寫卡操作，未以讀卡機複核。此結果限掌機辨認與安全取出，卡片內容是否不變、DLP 回報及原版掛卡列卡仍為 `UNVERIFIED`。

- `git diff --check` PASS。harness-validator retrospective（base f47bebc，allow 僅本檔）exit 1，四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 仍為 `UNVERIFIED`。

#### P04-SJ30-3A　Step 1 離線掛卡列卡（2026-12-21）

- 使用者核准隔離實作、合成驗證及紀錄提交推送。僅本機 `target/m7-vfs/sj30-3a-0zolq9gv/`，bridge.py SHA-256 `cb36c118297fba6f4adea927e9649db4ca59ca2c63590bb5bd42b85249a88e2e`。重用 2B 修正版 net.py、已存的交握與系統資訊、原版 exe（前後雜湊與下方相符）。沒有實機入口，未接觸 USB、卡片或掌機，未改原版、Rust 或舊鎖。單卡時 `-D / -l` 會繼續列卡根，首次列卡限 `-C`。
- Verification: `python -u -B target/m7-vfs/sj30-3a-0zolq9gv/check.py` PASS，exit 0，run1.log。各次獨立空目錄，僅原版 `pilot-xfer.exe -p net:127.0.0.1 -C` 子程序監聽 127.0.0.1:14238。PID 68540、49684 分別用合成 volRefNum 0003、1234，輸出 FAT on MS 插槽 1、/M7CARD 與 /（空標籤），均正常 EndOfSync(0)、exit 0。PID 6224 合成零筆於轉送前攔截，子程序清理 exit 1。各次回收，末次無殘留程序或監聽。
- 交握 ff，ReadSysInfo 00、OpenConduit 01，交易 02–05 依序 55 列舉唯一非零參照、56 資訊（28 bytes、mstk）、59 容量（8 bytes）、57 標籤（ASCII 加 NUL），三次查詢均沿用該參照，ff 結束。逐框比對含 NET 標頭 OUT 9 框 186 bytes、IN 10 框 253／247 bytes 均相同。原版 Size 印出已用 360448、Used 印出總量 16154624，Free 15794176，依 DLP 原始值判讀。原版卡名配置少一位元組的風險仍在，兩例未見異常退出。合成數值不代表掌機回報。
- Verification: `python -u -B target/m7-vfs/sj30-3a-0zolq9gv/limits.py` PASS，exit 0，limits2.log。socketpair 合併送出、逐 byte 接收與合成裝置每段 3 bytes 均雙向一致。29 項拒絕案例均未轉送違規框，含零筆、290D、多筆、錯參照、錯號、截斷、過長、TCP 逾時、模擬裝置逾時、開檔、列目錄、讀取及改標籤。初版 limits1.log 目錄測例誤用 52，依 pi-dlp.h 改 51 並補模擬逾時後重跑。實機分包、實際卡名與容量、同步狀態及回復仍為 `UNVERIFIED`。

- `git diff --check` PASS。harness-validator retrospective（base a239c6f，allow 僅本檔）exit 1，四項 OUTSIDE_APPROVAL 均為接手前已存在的未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。Harness 仍為 `UNVERIFIED`。

#### 既有授權與實測紀錄（以下為首次掛卡前的歷史狀態）

**P04-SJ30-2B 修正後無卡實測 PASS。兩次單次授權均已用完，不得重試。** 讀卡機已唯讀確認容量，PALM 樹內僅見一個符合 Palm OS 磁碟區資訊用途的既有檔案，須保留。本次指定資料已新增及驗證，保留既有項目，勿重跑寫入。掌機掛卡與追加實測未核准。

1. **方案 C 離線驗證範圍（已完成）。** 在新的 `target/m7-vfs/` 子目錄，以合成 USB 端及既有唯讀證據測試透明轉送，重用下方原版執行檔。限本機回環 `-p net:127.0.0.1`（預設 TCP 14238），先確認監聽位址及程序隔離。依 NET 長度拆合 TCP 串流，雙向逐位元組比對，不能改寫、補造或代答。驗證分段、合併、短讀、截斷、逾時、錯號與停止清理。保留命令、退出碼、框長、交易 ID 及輸出摘要。
2. **授權界線。** 上輪僅核准新增下列測試資料及讀回驗證，不讀既有檔案內容、不覆寫、不刪除、不格式化。其他卡片操作及實測須另行核准，m130 例外不延伸。未核准不實作轉送、不啟動監聽、不接觸 USB、HotSync 或卡片、不要求操作掌機、不改原版、Rust、驅動、系統或 Scoop 配置，不引入 libusb 相容層。停止 SJ30 Linux、WSL2、usbipd 及 USB/IP 排查。保留五格，停在 Phase 04。

PEG-SJ30 仍為第三台候選。2026-12-21 使用者最初核准透過 Windows 讀卡機唯讀辨認專用 **16 MB Memory Stick**，其後另行核准的寫入已完成。掌機掛載仍待驗證。

- 19:54–19:55（UTC+8）以 `Get-Disk`、`Get-Partition`、`Get-Volume` 核對。唯一 USB MS/MS-Pro 插槽從 No Media 變為 Online，IsReadOnly=True。實體容量 16,220,160 bytes，符合標稱 16 MB。MBR 單一 FAT12 分割區 16,174,592 bytes，FAT 磁碟區 Healthy，容量 16,154,624 bytes，可用 16,056,320 bytes。後續須重新辨認，勿沿用磁碟編號或代號。
- `Get-ChildItem -Force` 與 Python `os.scandir` 僅查目錄項目。根目錄有零位元組隱藏唯讀 MEMSTICK.IND 及兩個目錄。Mp3 為空，PALM 樹內遇非目錄項目或重新導向即停（保護性退出 1）。卡片非全空，既有項目用途與是否含私人資料均未確認。未開啟檔案內容、寫卡、格式化、修復或掛上掌機。保留現況，先由使用者確認資料處理方式或提供另一張空白卡。
- `git diff --check` PASS。harness-validator retrospective（base f008d56，allow 僅本檔）exit 1，四項 OUTSIDE_APPROVAL 為原有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。

- 20:02（UTC+8）使用者另核准唯讀列出 PALM 檔名及大小。重新核對讀卡機、容量、分割區、防寫及可用空間與上次相符。原生 PowerShell `EnumerateFileSystemInfos()` 逐層列舉，exit 0。含 PALM 共四個目錄，僅一檔 `PALM/volInfo.txt`（15 bytes）。`Launcher` 與 `PROGRAMS/MSAUDIO` 為空，`PROGRAMS` 僅含 MSAUDIO。依 [Palm OS 4.1 修正紀錄](https://www.palminfocenter.com/news/2457/palm-os-41-bug-fixes-list/)，此路徑符合長磁碟區名稱資訊檔。未開啟檔案內容，無法確認內容或建立者。未寫卡。保留既有項目。
- `git diff --check` PASS。harness-validator retrospective（base 6768c56，allow 僅本檔）exit 1，四項 OUTSIDE_APPROVAL 均為原有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。

### SJ30 專用卡測試資料準備

- 2026-12-21 使用者核准在非空白專用卡新增下列測試資料及驗證。重新插入後，Windows 顯示防寫解除。容量、分割區與 PALM 清單相符。寫入前根目錄另見 System Volume Information，保留且不進入，可用 16,023,552 bytes。
- Verification: `python -u -B target/m7-vfs/sj30-ms-gw0youw7/prepare.py dry` PASS，exit 0。沿用 m515-sd-bm78d71y 本機 Phase 04 來源，1538 個檔案及來源清單摘要吻合。拋棄式目錄正常複製與四個同名衝突測試通過。卡片核對通過，baseline.json 只記原有項目中繼資料。寫入前重查磁碟、磁碟區、路徑與清單。使用排他新建、逐檔讀回。若遇異常，立即停止，保留現況，不刪除或自動重試。

- 增量前 HEAD `66947ad`。Verification: `python -u -B target/m7-vfs/sj30-ms-gw0youw7/prepare.py write` PASS，exit 0。核對同一 USB MS/MS-Pro、FAT12、分割區、磁碟區 GUID、可用空間及既有目錄。排他新建兩個目錄與 1538 個檔案，逐檔讀回。保留 started.lock，不重跑。未覆寫、刪除、格式化或測試掌機。
- Verification: `python -u -B target/m7-vfs/sj30-ms-gw0youw7/prepare.py verify` PASS，exit 0。獨立程序複核目錄、全部新增檔案內容及 SHA-256。來源與 write.json、verify.json 摘要均為 `2ed95ae9f647e06d1ad5dd92cbc5452bb1f006b948ec4d6f12ec745cdf822ac4`。原有目錄與檔案清單、已記錄屬性及原檔大小和修改時間一致，未讀原檔內容、未進入 System Volume Information。
- 20:10 UTC+8 PowerShell `Get-ChildItem`、`Get-FileHash` 獨立複核 PASS。EMPTY 無項目，PAGES 恰有連號 1536 個 0-byte 檔案，zero.bin 空檔與 sample.bin（131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`）符合 Phase 04。Healthy，剩餘 15,794,176 bytes。驗證於同一次 Windows 掛載完成，未退出或重新插卡。
- `git diff --check` PASS。harness-validator retrospective（base b571657，allow 僅本檔）exit 1，四個 OUTSIDE_APPROVAL 為既有未追蹤項目，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 仍為 `UNVERIFIED`。

**本次新增範圍與後續另行授權的掌機測試。** 遇私人資料、初始化或格式化要求即停。已逐檔建立 `PALM/EMPTY`、`PALM/PAGES/F0000.TXT` 至 `F1535.TXT`、`PALM/zero.bin` 及 `PALM/sample.bin`（131073 bytes）。首次掛卡記錄系統新增目錄與來源摘要。原版基準需涵蓋列卡、卡根、PALM、兩種取檔、重連及來源複核。另查 VFSFileRead 回覆後的 NET 資料框、短讀及下一命令交易 ID。沿用已核准列舉例外，不在收藏機重現已知崩潰。

### SJ30 方案 C 修正後無卡實測（P04-SJ30-2B）

- 2026-12-21 使用者另行核准一次無卡實測。Verification: `python -B target/m7-vfs/sj30-2b-fix-l6t0lbti/bridge.py once` PASS，exit 0。僅執行一次原版 `pilot-xfer.exe -p net:127.0.0.1 -D / -l`，未重試。使用下方已驗證的新版與獨立 once.lock，保留前次失敗證據。
- UTC+8 08:44:18 READY，通知後 08:44:52 偵測唯一 SJ30。WinUSB 身分、描述元、alt、競用、分享與 Visor 均通過。原版 PID 5236 僅監聽 127.0.0.1:14238。原版 Hello、Confirm 成功，ReadSysInfo 00 回 ROM 04103000、DLP 1.2。OpenConduit 01 成功，VFSVolumeEnumerate 02 回 `01 02 00 00 00 04 d5 00 29 0d`，空列舉原樣轉送。原版顯示 Not ready reading drive C，隨後送出 ff EndOfSync(0)，實機回 `01 ff 00 00 00 04 af 00 00 00`，原版 exit 0。
- 08:44:54 WinUsb_Free、CloseHandle 成功，08:44:56 主機回復 PASS。父子程序 exit 0，無殘留 pilot-xfer 或監聽。live.err 空，live.log SHA-256 `3042dc0d2d3cfa97dc0a5218c8f9abe44b1e4a114b748d6763c965ea55cff560`。同目錄 compare.log 複核 USB 讀寫與轉送紀錄及 after.log 首例，全部逐位元組相同。含 NET 標頭 OUT 六框 56/52/14/8/8/12 共 150 bytes，IN 七框 28/56/14/40/10/10/10 共 168 bytes。未驗證掌機同步狀態變化，未操作卡片或改動原版與 Rust。
- `git diff --check` PASS。harness-validator retrospective（base 73a073b，allow 僅本檔）exit 1，四項 OUTSIDE_APPROVAL 均為上述既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 仍為 `UNVERIFIED`。

### SJ30 空列舉允許條件修正（離線）

- 2026-12-21 使用者核准修正轉送程式。保留上次實測目錄、原始紀錄及 once.lock。新版只存本機 `target/m7-vfs/sj30-2b-fix-l6t0lbti/bridge.py`（SHA-256 `4ee3e334f914f3deebfb0f822a1f50d06fa38819b2020cb3dadae03d07857243`）。僅在 VFSVolumeEnumerate 回覆新增精確本體 `d5 00 29 0d`，仍要求 NET 類型 01、交易 02、宣告與實收長度相符。沿用原版執行檔、舊版 net.py 及單次保護。未啟動 once 或接觸裝置。
- Verification: `python -u -B target/m7-vfs/sj30-2b-fix-l6t0lbti/bridge.py offline` PASS。核對前次 live.log 雜湊後擷取末框，經正常轉送入口重播。before.log 修正前 exit 1，精確重現 not a successful zero-volume response。after.log 修正後 exit 0，`01 02 00 00 00 04 d5 00 29 0d` 及原成功零筆回覆均原樣送達，原版分別顯示 Not ready reading drive C 與 No such directory，均送出 ff EndOfSync(0)，合成端確認後原版 exit 0。八項不符本體及交易 03 均拒絕。錯號案例原版清理 exit 1，未殘留程序或監聽。實機收尾仍為 `UNVERIFIED`。
- `git diff --check` PASS。harness-validator retrospective（base ace8716，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 尚未結案。

### SJ30 方案 C 單次無卡實測（P04-SJ30-2B）

- 2026-12-21 使用者分別核准方案 C 替代基準及單次無卡實測。計畫與授權紀錄已更新，harness-validator planning（兩份 Markdown 提案）及 `git diff --check` PASS。增量前 HEAD 00e4110。
- Verification: `python -u -B target/m7-vfs/sj30-2b-hgfgw209/bridge.py offline` PASS，exit 0，見同目錄 offline.log。只重用舊診斷的裝置開關、身分及競用檢查、期限與回復函式，未重跑獨立交握。沿用 2A 的 exe 雜湊及回環 PID 核對，僅容許離線核對過的六個主機框。合成零磁碟區回覆 d5 01 00 00 20 02 00 00，原版 `-p net:127.0.0.1 -D / -l` 顯示 No such directory 並退出 0。非零磁碟區、錯誤與空回覆均拒絕。準備以同目錄 bridge.py once 等待 180 秒，偵測後限 30 秒，保留 once.lock，不重試。

#### 2026-12-21 單次實測結果（增量前 4bf505b）

- `python -B target/m7-vfs/sj30-2b-hgfgw209/bridge.py once` exit 1，未重試。當地 UTC+8 08:37:09 READY，08:37:30 偵測唯一 SJ30，描述元、alt、WinUSB、分享與競用檢查、Visor 通過。原版 PID 33136 僅監聽 127.0.0.1:14238。交握成功，保留原版 Hello 位址。ReadSysInfo 00 回 ROM 04103000、DLP 1.2，OpenConduit 01 成功。08:37:36 VFSVolumeEnumerate 02 收到 `01 02 00 00 00 04 d5 00 29 0d`。
- **實機未完整通過。** 我將成功且零磁碟區的合成回覆設為唯一允許值，未涵蓋 [Palm OS 4 SDK 的 expErrorClass 0x2900](https://github.com/jichu4n/palm-os-sdk/blob/master/sdk-4/include/Core/System/ErrorBase.h#L160) 加 [expErrEnumerationEmpty 13](https://github.com/jichu4n/palm-os-sdk/blob/master/sdk-4/include/Extensions/ExpansionMgr/ExpansionMgr.h#L156)。此值表示列舉已空。轉送端攔下該框，原版未收到，未送實機 EndOfSync。清理時原版輸出 Not ready reading drive C，退出碼 1，不能據此判定原版拒絕 0x290D。未測卡片，未確認掌機同步狀態。
- 08:37:36 WinUsb_Free、CloseHandle 成功，無殘留監聽。15 秒內介面未消失，首次回復檢查與 recheck.log 均失敗。08:38:49 唯讀複核介面、分享及監聽均空，08:38:57 restored.log 競用及主機回復 PASS。保留 once.lock、live.err、result.txt、live.log（SHA-256 `26eb5f0072a49602332bcb86b0b93524d0af0697ead8c14a2af381a286707667`）。
- Verification: 同目錄 `python -B replay.py` PASS，五筆 OUT 共 138 bytes、已轉送五筆 IN 共 148 bytes 逐位元組相符，重現實收狀態被拒。另以 `python -B status_replay.py` PASS，僅離線允許上述回覆，原樣交給原版後顯示 Not ready reading drive C，送出 ff EndOfSync(0)，合成端回覆成功，原版 exit 0。status_replay.log 的 zero volumes PASS 沿用測試標籤，實際為 0x290D。離線收尾不計實機通過。
- `git diff --check` PASS。harness-validator retrospective（base e47b89e，兩份 Markdown）exit 1，四項 OUTSIDE_APPROVAL 均為既有未追蹤內容，NO_RECOGNIZED_COMPLETION 對應 Phase 04 未結案。Harness 與五格整體仍為 `UNVERIFIED`。

### SJ30 方案 C 離線透明轉送（P04-SJ30-2A）

- Verification: `python -u -B target/m7-vfs/sj30-2a-kohopwgt/check.py short zero sample` PASS，exit 0。該目錄的 check.py（SHA-256 `b35ad9836ddd694f539096b42d0b5b0aa59fdb228ab0fb013e6bb8f3cb454782`）、final.log、各次獨立輸出及探索紀錄只留本機。核對下方 exe SHA-256，僅子程序 PATH 前置隔離的 root/usr/bin。每次新空目錄執行 `pilot-xfer.exe -p net:127.0.0.1 -D /M7CARD/PALM -f <檔名>`。netstat -ano 確認埠先空閒、唯一監聽為 127.0.0.1:14238 且 PID 等於子程序才連線。依序 PID 56864、49376、5020，逐次回收並確認監聽消失，末次複核無殘留程序。
- 合成端從 sj30-net-yb1jfcap/live.log 取 NET 喚醒、交握及系統資訊回覆，另產生合成 VFS 回覆及結束框。轉送函式只依 6-byte 標頭、類型 01、預期 ID 及長度 1–66559 收滿後原樣送出，兩方向逐框逐位元組比對。含標頭喚醒 28、Hello 56、回覆 56、Confirm 52、回覆 14，均 ff。原版 Hello 本體偏移 30–33 保留 c0 a8 a5 1f。ReadSysInfo 00 為 14/40，兩次 OpenConduit 01、02。合成串流一次送兩框、每次限讀 1 byte 仍完整分框。標頭及本體截斷、停送逾時、錯號、零長、過長均攔下，目的端收到 0 bytes。
- sample.bin 來源為 SHAKE-256(`SJ30-2A`) 前 131073 bytes，與取回檔逐位元組相同，SHA-256 `7f3d2d4ee831817020cecc5888a30cf80a78a90934086659d37f52472fd17247`。0x47 請求 18、0xc7 回覆 16，09、4a 各另接 64 × 1030，8b 接 1 × 7，資料沿用該次 ID。8d 關檔、ff 結束，合成端往原版 132196 bytes，反向 309。zero.bin 取回 0 bytes，無 0x47，09 關檔、ff 結束。兩次原版 exit 0。
- **短讀負例。** short.bin 宣告檔長 131073，首次請求 65536，回報並送出 65535。3 秒內未收到下一命令，測試端依期限斷線，原版輸出 65535 bytes、exit 3328，留下與來源前綴相同的部分檔。這是測試端期限，未量到原版自身逾時。後續取檔須隔離輸出，檢查完整長度、SHA-256 與正常收尾。初試 run1.log 為 socketpair 測試程式錯誤，修正後 run2.log 通過。verify.log 原假設中止會留空檔，實際強制停止亦留下 65535 bytes，final.log 改為先觀察斷線後自然退出。
- 未接 USB、HotSync 或實體卡，未動原版與 Rust，未執行跨平台建置或模擬器回歸。合成端不驗證實機對原版 Hello 的接受度、USB 分包或真實卡片行為。
- `git diff --check` PASS。harness-validator retrospective（base 093dab4，allow 僅本檔）exit 1，OUTSIDE_APPROVAL 為上述四項既有未追蹤內容，未提交。NO_RECOGNIZED_COMPLETION 對應尚未結案的 Phase 04。Harness 仍為 `UNVERIFIED`。

### SJ30 原版 Windows NET 建置與離線評估（已完成）

- **P04-SJ30-1。** `target/m7-vfs/sj30-net-build-x18ryih6/` 的 MinGW 建置在 pilot-xfer.c:35 缺 netinet/in.h、inet.c:35 缺 sys/socket.h。原版直接 USB 需要舊式 usb_open 等 API，現有 QEMU libusb-1.0.dll 不匯出這組符號。原版 054c:0066 預設 04 失敗會關閉後繼續搜尋，不自動改用 03。原版直接 USB 及只改初始化的隔離方案仍為 `UNVERIFIED`，不能把先前 WinError 31 當成原版實測。Rust 尚未匹配 0066。
- **P04-SJ30-1B 離線 PASS。** 本機 `target/m7-vfs/sj30-msys-m0zcics_/`，31 個官方套件 SHA-256 及簽章通過，534 個原版檔案複核一致。隔離 MSYS2 GCC 16.2.0，config.guess 無法辨認 MSYS，指定 GCC 回報的 x86_64-pc-cygwin 後成功。原始碼未改，內附 popt，停用直接 USB。編譯有 49 筆警告。詳見 verification.log、packages.json、source-sha256.json、logs/commands.log、logs/pe.log、logs/symbols.log、logs/version.log、logs/help.log。
- **重用產物。** 上述目錄內 `pilot-link-0.12.5/src/pilot-xfer.exe`，SHA-256 `6e181154f24ec0a638dc894761650a054f5c7dc35c14fd371ede518af19185f3`。僅在子程序 PATH 優先放同目錄樹的 `root/usr/bin`（msys-2.0.dll），勿改全域設定。已核對 PE x64、NET/VFS 符號、--version 0.12.5 與 --help 均 exit 0。未監聽、未連線，原版交握及讀卡仍未驗證。
- **轉送核對重點。** 原版 Hello 本體偏移 30–33 為 c0 a8 a5 1f，獨立診斷為全零，Confirm 相同。保留原版值。plu_connect 會 ReadSysInfo、OpenConduit，取檔再開 conduit，pi_close 在仍連線時送 EndOfSync(0)。限定 -C、-D 配 -l 或 -f，未見直接讀私人資料庫或寫同步日誌，掌機自身狀態變更未知。取檔會截斷同名本機檔，使用新空目錄。0x47 的 DLP 回覆後另有資料框，對照本檔 T615C 的 09 → 4a → 8b → 8d、收尾 ff 和短讀逾時紀錄，不能只看 exit 0。

### SJ30 方案 A 單次實測結果

**2026-12-20　Windows 診斷 PASS。單次核准已使用，未重試。** 增量前 HEAD 與 origin 為 `780bac5`，四項未追蹤內容維持原狀。僅更新本檔。未啟動其他機型、VFS 或後續階段。再次實測須另獲核准。

- Verification: `python -B target/m7-vfs/sj30-net-yb1jfcap/diagnostic.py once` PASS。Windows 原生 WinUSB，Sony CLIÉ PEG-SJ30／Palm OS 4.1。主機時間 UTC+8，23:03:16 READY，通知使用者後 23:03:45 偵測到裝置。競用與分享檢查、唯一 054c:0066、WinUSB OK／Problem 0、描述元、alt 0 及 Visor 03、01 均通過。
- 82 收到 6＋22 bytes 喚醒框，交易 ID 為 FF。02 兩筆交握沿用實收 ID，兩筆 DLP 依序使用 0、1。離線重新核對 live.log 與 test.py 的獨立預期值，四筆 OUT 逐位元組相符，含標頭依序為 56、52、14、12 bytes，共 134 bytes。回覆本體依序 50、8、34、4 bytes，類型、ID、長度及命令均相符。ReadSysInfo 回報 ROM `0x04103000`、DLP 1.2，與 EndOfSync 狀態均為 0。
- 23:03:47 WinUsb_Free 及 CloseHandle 均成功，23:03:48 確認介面消失、主機無競用或分享，父子程序均 exit 0。未驗證掌機同步狀態是否改變。原始紀錄只存本機下列離線準備目錄，含 once.lock、live.log（SHA-256 `23ccde7b8242dde3b2c8f3e3ddc798ea84196b942cd07e1d67b13edf5c6256f9`）、live.err（空）及 result.txt。
- harness-validator retrospective（base 780bac5，allow 僅本檔）exit 1。四項 OUTSIDE_APPROVAL 均為基線已有的未追蹤項目，未提交。NO_RECOGNIZED_COMPLETION 對應尚未結案的 Phase 04。
- 僅確認獨立診斷路徑。Rust、原版及 VFS 未驗證。維持五格與 Phase 04，專用卡最新狀態見上節。下列單次操作計畫及先前等待核准狀態僅供追溯。

### SJ30 離線準備與原實測範圍（歷史）

**A 離線準備完成，等待首次 Windows 單次實測核准。** Phase 04 進行中，五格仍為 `UNVERIFIED`。增量前 HEAD 與 origin 為 `2659d8f`，四項既有未追蹤內容同上。本次只提交 `doc/task/m7-vfs.md`。新程式、測試及紀錄只存本機 `target/m7-vfs/sj30-net-yb1jfcap/`。未啟動實機等待，未對裝置執行 I/O。核准前不得執行 once。

- Verification: `python -B target/m7-vfs/sj30-net-yb1jfcap/test.py` PASS，exit 0。見同目錄 offline.log 與兩份腳本 SHA-256。Graphify 本機圖譜及下列 Rust 來源已交叉核對。使用舊 live.log 描述元和喚醒框，後續為合成對端。136 項 probe 案例涵蓋逐筆 OUT、不同 ID、1 至 64 bytes 分段、6＋22、keepalive、錯誤身分、短傳輸、格式／版本／狀態錯誤、消失、逾時及 Free／Close。新增描述元反例起初與預期共用常數，分離假裝置資料後全套通過。另驗證等待到期、未恢復判定、隔離副本正常退出與卡住退出 124、臨時檔控制代碼回收及拒絕二次執行。實機清理仍待驗。
- 首次實測假設為下列 NET v1 交握可在 82/02 延續已知入站。僅查 Windows 同步競用、PnP 與本機分享狀態（唯讀 state，無轉接）。核准後才由主機執行 `python -B target/m7-vfs/sj30-net-yb1jfcap/diagnostic.py once`。READY 後等 180 秒，偵測後限 30 秒，每次傳輸政策 4500 ms，單次呼叫另設最長 4950 ms 保護。正常路徑最多四框，含標頭為 56、52、14、12 bytes。要求 ROM 4.1.x、延伸 DLP 1.0 至 1.4 才送正常結束。EndOfSync 可能影響同步狀態。
- 首個異常即停，不補送、不重試。一般路徑依序 Free、Close。驅動卡死由子程序強制退出，明確釋放未驗證。父程序最多觀察介面消失 15 秒，再查競用與分享狀態。保留 once.lock、live.log、live.err、result.txt，分開記錄 NET、ReadSysInfo、EndOfSync、主機恢復。不得推論 Rust、原版、VFS 或 M7 通過。

- `git diff --check` PASS。harness-validator retrospective（base 2659d8f，allow 僅本檔）exit 1，四個 OUTSIDE_APPROVAL 均為開始時已存在的未追蹤項目，未納入提交。NO_RECOGNIZED_COMPLETION 對應本檔未宣告階段完成。範圍另以 Git 核對，驗證器未通過，無階段結案。

**上一輪交接（歷史）。** 使用者選定 Windows 原生 WinUSB，實測留到下一個 session。未建立 A 的雙向測試程式，未啟動等待，未送出任何 Bulk OUT 或 DLP。過往單次授權已用完。離線自測後先說明首次 OUT 的封包、風險及收尾，再取得單次實測核准。不要啟動 WSL、usbipd 轉接或核心追蹤。前一版入站測試的禁止 OUT 條件仍適用於舊腳本。

**已知起點。** Sony CLIÉ PEG-SJ30／Palm OS 4.1。Windows 直接 WinUSB 即時與延遲約 4 秒均收到完整 NET 首框。優先讀本機 `target/m7-vfs/sj30-delay-iwflrjnx/` 的 delay.py、test.py、live.log、live.err、result.txt，以及下表 wake.py、wake1.log。只讀參考，不直接重跑或覆寫。正常測試無須刻意延遲 4 秒。新腳本、測試與原始紀錄放新的本機目錄。系統資訊可能含裝置識別資料，只回報必要版本、長度、狀態及判定。

1. **核對實作。** 依 Graphify 與原始碼核對 `src/protocol/usb.rs` 的 UsbSession::handshake、net_wake_with_or_without_header_runs_dlp_through_end_of_sync，`src/protocol/net.rs` 的 NetSession::usb、handshake、send、receive、request，以及 `src/protocol/dlp.rs` 的 encode、response、system_info、END_OF_SYNC。Rust 目前未匹配 0066，Standard 先查 04。用獨立診斷腳本，不直接跑列庫流程，不改 Rust 或原版。
2. **身分及入站。** 確認無競用同步程序、無分享、唯一 054c:0066、WINUSB OK、Problem 0。以已保存的 64 bytes 描述元核對介面 0 alt 0、82/02 各 64 bytes。先 0xc2、03、value/index 0、長度 6，對照 `02 00 00 01 02 02`，唯一 HotSync 埠 2。再 0xc2、01、value/index 0、長度 2，對照 `01 00`。不查 04。82 讀取類型 01、交易 ID、四位元組大端長度 22、內容開頭 90 01，依實際分段重組。辨識失敗或不符即停。
3. **A 的出站白名單，待單次實測核准。** 以 02 傳送含 NET 標頭的完整框。沿用喚醒交易 ID，依 net.rs 建立 50 bytes hello（12 01）並驗 50 bytes 回覆（92 01），再送 46 bytes confirm（13 01）並驗 8 bytes 回覆（93 00）。交握後交易 ID 重設為 0，只送 ReadSysInfo（DLP 命令 12，參數 00 01 00 04），驗證命令、狀態、長度與版本。正常後以 ID 1 送 EndOfSync（2f，參數 00 00），驗證完成回覆。NET 交握與 DLP 命令分層解析。不得推定成功收尾對掌機同步狀態完全無影響。
4. **自測與停止。** 合成成功對端核對每筆 OUT 的位元組、順序及交易 ID，覆蓋任意分段、短讀寫、錯誤 ID、錯誤狀態、逾時或消失後不再送命令。確認每條路徑都釋放 WinUSB 及裝置控制代碼。主機 READY 後才通知使用者按一次 Local USB HotSync，等候限 180 秒。單次 I/O 上限 5 秒，另設整體期限。異常即停止，不重試。保存時間、stdout、stderr、退出碼及各階段判定。
5. **界線。** 不插 Memory Stick，不讀私人資料庫、不列庫、不備份、不安裝、不重設、不換驅動或啟動自動同步。分別報告交握、ReadSysInfo、EndOfSync 與清理。即使全過也僅證明診斷路徑可行，不能認定正式 Rust、原版或 VFS 通過。維持 Phase 04。

### SJ30 舊入站證據索引

本機證據在 `target/m7-vfs/sj30-p4mqalci/`。下表可離線複核，不必執行探測腳本。缺檔先記為 `UNVERIFIED`，不可用推測補值。

| 證據 | 已確認的結果與限制 |
|---|---|
| `5eb3a70`、probe1.log | SJ30／Palm OS 4.1，USB 1.00，054c:0066，介面 0 alt 0，ff/00/00。bulk 81/01 各 16 bytes、82/02 各 64 bytes。Windows WINUSB、Problem 0。保留現有 oem210.inf，未列 Sony ID，換埠後不保證自動匹配。早期 0000:0002 是列舉失敗標記，原始故障原因未定。 |
| `1f0d83d`、init1.log；`6294d9b`、visor1.log；`f9bb82f`、wake.py、wake1.log | Windows 直接呼叫 WinUSB。擴充查詢 04 曾報 WinError 31。新連線直接查 03、01 成功，HotSync 埠 2，82 分兩次讀得 6 + 22 bytes。未送 bulk OUT，尚未證實完整 NET 交握或 DLP。 |
| `98db15c`、result.txt；`a603fd9`、transfer2.ps1、check.py、transfer2.log | 首次 attach 失敗，未保留原錯誤。保持 PilotLinkM1 運行後成功。sysfs 與 usbfs 讀到相同的 64 bytes，與 Windows 一致。介面無核心驅動占用，uid 0、模式 0664。未驗一般使用者、claim 或 Linux USB 傳輸。已 detach、unbind，複核 Not shared、Windows WINUSB OK、Linux 無目標。 |

Linux 實驗與清理證據保留在文末歷史紀錄。自 `8e35790` 起 SJ30 Linux 實機已移出矩陣，不再安排重測。

### 剩餘工作與通過條件

以下為 6A 前的檢核清單，完成情況見最上方步驟 9。

| 項目 | 已有證據 | 接手後要確認的事項 |
|---|---|---|
| Palm m130／OS 4.1.2，RS-232＋SD | Debian 13.8 WSL2 PilotLinkM1 經 Windows COM8 原樣轉送，卡根與 PALM、兩種取檔、重連、來源複核均有證據。Windows 原生 COM8 獨立 CMP、DLP 1.2、EndOfSync 通過。 | 兩平台連線證據已齊。Windows 引用 Linux 同條件原版及核准例外，勿重跑既有基準。實機短讀未收到資料框，兩格 Rust VFS 待驗證。 |
| PEG-SJ30／OS 4.1，Windows USB | Windows 方案 C 已核准。無卡、16 MB Memory Stick 防寫掛卡、3C 來源、原版列卡、卡根及 PALM 已通過。 | 僅保留 Windows，待兩檔取回、重連、最終來源複核。SJ30 Linux 已移除，不排查 WSL2。暫停 S320 Serial、Treo 650 替代排查。 |

**短讀證據的界線。** m130 實機尾段請求 2、回報 1，主機未收到後續資料框。僅 PTY 合成對照收到 1 byte。T615C 新追蹤證實 NET 宣告 2 後主機等待 30 秒逾時。尚未核准更改架構。

**進入 Phase 05 的門檻。** 依[核准計畫](../milestone/m7-vfs.md#實作計畫)，三個必要格各須有可重現基準，在各自保留的平台證實可連線，Serial 與 NET 的可行性須有證據。模擬器回歸不抵實機格數。條件不足時留在 Phase 04，提出證據與調整方案再等待確認。Rust CLI 實作、完整發行版矩陣與里程碑驗收屬後續階段。

### 本機證據與重跑方式

從倉庫根目錄以 PowerShell 執行以下唯讀檢查。交接時退出 0，確認二進位檔重組、空檔及重連。這個命令只讀本機證據，不啟動 HotSync。

```powershell
wsl.exe -d PilotLinkM1 --exec bash -lc 'cd target/m7-vfs/m130-serial-jjs8ig01 && python3 -B check-m130.py'
```

- **原版與替代基準分開。** [原版 0.12.5](#m130-原版取檔失敗與離線重播) 在 `run-fd15l5u4` 退出 0 但只產生空檔，1030 bytes 超過其 1028 bytes 接收上限。僅 m130 Serial 的 sample.bin 核准使用[隔離副本](#m130-實機二進位檔替代基準)。`diag-rmh41ndy` 取回 131073 bytes，來源、檔案及封包重組一致。交易 0x12、0x13、0x14 分別讀 65536、65536、1 byte，0x15 關檔成功。空檔及重連仍用原版。已知原版空目錄及跨頁列舉崩潰依合成清單與封包比對，無須在收藏機重現。Rust 仍須完整列舉 1536 筆，不能截斷、漏列或重複。
- **工具位置。** 上述目錄有原版轉送腳本 `baseline.py`、僅限 sample.bin 的 `diagnostic.py` 和 `padp.patch`。交接時 WSL 內原版 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer` 與副本 `/tmp/m130-padp-jZscHg/source/src/pilot-xfer` 均存在。下次使用前重新核對，勿假設 /tmp 持久。勿直接執行舊的 `target/m3-wsl-com.py`，其命令會列舉 RAM。
- **專用卡。** SanDisk 16 MB SD，FAT12，空白標籤，原版用 `/card1`。已建好合成資料，不重建、不更改標籤。舊證據目錄 `m515-sd-bm78d71y`、`m515-rx-s5jeqrzk` 實際屬於 m130。[同步前後清單](#m130-重連及來源複核) 在 `target/m7-vfs/m130-presync-lxzw9fmn/`、`target/m7-vfs/m130-postsync-9ydhfgnu/`。交接時重核 tree.json 相同、files.json 摘要一致。既有非測試檔僅查中繼資料。
- **實機操作。** 主機命令及分析由接手者負責。接線、插卡、掌機設定及按 HotSync 由使用者操作，每次只給一個步驟並等回覆。測試前重核裝置，不假設仍是 COM8 或 K:。只在主機命令確實等待時請使用者按一次。不得操作私人資料庫、重設、格式化、覆寫或同步中拔卡。硬體操作前先檢查是否真的需要新證據。

## 舊版實機準備清單（歷史紀錄）

以下為舊版準備與實驗紀錄，僅供追溯。現行範圍以最上方「實機交接」為準，舊版實機 Wi-Fi 步驟已取消。

**先前交接紀錄（機型已更正）。** 使用者已核准實機優先、模擬器回歸，依[更新後的第二批計畫](../milestone/m7-vfs.md)執行。以下歷史紀錄保留作對照。分支 `codex/m7-vfs`，更新前 `31afb98dc5b766e418f4633c3624fc564306bf53`，僅改 `doc/milestone/m7-vfs.md`、`doc/task/m7-vfs.md`。原有四項未追蹤內容不動。沒有進行中的程序，六格實機均為 `UNVERIFIED`。第三台候選 SJ30 待確認，暫不用準備。兩份 Markdown 的 harness-validator planning 提案檢查及 `git diff --check` 均通過。

### 使用者準備與操作

1. 先備妥已充電的 m130、充電器、相容的 RS-232 Serial HotSync 底座或線。電腦沒有序列埠時加 USB 轉 RS-232 轉接器及驅動。一般 USB 同步底座無法代替此路徑。再備 Tungsten C、充電器、支援 2.4 GHz 802.11b 的隔離測試基地台，以及可接入同一測試網段的電腦。
2. 準備讀卡機和一張兩台可辨識的空白標準 SD 卡，可輪流使用。先備份重要資料，取出收藏用卡。若有舊資料、要求初始化或格式化，停止並回報，不要重設掌機。先確認卡片身分及可寫入範圍，再由接手者協助準備合成檔。安全退出讀卡機後插入 Palm，在 Card Info 核對卡名及容量。記下兩台實際 Palm OS 版本。
3. **m130** 接上底座，必要時使用轉接器，在裝置管理員確認 COM 編號。暫時退出占用該埠的 HotSync Manager。開啟 HotSync，選 Local 和 Cradle/Cable（若有多個選項，選序列連線）。告知接手者 OS、卡名、容量、線材及 COM 編號。等主機命令就緒後按一次同步鍵，每次完成後等下一個指示再按。
4. **Tungsten C** 連到隔離 Wi-Fi，確認掌機與主機可互通，記下兩端測試網卡 IPv4。不要降低日常網路安全設定。接手者確認監聽與防火牆後，依[手冊第 310–312 頁](https://palmdr.com/Manuals/Handbook_for_the_TC.pdf#page=322)在 HotSync 選 Network，點同步圖示。首次找不到電腦時選 Other，手動填入掌機可達的主機 IPv4，完成設定再同步。不要填 127.0.0.1。無須提供 Wi-Fi 密碼。
5. 每次回報畫面結果或完整錯誤文字，遮住個人資訊。同步中不拔卡、不斷電。結束後等候確認工作階段已關閉，再交回測試卡複核，復原原本連線設定。

### 接手者執行順序

1. 重讀 AGENTS.md 和第二批計畫，核對 `git status -sb`、`git log -2 --oneline`。核實原版 0.12.5 工具與本機證據仍在，勿假設 WSL 暫存路徑持久。先確認 m130 及專用卡，無須等兩台同時到位。
2. 僅在已確認的空白卡建立合成檔，先於本機驗證，再逐檔複製，不覆寫或整卡灌映像。沿用下文 Phase 04 的 sample.bin（131073 bytes）、zero.bin、PALM/EMPTY 和 PALM/PAGES，PAGES 補至 F0000.TXT 至 F1535.TXT 共 1536 筆。初次掛卡後記錄系統新增目錄，再建立測試前清單與各檔 SHA-256。兩台之間重新核對。若未實際跨頁，另備更大合成目錄後重測。
3. Windows 和 Linux 分別驗證實體端點，一次只讓一個程序持有連線。NetSync 未加密且不驗證對端，依 [README](../../README.md) 僅綁定隔離網卡，事先限定 TCP 14238 只允許測試 Palm，核對來源，測後解除臨時規則。先確認 WSL2 的裝置映射及網路可達性，未經同意不改主機設定。
4. 每次使用全新本機工作目錄，先執行 `pilot-xfer -p <端點> -D / -l` 再通知使用者同步。端點用實際序列裝置或 `net:<主機IPv4>`。依回覆卡名改用 `-D /<卡名> -l`、`-D /<卡名>/PALM -l`，再分別用 `-D /<卡名>/PALM -f sample.bin`、`-D /<卡名>/PALM -f zero.bin`，重連後再列目錄。僅讀合成資料，不同步私人資料庫。已知原版崩潰案例依合成清單和封包驗證，Rust 仍須列全。
5. 記錄退出碼、實際產物、長度、摘要、讀取分段與交易編號、重連及來源複核。原始封包及個資留本機。每個增量更新本檔並提交推送。六格基準和傳輸條件齊備後才進 Phase 05。未執行 Rust 測試或里程碑驗收。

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

## Phase 04　Sony NetSync 取檔與矩陣阻礙（2026-12-19）

Status: Blocked。增量前 `192b924c89890f4659d46ea8d3266b2a2c76f88d`，同分支及四項既有未追蹤內容。本增量僅提交 `doc/task/m7-vfs.md`。本機證據在 `target/m7-vfs/p04/`，以下相對路徑均從該目錄起算。Debian WSL2 PilotLinkM1，`bash target/m7-vfs/p04/lab.sh` 啟動隔離 Wine 32、Chromium 及代理，`node sony.cjs` 載入首批 Sony 測試快照副本。WSL 目錄 `/tmp/tmp.4ycispOKxJ`。初次 CDP 匯入逾時，重啟獨立瀏覽器情境後成功。所有測試程序均已結束。

### Sony CLIÉ T615C／4.1，CloudpilotEmu 2.3.0，Chromium NetSync

- 原 8 MiB 映像匯入提示不相容 Memory Stick。依模擬器建立的 31 MB 卡實際容量，用 `../pkg/usr/sbin/mkfs.fat -a --invariant -C -n M7CARD sony.img 31712`、`../pkg/usr/bin/mcopy -i sony.img -s ../PALM ::` 建 32473088 bytes 副本，SHA-256 `725c565206246253de54897cf3dd904b3de1b8cdb4f7c18117b0e062e23b6356`。匯入、Insert stick 後客體顯示 M7CARD。原版在卡內見新增 Launcher。原始映像未直接掛載。
- 各案例從新目錄執行 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer -p net:127.0.0.1 -D /M7CARD/PALM -l`，變體見同名 .sh、各目錄 result.log。sroot 改用 `-D / -l` 退出 0，報 M7CARD: No such file or directory 且印 PALM。sdir 退出 0，列 EMPTY、PAGES、SAMPLE.BIN、ZERO.BIN、Launcher。sfetch、snet 改用 `-f sample.bin` 退出 0，131073 bytes，與 mtype 讀回及上節合成檔 SHA-256 59143c73…60c16ff 相符。szero 用 `-f zero.bin` 退出 0，0 bytes。
- `snet/trace` 以 strace 6.13 限定原版程序。0x47 回 0xc7 與 4-byte 計數，交易 09、4a 各接 64 個 1024-byte NET 資料框，8b 接 1 個 1-byte 框，同次資料沿用請求編號，下一命令 8d 關檔。現有 net.rs request 只收一框後遞增，需在工作階段內支援後續資料、限制長度與共用期限。尚未確認 Serial，未決定架構。
- 短讀對照 `bash short.sh` 只將原版副本最後請求由 1 改為 2，連結原 libpisock，`bash sshort.sh`。sshort/trace 見回覆計數 1、NET 宣告 2，未讀到該框內容，8c 關檔成功。退出 0 卻僅 131072 bytes。此為診斷副本，不能算完整取檔。
- sempty 用 `-D /M7CARD/PALM/EMPTY -l`，回 d1 00 29 0d 後原版 SIGSEGV，退出 139。解除 HotSync 錯誤重連，spages 用 `-D /M7CARD/PALM/PAGES -l`，退出 0。第一頁已回全部 256 筆與 ffffffff，原版僅印 F0000 至 F0063。pilot-xfer.c print_dir 上限 64，dlp.c 只複製上限內項目。256 筆無法驗證跨頁。
- `bash pages.sh` 在新副本補至 F1535.TXT，pages.img SHA-256 `b69cff5e7c697a4c9c3798b3b14cd3a06a6ec3f30989d0b7e5b58320063fc97b`。換卡重測 slarge，首批 1188 筆，下一次送游標 000094c0 回 d1 00 00 04，原版 SIGSEGV 退出 139。`bash enum.sh`、`bash senum.sh` 用診斷副本跳過逐檔開啟，連續列舉仍同樣失敗。尚未確定裝置拒絕原因與原版崩潰位置。sagain 重連原版取檔退出 0，長度、完整摘要均相符。

### 尚未通過的必要條件

- Sony Serial，Chromium PTY。由上述 Sony 匯出 sony.bin，`wsl -d PilotLinkM1 -- python3 target/m7-vfs/p04/run.py fetch`，PEG-T600、掛卡 true、Local Cradle/Cable。原版根列舉等候 60 秒逾時，bridge.log 未見 Serial 資料，未到取檔。見 `/tmp/pilot-link-m5.lkve_wup`。獨立畫面檢查 e15oe6mu 顯示另選項為 IR，3cx25ezo 確認點擊後進入連線畫面。不能據此斷定硬體不支援。替代條件尚未滿足。
- Tungsten T／5.0，Wine 32 位元 Palm OS Simulator。校正後 Card Info 顯示 No Card Inserted。現有副本含 RAMDisk.dll，未找到可將合成卡匯入此版本的操作，未跑原版。此結果不證明所有掛載方式均不可行。Windows 三格未測。六格完整基準與 Rust 驗證仍 UNVERIFIED。
- 提案待確認。保留六格，先以其他本機 Palm OS 4.x ROM 驗證 Serial，並以具備 SimSlotDrvr／HostFS 的 Treo 650 模擬器試替 Tungsten 兩格，候選均須原版通過後才能替代。Sony NetSync 的空目錄與跨頁建議改以合成卡清單和封包為判準，仍要求 Rust 正確列完整目錄，不接受截斷。未核准前不改矩陣或驗收方式。Phase 05、06 未進入，未改 Rust、未跑 Cargo、未做完工審查或驗收。

## Phase 04　替代機型與列舉基準（2026-12-19）

Status: In progress。增量前 `eed2e3dc58523a4eb2b1993560a8cb50207454ce`，分支 `codex/m7-vfs`，保留上述四項未追蹤內容。使用者已核准前節提案，僅更新 `doc/milestone/m7-vfs.md`、`doc/task/m7-vfs.md`。harness-validator planning 提案檢查 PASS。仍須六格正向測試，候選未通過原版基準前不替換。以下使用 Debian WSL2 PilotLinkM1，實驗副本在 `/tmp/tmp.LZYblEh7aq`，原版為 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer`。

- Sony T615C NetSync。從 `target/m7-vfs/p04` 執行 `../pkg/usr/bin/mdir -b -i sony.img ::PALM/EMPTY`、`../pkg/usr/bin/mdir -b -i pages.img ::PALM/PAGES`。Python 逐項比對 alt/empty 為空、alt/names 恰為 F0000.TXT 至 F1535.TXT。原版 sempty/trace、slarge/trace 斷言 PASS，空目錄回 d1 00 29 0d，大目錄首批計數 04a4，下一請求沿用 000094c0，回 d1 00 00 04，兩者其後均 SIGSEGV。strace 僅保留資料框前段，完整清單依映像判定。Rust 應辨識空目錄並完整列出 1536 個不同檔名，每個恰一次。尚未證明如何讀完後續頁。
- Sony CLIÉ S320，CloudpilotEmu 2.3.0 Chromium PTY。從倉庫根目錄執行 `python3 /tmp/tmp.LZYblEh7aq/run.py probe`，Sony_s320.rom 回報 PEG-S320、0x04000000（4.0），校正後掛 sony.img 回 true，客體見 M7CARD。掛卡切換到 Launcher，首次點擊不計。重新開啟 HotSync，Local Cradle/Cable 進入連線畫面。背景試跑無退出碼，前景 `timeout 18 /tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer -p /dev/pts/2 -D / -l` 退出 124，root3.log 空，alog、`/tmp/pilot-link-m5.m_9j1tf4/bridge.log` 未見 Serial 資料。不能據此判定硬體不支援。
- Treo 650，Palm OS Simulator SprintCdmaRelEnUS，客體 OS 版本 UNVERIFIED。使用者接受授權並授權在隔離副本同意。Wine 32 位元、Xvfb :96，僅複製程式、ROM、設定、授權及合成 PALM 到 Card1。初次缺授權文字，補齊後啟動。原設定 GSM=1、CDMA=0，前兩次未完成設定。sim3 依附帶 Treo_650_Simulator_History.txt 配對 Sprint ROM，改 GSM=0、CDMA=1，另調整視窗位置，未單獨歸因。以 `DISPLAY=:96 WINEPREFIX=/tmp/tmp.LZYblEh7aq/wine WINEARCH=win32 wine PalmSim.exe` 啟動。完成校正後 Launcher 類別列 POSESlot1，程序載入 SimSlotDrvr.dll、HostFS.dll、NetLibNT.dll，Card1/PALM 多出 Launcher，sample.bin 及 zero.bin 摘要符合來源。
- RedirectNetLibCalls=1，LANSync、Modem Sync Network、Primary PC localhost／127.0.0.1。從實驗目錄設定 lab 為倉庫 target/m7-vfs/p04 絕對路徑並 export，`bash trial root -D / -l` 遇缺少 Bluetooth 元件及要求選服務，選 Untitled 後 `bash trial net -D / -l` 進入 Network HotSync 4.0 連線畫面。兩次 `pilot-xfer -p net:127.0.0.1 -D / -l` 均 24 秒逾時退出 124，root/trace、net/trace 停在 TCP 14238 accept。取消後持續等待。重新啟動加 `strace -f -e trace=connect,bind,sendto` 超過 130 秒仍白畫面，guestnet、log5、restart.png 僅能佐證該次啟動，無法解釋前次逾時。

Status: Blocked。以上實驗均已停止。S320 與 Treo 650 都未到原版 VFS 列舉或取檔，不能替換。下次可用全新 NVFS 副本，僅於 HotSync 前附加追蹤，對照首批僅填 Primary PC Address 的設定。Serial 仍缺可連線並支援 VFS 的 4.x 組合。六格及 Windows 實測仍 UNVERIFIED。未進入 Phase 05、06，未變更 Rust、執行 Cargo、完工審查或驗收。

## m130 主機端預檢

2026-12-19，Phase 04。增量前 `codex/m7-vfs` 本機及 origin 均為 `53d8a742c7c088a2dd9914162b6011216d314a2f`。僅更新 `doc/task/m7-vfs.md`。保留未追蹤的 `AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md` 和已忽略的本機圖譜。

- Windows 10.0.26300，Rust GNU 1.100.1。`Get-CimInstance Win32_PnPEntity` 與 SERIALCOMM 對照確認 COM3、COM8 為 AX99100 PCIe 序列埠，狀態 OK。COM9 至 COM12 為藍牙。未見 USB 轉 RS-232 或 HotSync 程序，未開埠，實際接線及占用情形待確認。
- `wsl -d PilotLinkM1`，Debian 13.8 WSL2。上一輪的 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer --version` 退出 0，版本 0.12.5，`--help` 有 `-D`、`-l`、`-f`。以 `cmp` 核對該來源樹與本機 0.12.5 的 pilot-xfer.c、pi-dlp.h、dlp.c、padp.c，四檔相同。`target/m7-vfs/p04/pkg/usr/bin/strace` 6.13 可追蹤 `/usr/bin/true`。未見 ttyUSB 或 ttyACM。
- Linux Python 3.13.5 的原始模式 PTY 雙向各傳 0x00 至 0xff，逐位元組相符。從 WSL 啟動 Windows Python 3.14.3，載入 `target/m2-windows-runtime/pyserial` 3.5，以 `loop://` 回送上述序列四次共 1024 bytes，相符。舊 `target/m3-wsl-com.py` 指定的 MSYS2 Python 已不存在，且固定 COM8 及 RAM 列舉，勿直接執行。實測須用確認的埠、現有 Windows Python 和 `target/m3-com-relay.py`，以 9600 baud 原樣轉送，原版指定 `PILOTRATE=9600` 及 `-D /`。尚未驗證實體連線或 PADP 交易。
- 既有 `target/m7-vfs/p04/` 下的 `pages.img`、`sfetch/sample.bin` 和 `szero/zero.bin` 經 `sha256sum` 與上文摘要相符。以 `target/m7-vfs/pkg/usr/bin/mdir -b -i` 讀映像，Python 比對 EMPTY 為空、PAGES 恰為 F0000.TXT 至 F1535.TXT 各一次。兩個舊取回檔逐位元組符合合成規格。以上僅核對本機舊證據。

六格實機仍為 `UNVERIFIED`。未操作實體卡或掌機，沒有測試程序等待同步。先確認 m130 的 Palm OS 版本、電量，再確認 RS-232 底座、接線及專用空白 SD 卡與可寫入範圍。暫停 S320、Treo 650 排查。未改 Rust、未跑建置或測試套件，未進入 Phase 05、06。

### m130 掌機狀態

Phase 04，增量前 `codex/m7-vfs` 為 `17453f6`，三項未追蹤檔案不變。僅更新 `doc/task/m7-vfs.md`。使用者在 Palm m130 上確認 Palm OS 4.1.2、電池目測滿格、可正常操作。尚未取得通訊證據，六格實機仍為 `UNVERIFIED`。下一步確認底座或同步線的電腦端接頭，再決定接線及實際 COM 埠。

2026-12-20，增量前 `aecde19`，同分支及三項未追蹤檔案，僅更新本檔。使用者確認 DB9 RS-232 底座直連電腦，m130 已放上並顯示充電。Windows 再查 SERIALCOMM 及 Win32_PnPEntity，AX99100 的 StnSerial0 為 COM3、StnSerial1 為 COM8，兩者狀態 OK，未見 HotSync 程序。供電及裝置清單無法判定實際接線或埠是否可用。未開埠、未同步。下一步確認另一個序列埠有無接其他設備，避免干擾，再依掌機送出的 Serial 訊號辨認端點。六格仍為 `UNVERIFIED`。

2026-12-20，增量前 `d44d49f`，同分支及三項未追蹤檔案，僅更新本檔。使用者確認另一個 DB9 空置。Windows Python 3.14.3、pySerial 3.5 同時開啟 COM3、COM8（9600 8N1），待機控制線無法區分。被動接收上限 180 秒，使用者按一次 HotSync。COM3 收到 0 bytes，COM8 收到 146 bytes。00:27:50 辨認 CMP WakeUp 後關閉兩埠，退出 0。僅在本機 `target/m7-vfs/m515-rx-s5jeqrzk/` 留存 `result.txt` 和 `COM8-wake.bin`。

端點辨認 PASS。26 bytes 喚醒框的 SLP 標頭校驗及 CRC-16 複核通過，交易編號 0xff，CMP 1.3 宣告 230400 baud。主機未回送資料或協商速率，後續原版基準仍從 9600 baud 開始。未執行 DLP，尚無 VFSFileRead 分段或交易編號恢復證據。未讀寫卡片或私人資料庫，六格仍為 `UNVERIFIED`。下一步確認專用卡、讀卡機及允許新建的路徑。

### m130 測試卡

2026-12-20，增量前 `bbb8174`，同分支及三項未追蹤檔案，僅更新本檔。使用者提供 SanDisk 16 MB 標準 SD 卡，回報空白且備有讀卡機。插卡前 `Get-Disk` 未列出裝置，改以 `Get-CimInstance Win32_DiskDrive` 確認 4 顆磁碟（編號 0 至 3），`Win32_LogicalDisk` 列出 C、D、F、G、H、I，無 16 MB 裝置。待插卡後以新增裝置、容量及磁碟區對應核實，檢查是否空白並確認專用範圍後才可建立合成檔。尚未寫卡，六格仍為 `UNVERIFIED`。

2026-12-20，增量前 `b9cd738`，同分支及三項未追蹤檔案，僅更新本檔。使用者插入卡片並同意建立上列四項合成資料。唯讀查詢 Win32_DiskDrive、分割區與磁碟機關聯，新增讀卡機中只有 SD/MMC 插槽有已掛載磁碟區。本次為磁碟 6、分割區 0、K:。MSFT_Disk 回報 14745600 bytes，分割區起點 29184 加長度 14716416 與之相符。FAT12 磁碟區容量 14696448 bytes，標籤空白。

**阻礙：卡片已有檔案。** 唯讀檢查目錄項目時發現 PALM 下既有子目錄內有 1 個檔案，依實機交接停止。未開啟該檔、未寫卡、未格式化、未變更標籤，未啟動同步。待使用者備妥空白專用卡，再從裝置對應及空白檢查重做，不沿用本次磁碟編號或代號。六格實機仍為 `UNVERIFIED`，留在 Phase 04。

#### 2026-12-20　m130 合成卡準備與首次讀回

增量前 `codex/m7-vfs` 為 `59e39a9`，三項未追蹤檔案不變，僅提交本檔。回報既有檔案後，使用者再次確認這張卡可供測試。沿用已同意的四項新增範圍，使用這張非空白專用卡，保留既有目錄及檔案。不讀取既有檔案內容，不格式化，不更改空白磁碟標籤。M7CARD 是合成規格範例，實機卡名待查。

- Windows Python 3.14.3 先在本機 `target/m7-vfs/m515-sd-bm78d71y/PALM/` 依上列規格建立來源。拋棄式副本測試確認同名 sample.bin 會阻止複製且保留原內容，正常複製及逐檔比對通過。
- 重新核對 SD/MMC 讀卡機、磁碟 6、分割區 0、K:、FAT12、磁碟區識別與容量。確認路徑無重導、四項均不存在後，以排他新建模式逐檔複製。PALM 下原有 Launcher、programs，新增 EMPTY、PAGES、zero.bin、sample.bin。
- 初次讀回 PASS。Python 逐檔比較位元組、長度及 SHA-256，PowerShell 另核對目錄及兩檔摘要。EMPTY 為空，PAGES 恰有 F0000.TXT 至 F1535.TXT 各一次且均為 0 bytes。zero.bin 0 bytes、sample.bin 131073 bytes，摘要均符合上列規格。共 1538 個合成檔，本機 `source.json`、`card-initial.json` 清單的 SHA-256 均為 `2ed95ae9f647e06d1ad5dd92cbc5452bb1f006b948ec4d6f12ec745cdf822ac4`，僅涵蓋新增檔案。
- 以 Windows Shell 退出 K:。初查仍有磁碟區記錄，複查 K: 及讀卡機各槽位均已離線。下一步插入 m130，核對 Card Info。初次掛卡後仍須記錄系統新增項目與測試前清單。尚未執行原版實機 VFS 命令，六格仍為 `UNVERIFIED`。

### m130 機型更正及首次掛卡

2026-12-20，修訂前 `codex/m7-vfs` 為 `978e57643143eec4719645f6931051e23039efd5`。保留未追蹤的 `.codex-attachments/`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md`。修訂範圍為 `doc/milestone/m7-vfs.md` 及 `doc/task/m7-vfs.md`。

- 照片機身標示 m130，使用者確認掌機版本、COM8 喚醒測試及照片均為同一台，核准以 m130／4.1.2 取代 m515 兩格，繼續 Phase 04。先前證據路徑中的 m515 前綴保留，未測過 m515。六格及驗收條件不變。
- Card Info 顯示 Card、Secure Digital Card、SanDisk SD016，總計 14.0 MB、可用 13.6 MB、已用 368.0 KB。寫卡後主機紀錄為 (14696448 − 14319616) / 1024 = 368 KiB，已用量相符。畫面名稱尚未經原版 VFS 磁碟區列舉核實。照片與裝置識別資訊僅留本機。
- 規劃檢查通過。`harness-validator --stage planning` 核對兩份 Markdown 提案及一份計畫，無發現。`git diff --check` 通過。
- 下一步由使用者安全取卡放回讀卡機，重新核對裝置，唯讀記錄第一次掛卡後的變化及合成檔 SHA-256。尚未進行實機 VFS 列舉或取回，六格均為 `UNVERIFIED`。

### m130 同步前卡片複核

2026-12-20，增量前 `codex/m7-vfs` 為 `18d6ecc`，保留上述四項未追蹤內容，僅提交本檔。首次掛卡後由使用者插回讀卡機。Windows 重新核對 SD/MMC 裝置、分割區、FAT12 容量、磁碟區識別碼及路徑。K: 可用 14319616 bytes，與寫卡後一致。

- 同步前複核 PASS。卡根及 PALM 各為原有的 3、6 個項目，未見增減。Audio、Launcher、EMPTY 為空。PAGES 恰為 F0000.TXT 至 F1535.TXT 各一次。以 Python 逐檔讀回比對 1538 個合成檔的內容、長度和 SHA-256，全部符合來源。既有 programs 子樹仍為一個子目錄及一個檔案，僅記錄中繼資料，不讀檔案內容，不進入 Windows 系統目錄。
- 本機 `target/m7-vfs/m130-presync-lxzw9fmn/` 保留 `tree.json` 和 `files.json`。後者與首次讀回及來源清單逐位元組一致，SHA-256 為 `2ed95ae9f647e06d1ad5dd92cbc5452bb1f006b948ec4d6f12ec745cdf822ac4`。測試後重比。Windows Shell 退出後讀卡機仍保留空槽代號，確認無分割區、容量、檔案系統且 IsReady 為 false。未在卡上寫檔。
- 下一步在 m130 使用 Local、Cradle/Cable，原版先執行 `-D / -l`。尚無實機 DLP 結果，六格仍為 `UNVERIFIED`。

### m130 原版磁碟區與目錄

2026-12-20，增量前 `4811dd6`，同分支及四項未追蹤內容，僅提交本檔。以下實機證據在本機 `target/m7-vfs/m130-serial-jjs8ig01/`，每次獨立目錄保留 trace、result.log、exit。從倉庫根目錄執行 `wsl -d PilotLinkM1 --exec python3 -B target/m7-vfs/m130-serial-jjs8ig01/baseline.py -D / -l`。Debian 13.8 WSL2 執行 `PILOTRATE=9600 /tmp/pilot-link-c.rVUbWk/source/src/pilot-xfer -p serial:/dev/pts/1 -D / -l`，Windows 經 COM8 原樣轉送，不轉換 PADP 標頭。

- `run-4b51opw2`，`-D / -l` 退出 0。ReadSysInfo 版本 0x04123000。0x55 回一個磁碟區 0x0003，0x56 回覆中的 slotRefNum 為 1，0x57 回空標籤。原版直接列卡根 PALM、Audio、System Volume Information，未印出卡名。依 findVFSPath 的 card 加插槽編號規則改用 /card1。
- `run-_wqigh0r`，`-D /card1/PALM -l` 退出 0。列出 Launcher、programs、EMPTY、PAGES、ZERO.BIN、SAMPLE.BIN，與來源比對僅兩個檔名大小寫不同。長度 0 和 131073 正確。原版唯讀開啟各項查詢屬性，未列舉 programs 內部。CMP 前一個 SLP type 3 前導框 CRC 不符（收到 98e4，計算 9864），原因未定。
- 兩次 CMP 均選 9600，從 CMP 起 SLP 標頭及 CRC 通過。各有 23、35 對 DLP 請求及回覆，PADP 使用 6 bytes 長標頭，交易編號逐對相符，EndOfSync 均回 af 00 00 00。0x51 首次回游標 ffffffff 和 3、6 筆，再次回 0 筆。0x5c 查目錄大小各 3、4 次回 0x2a12，原版仍印出 32765、32767，不採用為目錄大小。尚待取檔及重連，六格仍為 `UNVERIFIED`。

### m130 取檔等待

2026-12-20，增量前 `2e339e1`，同分支及四項未追蹤內容，僅提交本檔。上節腳本使用 `-D /card1/PALM -f sample.bin`，目錄 `run-1p5hmj09`。等候超過三分鐘仍未記錄到任何雙向位元組。原先 360 秒共用期限所餘時間可能不足，確認程序目錄與命令及 trace 只有命令列後，主機以 SIGTERM 結束等待（原版子程序 -15、外層 241）。result.log 為空，沒有取回檔案。已確認轉送程序結束。未進入 CMP 或 VFSFileRead，無法判斷取檔結果或未收到訊號的原因。

本機 baseline.py 改為等候 180 秒，首次收到 Palm 資料時另給 360 秒，不再延長。Python 語法及模擬時鐘斷言通過，尚未實測新計時。先確認掌機狀態，下一次用新目錄啟動相同命令，再請使用者按鍵。保留兩次列舉證據，兩種取檔、取檔後重連、來源複核仍待驗證。六格均為 `UNVERIFIED`。

### m130 原版取檔失敗與離線重播

2026-12-20，增量前 `206052c`，同分支及四項未追蹤內容，僅提交本檔。使用者確認前次等待期間尚未按鍵。本次在主機就緒後按一次，沿用上節原版命令及實機條件。證據均在本機 `target/m7-vfs/m130-serial-jjs8ig01/`。

- `run-fd15l5u4`，`-D /card1/PALM -f sample.bin` **FAIL**。退出 0，result.log 報 0 KiB，實際 sample.bin 為 0 bytes，預期 131073。不得將它當作空檔成功。COM8 已釋放。CMP 前一個 type 3 前導框 CRC 不符，CMP 起的雙向 SLP 標頭與 CRC 校驗通過。
- 0x5c 回 0x00020001。0x47 請求 65536 bytes，交易編號 0x12，回 c7 01 00 00 20 04 00 01 00 00。主機確認此回覆。掌機另以相同 0x12 傳送 PADP 首段，旗標 0x90，宣告總長 65536，實際首段 1024 bytes 與來源相符。主機收到首批 64 bytes 後即送 0x45 關檔（交易編號 0x13），未確認首段。後續沒有成功的關檔或 EndOfSync 回覆。這只證明失敗路徑解除交易編號固定，尚未證明正常讀完後的恢復。
- 根因定位：原版 libpisock/padp.c 的 padp_rx 首段及續段都先用 4 + 1024 呼叫下一層。libpisock/slp.c 的 slp_rx 讀完標頭，若長度超限即回 PI_ERR_PROT_BADPACKET。實機為 6 + 1024 = 1030。另見 padp_rx 累加資料時固定減 4，與實際長標頭不同。未修改原版或 Rust。
- 單變因對照：Python 建立獨立 PTY，原版開啟 SLP 錯誤紀錄，重播 trace 至 0x47 回覆確認，逐次核對主機輸出。只改首段資料長度並重算長度與校驗。先送 10 bytes SLP 標頭，觀察 250 ms。原樣 1030 及對照 1029 均立刻送交易 0x13 的關檔命令，slp.log 記錄 `SLP RX Packet size exceed buffer`（`replay-1030-0pr_vg6z`、`replay-1029-h331njr3`）。1028 等到資料送完才回 0x12 的 ACK，無該錯誤（`replay-1028-vd96bhl5`）。各次取得辨識結果後即停止離線程序。
- 原核准例外只涵蓋列舉崩潰。已提出隔離診斷副本及比對基準方案，保留原版失敗。實機完整取檔、空檔、重連與來源複核待驗證。六格仍為 `UNVERIFIED`。

### m130 長標頭取檔例外核准

2026-12-20，修訂前 `fedfe6ab816406698621b987e8f11baffaa730bb`，分支 `codex/m7-vfs`。保留未追蹤的 `.codex-attachments/`、`AGENTS.md`、`pilot-link-0.12.5.code-workspace`、`status.md`。修訂 `doc/milestone/m7-vfs.md` 與 `doc/task/m7-vfs.md`。使用者核准只在隔離副本修正 PADP 長標頭長度計算，m130 Serial 的 sample.bin 以副本完整取回、實機封包與來源 SHA-256 作為替代基準。原版失敗照錄，其他案例、六格及 Rust 要求不變。先比較原版與副本對相同 PTY 封包的反應，再做實機檢查。

規劃檢查通過。harness-validator planning 核對兩份 Markdown 提案及一份計畫，無發現。git diff --check 通過。

### m130 隔離副本與重播對照

2026-12-20，增量前 `50d6a26`，同分支及四項未追蹤內容，僅提交本檔。依核准在 Debian PilotLinkM1 的新目錄 `/tmp/m130-padp-jZscHg/source` 使用原版建置樹副本，保留原版工具。原版 padp.c、libpisock 及 pilot-xfer 執行檔的 SHA-256 前後一致。

- 只修改副本 libpisock/padp.c 的 padp_rx：首次及續段依最長 6 bytes 標頭預留接收長度，扣除實際 4 或 6 bytes 標頭。`make -C libpisock libpisock.la` 通過。副本啟動腳本指向副本函式庫，以 LD_DEBUG=libs 核實載入 `/tmp/m130-padp-jZscHg/source/libpisock/.libs/libpisock.so.9`。本機 `target/m7-vfs/m130-serial-jjs8ig01/` 保留 padp.patch 與限於 sample.bin 的 diagnostic.py。
- 離線對照 PASS。用同一份 run-fd15l5u4 實機資料從頭重播到原樣 1030 bytes 的首段，副本等到完整框後才回交易 0x12 的 ACK，沒有超限錯誤。另合成其餘 63 段，逐段遞增 1024 bytes 位移；64 個 ACK 均核對通過，產物前 65536 bytes 與來源相同，下一個 0x47 交易為 0x13。見 `corrected-1030-4ihx2kps`。此處停止離線程序，未將合成續段列為實機證據。使用者回報前次實機有錯誤提示，文字待確認。

### m130 實機二進位檔替代基準

2026-12-20，增量前 `5ad2a34`，同分支及四項未追蹤內容，僅提交本檔。m130／4.1.2、SD、COM8 原樣轉送、9600 baud、Debian 13.8 PilotLinkM1。執行 `wsl -d PilotLinkM1 --exec python3 -B target/m7-vfs/m130-serial-jjs8ig01/diagnostic.py -D /card1/PALM -f sample.bin`，使用已核准的 0.12.5 隔離副本與 serial:/dev/pts/1。本機證據 `target/m7-vfs/m130-serial-jjs8ig01/diag-rmh41ndy/`。

- 隔離副本退出 0，替代基準 PASS。sample.bin、從雙向 trace 重組的檔案、原合成來源及產生公式逐位元組相同，131073 bytes，SHA-256 `59143c73fbc669c18bdeb36c7cfa13888c03a2d935b18d939c628692360c16ff`。原版 run-fd15l5u4 仍為 FAIL。
- 每個 VFSFileRead（0x47）先回 0xc7 及讀取長度，再以相同交易編號傳送獨立 PADP 資料。0x12、0x13 各 65536 bytes，各 64 段、每段 1024 bytes。首段旗標 0x90，長度 65536；續段以位移定位，尾段旗標 0x50，位移 64512。0x14 讀最後 1 byte，單段 0xd0。三次讀完後 0x15 關檔成功，EndOfSync 使用 0x01 並成功。
- CMP 前一個 type 3 前導框 CRC 不符。從 CMP 起 SLP 標頭與 CRC 通過，雙向 144、15 個資料框和對向 ACK 的交易編號、旗標與長度或位移逐一相符。此項不代表 Windows 原生或 Rust 已驗證，六格仍為 `UNVERIFIED`。

### m130 原版空檔

同一增量以未修改的原版 0.12.5 執行 `baseline.py -D /card1/PALM -f zero.bin`，`run-c7on__rs` 退出 0。實際產出 zero.bin 0 bytes，SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`，與來源相符。0x5c 回報 0，沒有送出 0x47，關檔及 EndOfSync 成功。CMP 前一個 type 3 前導框 CRC 不符，CMP 起雙向各 12 個資料框及 ACK 核對通過。空檔取回 PASS。

### m130 重連及來源複核

2026-12-20，增量前 `94c68ec`，分支 `codex/m7-vfs`，四項未追蹤內容保持原狀，僅提交本檔。

- **重連 PASS。** 取檔後重新執行原版 `baseline.py -D /card1/PALM -l`，本機 `target/m7-vfs/m130-serial-jjs8ig01/run-n9_0x4gc/` 退出 0。35 對 DLP 交易相符，兩筆 0x51 回覆與取檔前 run-_wqigh0r 逐位元組一致（6 筆、0 筆）。4 次查目錄大小同樣回 0x2a12。CMP 前一個 type 3 前導框 CRC 不符，從 CMP 起雙向各 36 個資料框及 ACK 通過，EndOfSync 成功。轉送已結束。
- 在上述本機證據父目錄以 WSL2 執行 `python3 -B check-m130.py` 複核兩次清單、替代取檔重組與原版空檔。彙整腳本首次缺少 hashlib 匯入，補上後退出 0，見 check-m130-final.log。原始封包、照片與檔案均未提交。
- **合成來源複核 PASS。** 使用者重新插入讀卡機。Windows 唯讀核對裝置與磁碟區，K: 可用量仍為 14319616 bytes。比對 `target/m7-vfs/m130-presync-lxzw9fmn/` 與 `target/m7-vfs/m130-postsync-9ydhfgnu/`，tree.json、files.json 各自前後逐位元組相同。卡根及 PALM 無增減，EMPTY 空白，PAGES 1536 個檔名完整且唯一。全部 1538 個合成檔內容、長度與 SHA-256 未變。再與 diag-rmh41ndy 的 sample.bin 和 run-c7on__rs 的 zero.bin 逐位元組比對一致。既有非測試檔僅比對路徑摘要、大小、時間和屬性，未讀內容；略過系統目錄。已安全退出，讀卡機空槽保留代號。
- 以上為 Debian WSL2 經 Windows COM8 的參考流程，不能代替 Windows 原生 VFS 或 Rust 測試。未在收藏機重現已知原版空目錄與跨頁崩潰，Rust 仍須完整驗證。尚待 Tungsten C、第三台機型及各平台必要條件。六格仍為 `UNVERIFIED`，不進入 Phase 05、06。

### Tungsten C 無線網路硬體限制

2026-12-20 因現有 AP 不支援掌機所需的舊式無線規格與加密方式，使用者先指示暫停。2026-12-21 使用者核准將全部實機 Wi-Fi 測試移出 M7 第二批計畫。Tungsten C 的 Windows、Linux 兩格均排除，無須架設 AP、變更網路或補測。保留此紀錄說明原因。

同步更新本機 `status.md` 的 Hardware Limitation 章節，維持未追蹤。僅提交本進度紀錄，其餘未追蹤內容保持原狀。

### Phase 04　交接後離線複核

2026-12-20，增量前 `codex/m7-vfs` 本機與 origin 均為 `66c022f`。本輪各增量只提交本檔，保留交接所列四項未追蹤內容、圖譜及本機證據。未接觸掌機或卡片。

- 依頁首命令重跑 `check-m130.py` 退出 0。既知 CMP 前 type 3 CRC 異常仍在。從 CMP 起檢核通過，0x12 至 0x14 共 64、64、1 段，重組與來源及產物一致，關檔、結束、空檔和重連通過。原版 run-fd15l5u4 仍為退出 0、產物 0 bytes 的失敗案例。同步前後保存的 tree.json、files.json 各自逐位元組相同，後者 1538 筆。
- PilotLinkM1 上對頁首兩個路徑各跑 `LD_DEBUG=libs <路徑> --version`，均為 0.12.5，分別載入各自的 libpisock.so.9。兩個 src/.libs/pilot-xfer 的 SHA-256 相同，原版及副本函式庫分別以 1ffc7bc7、4da90d13 開頭。snet 與 sshort 的 trace 均在。下一步離線區分短讀與完整尾段，六格維持 `UNVERIFIED`。

### Phase 04　Serial 短讀離線對照

2026-12-20，增量前 `72d318c`。假設原版依請求量等資料，未以 DLP 計數為終點。以末段 ACK 後至 0x15 關檔的時間及產物區分，最長等 38 秒。PilotLinkM1 進入 `target/m7-vfs/offline-p04-qKHTHtzM`，執行 `PILOTRATE=9600 python3 -B serial.py control extra` 和 `PILOTRATE=9600 timeout 48 python3 -B serial.py short`。初次漏設速率，CMP 與錄製值不符即停止，未計入結果。

- 獨立 PTY 重播 diag-rmh41ndy，核對每組主機輸出、ACK、關檔與 EndOfSync。各用新目錄和已核准的 m130 sample.bin 隔離函式庫。control-cskr5ux1 原請求、DLP、資料均為 1，立即關檔，131073 bytes，**沒有短讀**。
- short-3pvyswh3 改用既有 `/tmp/tmp.4ycispOKxJ/short`（short.c 與原版僅 pilot-xfer.c:783 尾段請求加 1 不同）。確認交易 0x14 請求 2，回報和資料保持 1。主機 ACK 後 32.032 秒才送 0x15，僅留下正確前綴 131072 bytes。extra-dq0kc2x9 相對 short 只把 PADP 資料改為 2（附加 0xa5，同步調整長度、校驗和預期 ACK），立即關檔並寫入 131074 bytes，含額外位元組。三次均退出 0。
- `libpisock/dlp.c:4154` 固定 PADP 編號後執行請求，迴圈從請求量扣除 pi_read 結果，未用回覆計數。若最後一次讀取失敗會回負值，pilot-xfer.c:782 於寫入前跳出。padp.c 首段等待 30+2 秒與觀測相符。這驗證主機行為，不能推定 m130 短讀時的資料框，亦不替換實機基準。下一步複核 NetSync，六格仍 `UNVERIFIED`。

### Phase 04　T615C NetSync 短讀重現

2026-12-20，增量前 `56442d8`。既有 snet、sshort 兩份 trace 及產物均已複核。舊追蹤未含 select，標頭之後的 256-byte recvfrom 是下個命令清空輸入（inet.c:438）。EAGAIN 只能說明當時無資料。為區分未讀到內容與讀到部分內容，增加等待系統呼叫及計時，收到資料或等候逾時即判讀。

- 本機 `target/m7-vfs/offline-p04-qKHTHtzM/`。PilotLinkM1 執行 `bash lab.sh`，獨立 Chromium、CloudpilotEmu 2.3.0 與代理均限回環，Windows 以既有 verification/node_modules 和首批測試快照執行 `node net.cjs`。T615C／4.1 匯入 p04/sony.img 的 card.img 副本並插卡，確認 M7CARD，選 HotSync Modem。依序執行 `bash net.sh control`、`bash net.sh short`，原版及只改尾讀請求的既有 short 共用原版函式庫。strace 加 -tt -T、pselect6 等，外限 48 秒。重跑用新目錄，勿沿用 done 旗標。代理與瀏覽器均已結束，兩映像雜湊仍為 725c5652…b6356。
- 新舊四份追蹤的 0x09、0x4a 各有 64 個同編號 1024-byte 資料框。net-control-mWWGZRwm 交易 0x8b 請求、回報、NET 長度皆 1，讀到 00，0x8d 關檔。131073 bytes，SHA-256 與來源一致。
- net-short-EpukJque 交易 0x8b 請求 2、DLP 回報 1、NET 宣告 2。12:26:10.287386 收到標頭，緊接著對同 socket 的 pselect6 等待 30.030157 秒回 0（Timeout），再清空輸入得到 EAGAIN。0x8c 關檔、0xff 結束成功。只保留正確前綴 131072 bytes。兩次退出 0，與舊產物各自相同。
- 這次確認主機在期限內沒有可讀的框內容。無法據此判定客體與代理各自送出多少、是否補位，或推廣至 Tungsten C。net.c:407 的一般接收路徑每收完一個資料框才推進編號，未收完的框不計。下一步核對 Rust 邊界和失敗處理。模擬器結果不抵實機，六格仍 `UNVERIFIED`。

### Phase 04　Rust 工作階段可行性

2026-12-20，增量前 `729bec3`。Graphify 既有圖譜覆蓋 src 下 16 份 Rust 檔，路徑及 AST 來源雜湊均相符。從 SerialSession、NetSession、Request 追查後對照原始碼與本機 C 版。**可沿用現有連線與拆框，單次 request 仍無法完整取檔。** 以下是評估，未修改產品或決定架構。

- Windows GNU 1.100.1，從倉庫根目錄對 `target/m7-vfs/offline-p04-qKHTHtzM/rust-od8fgado` 的原始碼副本執行 `cargo test --offline --locked --manifest-path <副本>/Cargo.toml --lib phase04` 及改用 `protocol::` 篩選。focused.log 3/3、protocol.log 37/37（含該 3 項）。只在本機副本附加診斷測試。實機首段經 FrameReader 及 Packet 解出 1030、長標頭、1024、總量 65536。只改總量為 65535 可接收首段，原值被 Message::push 拒絕。DLP 可解析 0xc7 的四位元組計數。TCP 回環送正常 0x8b 回覆及同編號資料，request 僅交回前者，推進至 0x8c，下一請求遇殘留框回 InvalidData 並關閉。通過表示限制可重現。
- **Serial／SLP。** serial.rs:90、slp.rs:89 已逐段讀滿、驗證標頭與 CRC，SLP 的 u16 限單框。padp.rs:271–333 可解析及回覆 4、6 bytes 標頭，檢查首尾、位移及總長，另有重送 ACK、取消處理。65535 是整則 PADP 訊息上限。9600 8N1 純資料 65536 bytes 至少 68.27 秒，已超過預設每命令 30 秒。建議先以不超過 8192 bytes（純資料約 8.53 秒）且不超過剩餘檔長的請求驗證，保留既有上限。此大小未經實測。若須單次收 65536，僅對 VFS 資料另定受限長度及足夠期限。ACK 等待 2 秒、最多三次僅適用送出片段。
- **PADP 編號。** padp.rs:79–143 目前每個 request 收一則後推進 2。C padp.c:210、446、791 與實機相符。普通命令 0x11 之後，第一次固定時取 0x12，並非已算好的 0x13。每次讀的 DLP 與獨立資料共用同號，讀完才換下一號，連讀 12、13、14，恢復後 15 關檔。須保留上一片 ACK 去重、測試資料與回覆碰巧相同、錯誤解除及回繞。實機 EndOfSync 的 01 與一般推進不同，不能由單一樣本推定所有端點都要求重設。
- **NET。** net.rs:121–196 已拒絕錯號、零長及過長框，略過空 tickle，部分讀取共用期限，出錯停用連線。66559 是單框上限。後續資料應以原請求編號逐框驗證，用剩餘計數限制配置。比較 C 端時分開看框上編號及下一命令編號。正常 `09 → 4a → 8b → 8d` 分別前進 65、65、2，包含 DLP 與每個完整資料框，跳過保留編號。EndOfSync 觀測 ff。尚未證明其他序列同樣可用。
- **DLP 與錯誤。** dlp.rs:194–219、371、818–893 的閉包僅回傳一份回覆。建議在同一工作階段保留讀取交易至資料結束，先驗證命令、狀態、唯一四位元組計數，再按實收量推進。非空剩餘量要求 `0 < 計數 ≤ 請求 ≤ 剩餘`，只接受資料合計等於計數，合法短讀仍要讀足已知檔長。空檔略過讀取。從發送到最後資料共用一個絕對期限。禁止以逾時充當 EOF。錯號、框長矛盾、截斷或失去同步時棄用連線，僅在邊界確定時關檔及結束。共享 Exchange 的 Bluetooth、USB 與共用 NetSession 的 USB 均須保護既有 RAM 路徑。
- **列舉。** C 版 pilot-xfer.c:1995 按標籤或 card 加槽號匹配，另有單卡回退。m130 應明確解析唯一的 card1，避免誤選。pi-dlp.h 與 dlp.c:4472 指定游標自 0 至 ffffffff。先處理終頁所有項目再停止，拒絕無進展或重複游標。原版上限 64 與 Sony 首批 1188 不同，不能以 64 判斷終點。0x44 唯讀旗標 0x02，0x5c 檔長，0x47 讀取，0x45 關檔。未驗證 Rust VFS、跨頁成功或完整矩陣。下一步核實兩台候選連線條件及關卡。

### Phase 04　平台與關卡

2026-12-20，增量前 `1954942`。六格及原計畫維持不變。

- **m130 Linux。** 已有 PilotLinkM1 經 COM8 的連線、卡片及取檔參考，保留列舉例外及僅限 sample.bin 的修正副本。Windows 重用同一機型、OS、RS-232 及卡內容的參考，不重做原版取檔。Rust 發行版兩格仍待後續驗證。若需要判定實機真正短讀，可在另獲確認後只對合成 sample.bin 比較尾段請求 1 與 2，記錄回報、PADP 總量、資料、ACK、關檔及復原。此次未對收藏機送出超過剩餘量的請求。
- **m130 Windows。** 舊 m515-rx-s5jeqrzk 僅有被動 WakeUp（146 bytes）。本次 AX99100 COM8 狀態 OK，不能證實接線。缺 Windows 原生雙向 CMP、DLP 回覆及結束。範例 serial_handshake 預設上限 115200 且直接關埠，CLI list 會列 RAM，均未用於實機。上述本機 Rust 副本另附僅供診斷的測試，只允許依序 ReadSysInfo、OpenConduit、EndOfSync，不列資料庫。以保存的三筆回覆執行 `cargo test --offline --locked --manifest-path <副本>/Cargo.toml --lib phase04_windows_offline -- --nocapture` 通過，windows-offline.log 記錄 ROM 04123000、DLP 1.2。實機測試預設忽略。確認原底座接線及掌機就緒後，重核 COM8，再由主機執行同命令改用 `phase04_windows_device -- --ignored --nocapture`，上限 9600，等待 180 秒。確認開埠後才請使用者按一次。尚未取得實機結果。
- **PEG-SJ30 候選。** [Sony 日本規格](https://www.sony.jp/products/Consumer/PEG/PEG-SJ30/spec.html)列出日版 Palm OS 4.1、USB HotSync 線、紅外線與 Memory Stick。[Sony 相容表](https://www.sony.com/electronics/support/articles/S1F0014)可供選擇專用傳統 Memory Stick。未確認手邊機型、系統、卡片、接線及實際 HotSync VID/PID。Windows 目前未見相符的 Sony 裝置，歷史 USB 登錄亦無 C 表列出的 CLIÉ ID。C libpisock/usb.c:656 將 054c:0066 列為 T、SJ 等系列，不能當成這台的實測值。Rust usb.rs:35 僅匹配 Sony 054c:0144，之後依握手走 PADP 或 NET。若實際為 0066，現況會被擋在選擇裝置。先確認機身及配件，再以被動識別核對，不能直接套用其他機型設定。兩平台連線、驅動與 WSL 存取均 `UNVERIFIED`，不更動驅動、不指定第三列。
- **Tungsten C。** 兩格因 AP 限制暫停。不改網路、不重測，不以模擬器抵扣。依原關卡，Windows 原生 m130、第三台及 Tungsten C 的必要證據未齊，且實機短讀仍有缺口。留在 Phase 04。
- **待核准方案。** 優先保留原關卡，補可取得的原生連線及候選識別證據。若硬體長期受阻，可另案只調整進入 Phase 05 的時點，以 m130 兩平台連線、既有核准基準、Serial 合成對照與 T615C 正常及短讀追蹤為先決條件，限既有 Serial、NetSync。設備端短讀、其他實機基準及第三台選定仍列為進入 Phase 06 前的阻礙。正式六格、模擬器回歸與驗收條件不變。代價是後續硬體可能要求重做分段與交易處理。尚未採用此方案，亦未核准架構或矩陣變更。

### Phase 04　m130 Windows 原生連線

2026-12-20，增量前 `a4d1266`。使用者確認 DB9 底座仍接原埠，m130 就緒於 Local → Direct Serial。主機重核 AX99100 COM8 狀態 OK，未見競用同步或轉送程序。依上節執行 `cargo test --offline --locked --manifest-path target/m7-vfs/offline-p04-qKHTHtzM/rust-od8fgado/Cargo.toml --lib phase04_windows_device -- --ignored --nocapture`，本機同副本 windows-real-1.log。Windows GNU 原生開埠等待後使用者按一次 HotSync。

**連線 PASS。** 退出 0，1/1，20.33 秒（含等待）。CMP 9600，ReadSysInfo 回 ROM 04123000、DLP 1.2，OpenConduit、EndOfSync 成功，已關埠。使用者確認掌機顯示同步完成。未經 WSL 轉送，未列舉 RAM 或存取卡片。兩平台獨立連線已證實。Windows 依核准計畫引用 PilotLinkM1 同條件卡片基準及原有例外。仍缺實機短讀行為、Tungsten C、第三台及後續 Rust VFS 驗證。下一步僅確認 PEG-SJ30 候選條件，六格仍為 `UNVERIFIED`。

### Phase 04　PEG-SJ30 候選實機被動識別

2026-12-20，增量前 `3f3e35c`。使用者依背面標示及系統畫面確認 Sony CLIÉ PEG-SJ30／Palm OS 4.1，有 USB 同步配件。現有 Memory Stick 含私人內容或規格未明，未插入、未讀寫。僅被動監看 Windows PnP，未啟動同步服務、安裝驅動或轉接至 WSL。

- 待機未見 Sony。第一次 Local HotSync 於 12:36:47 出現 `USB\DEVICE_DESCRIPTOR_FAILURE`，狀態碼 43，同步自行結束後消失。為確認是否只受原主機埠影響，僅換同一條線的電腦端至另一個直連 USB 埠。12:38:37 再次同步，同樣失敗，依停止條件不再重試。
- `Get-CimInstance Win32_PnPEntity` 與 `Get-WinEvent` 查 Microsoft-Windows-Kernel-PnP/Configuration，兩次事件 411 均為 Problem 0x2b。摘要保留於 `target/m7-vfs/offline-p04-qKHTHtzM/sj30-pnp.txt`。0000:0002 是失敗裝置標記，不能用作 Sony VID/PID。尚未進入 Rust 裝置匹配、CMP 或 DLP，無法區分線材、接頭、裝置端或主機相容性。
- **候選受阻。** 若有確認可傳資料的另一條相容線或底座，可維持相同埠再做單變因識別。取得真實 ID 後再比對 Rust、原版及兩平台存取方式。另須可專用的相容空卡。尚未選定第三台，兩格保留 `UNVERIFIED`，與 Tungsten C 兩格均未豁免。

### Phase 04　SJ30 USB 調查交接

2026-12-20，交接編輯前 `codex/m7-vfs` 本機及 origin 均為 `5cd5be2`，僅更新本檔。已複核上節本機摘要，兩筆事件 411 的紀錄編號為 9589、9592。監看已結束，未取得 Sony VID/PID，無證據可判定缺少驅動。未安裝或更換驅動，未變更 USB 分享設定。

- **先查識別失敗。** 沿用上節兩埠對照。先查現有 PnP、SetupAPI 紀錄及官方資料。若有新的單變因對照，再安排無卡被動識別。記錄 HotSync 期間真實 VID/PID、介面、狀態碼和目前繫結的驅動，省略序號。若仍只有描述元錯誤，停止驅動繫結，列出可區分原因的下一個檢查。
- **再評估驅動。** 分開核對 Sony／Palm Desktop 同步、原版 pilot-link 與 Rust nusb 所需的介面及驅動。以實測 ID 比對 C 裝置表與 `src/protocol/usb.rs`。提出適用版本、可信來源、簽章、影響、回復及驗證方法，待使用者確認後才變更主機。保留 Windows 與 PilotLinkM1 各自的證據缺口。
- **交回條件。** 回報已確認的識別結果、仍受阻的層級與下一步。即使能辨識 USB，也須另證明兩平台連線、取得專用測試卡並確認第三台方案。此調查不變更矩陣、架構、驗收或 Phase 05 門檻。私人卡、資料庫及原始裝置紀錄不納入提交。

### Phase 04　m130 實機短讀對照

2026-12-20，增量前 `559df66`，沿用分支及四項未追蹤內容，僅提交本檔。使用者授權一次，確認原底座、SanDisk 16 MB 測試卡和 Local → Direct Serial。重核 AX99100 COM8、轉送程序及既有 `check-m130.py` 基準通過。m130／4.1.2，PilotLinkM1，9600 baud。本機 `target/m7-vfs/m130-serial-jjs8ig01/real-short-0iu0jfvu/` 保留 trace、times、result.log、exit 及輸出檔。

- 沿用 diagnostic.py 轉送，在記憶體加單調時間戳及獨立目錄，執行 `LD_LIBRARY_PATH=/tmp/m130-padp-jZscHg/source/libpisock/.libs PILOTRATE=9600 /tmp/tmp.4ycispOKxJ/short -p serial:/dev/pts/1 -D /card1/PALM -f sample.bin`。ldd 確認隔離函式庫摘要開頭 4da90d13。short.c 與基準來源差異僅尾段請求加 1。
- **取檔失敗。** 相對 diag-rmh41ndy 尾段請求、回報、實收均 1，本次前兩段各 65536 bytes 正確。0x14 請求 2，收到請求 ACK、成功回覆 `c7 01 00 00 20 04 00 00 00 01`，主機 ACK 回覆長度 10。其後未見任何掌機框，故資料實收 0，PADP 資料總長未知。與 short-3pvyswh3 合成重播多收到 1 byte 資料的情況不同。
- 由主機轉送時間戳計，ACK 後 32.032 秒首送 0x15，18.020 秒內共送 10 次 VFSFileClose，均無 ACK 或回覆，未送 EndOfSync。沿用 check-m130.py 解析，與基準同樣略過 CMP 前一筆 type 3 CRC 異常。掌機方向 141 個 PADP DATA 均有匹配 ACK，主機方向 23 個僅前 13 個獲確認。退出 0，封包重組及主機檔案均逐位元組符合基準前 131072 bytes，缺尾端 0x00。
- 主機已關埠。掌機畫面及復原狀態待確認。 僅能確認主機觀測到的缺框，無法判定原因。未再次連線或複核卡內容，不替換完整基準。維持 Phase 04，六格仍為 `UNVERIFIED`。

### Phase 04　SJ30 Windows USB 識別與驅動

2026-12-20 增量前 `60e5e12`，保留四項未追蹤內容，只提交本檔。使用者告知另一工作階段已修復驅動。沿用其接線與設定，無卡，未變更驅動或 Rust。

- **列舉 PASS。** sj30-pnp.txt 與 Kernel-PnP 9589、9592 對應描述元失敗，依 [Microsoft 列舉說明](https://learn.microsoft.com/windows-hardware/drivers/usbcon/case-study--troubleshooting-an-unknown-usb-device-by-using-etw-and-netmon) 當時尚無可匹配 Sony 功能驅動的 ID。AMD、ASMedia 控制器現況 OK。9593、9594 在 12:47:48 已見 054c:0066，早於 SetupAPI 12:56:50 的 DiInstallDevice。無法歸因於後來的 WinUSB 繫結。線材、接觸、供電、控制器時序及裝置端暫態均未排除，不重試舊埠。
- **WinUSB PASS。** 本機 `target/m7-vfs/sj30-p4mqalci/`，檢查未見競用同步程序後 `py -u probe.py wait` 等待 180 秒，使用者按一次。probe1.log 13:03:00，WinUsb_Initialize、GetDescriptor 成功，CIM OK、Problem 0、WINUSB。Device 18 bytes，USB 1.00，054c:0066，bcdDevice 1.00，裝置類別 00，EP0 16，無序號索引。Configuration 46 bytes，值 1，c0，自供電，宣告匯流排 2 mA。唯一介面 0 alt 0，ff/00/00，bulk IN/OUT 81/01 各 16 bytes、82/02 各 64 bytes。未傳送 DLP。
- [Sony 規格](https://www.sony.jp/products/Consumer/PEG/PEG-SJ30/spec.html)列 USB HotSync 線、98 SE/Me/2000/XP，原廠專用 x64 INF 及簽章未證實。本機兩份 PalmUSBD 6.0.2.0 INF 列 0066，CAT 為 Microsoft Windows Hardware Compatibility Publisher Valid，未見同目錄 SYS。Aceeca oem10.inf 6.0.1.0 Sony NTamd64 明列 0066，CAT、SYS 為 Aceeca International Valid。簽章不保證本機可載入或與傳統同步相容。均未試用。
- **保留現況。** 登錄指向 oem210.inf（RKPalmUSB 1.0.0.0 NTamd64），與[上游 INF](https://github.com/ronenkr/RKPalmUSB/blob/main/driver/PalmWinUSB.inf)同樣僅列 0830 的五個 PID，無 054c，不能假設換埠會自動匹配。Get-AuthenticodeSignature 顯示 winusb.sys 為 Microsoft Windows Valid，PalmWinUSB.cat 為本機信任的 RKPalmUSB Dev Valid，非 Microsoft 發行，CAT SHA-256 `BED4BA7A450811287AB83AE829AE9DA7583FF50C1E1AE80A26F32C1FBA6DC2E0`，未取得獨立發行摘要。[Zadig](https://zadig.akeo.ie/) 可裝 WinUSB、libusbK、libusb-win32，後兩者無 nusb 相容證據。
- 若失效再請核准。先記錄實例與原 INF、匯出第三方套件，僅考慮精確匹配、有可信簽章及可核摘要的 x64 INF 配 [Windows 內建 WinUSB](https://learn.microsoft.com/windows-hardware/drivers/usbcon/automatic-installation-of-winusb)。裝置管理員只對該實例更新，無相符套件即停。重查服務、問題碼及描述元。舊 HotSync 可能失去介面，回復時另經核准只對該實例回復驅動或選回原套件，不全域刪除共用 INF。
- PilotLinkM1 原版 usb.c:656 匹配且無 Sony 特殊旗標，但 .libs 為 linuxusb.o，ldd 無 libusb，WSL 核心啟用 VHCI、未啟用 [visor](https://github.com/torvalds/linux/blob/master/drivers/usb/serial/visor.h)，亦無 lsusb。須另驗 libusb 建置與 usbfs 權限。未做 [usbipd 分享或轉接](https://learn.microsoft.com/windows/wsl/connect-usb)。Graphify 本機圖譜與 usb.rs 確認兩平台 Rust 均會在 profile 排除 0066。下一步查連線資訊與首個入站訊框。第三機及專用卡待確認，六格 UNVERIFIED，維持 Phase 04。

### Phase 04　SJ30 擴充連線資訊

2026-12-20 增量前 `5eb3a70`。同一接線與驅動，使用者再按一次，13:05:09 本機同目錄 `py -u init.py wait`、init1.log。描述元一致，usbipd 5.3.0 列出 054c:0066 Not shared。以 WinUSB 模擬 usb.rs Standard 的第一項控制讀取（c2/04，value、index 0，20 bytes）即 WinError 31，未到 01、bulk 或 DLP。此錯誤不足以判定 STALL。原版 usb.c 的 0066 預設亦走 generic 04，失敗會返回，無自動改用 03。linuxusb.c:90 直接開 tty，現有建置缺可用 visor，另可評估隔離建置 --enable-libusb。下一次只改用 pi-usb.h 的 Visor 03 六位元組格式，無唯一 HotSync 即停止。六格 UNVERIFIED。

### Phase 04　SJ30 舊式連線查詢

2026-12-20 增量前 `1f0d83d`。13:05:51 `py -u visor.py wait`、visor1.log。上輪裝置仍在，未另按。c2/03 收 02 00 00 01 02 02，唯一 HotSync 為埠 2（82/02），c2/01 收 01 00，82 首讀 6 bytes 符合 NET 標頭，宣告 22 bytes。無 bulk OUT。與 04 相隔約 42 秒且先前已查過 04，不能排除時序及前次請求影響。下一步新一輪列舉直接查 03 並讀完首框。六格 UNVERIFIED。

### Phase 04　SJ30 新連線 NET 喚醒

2026-12-20 增量前 `6294d9b`。確認無競用程序、present 0，`py -u wake.py wait` 開始等待後使用者按一次。13:06:42 本機同目錄 wake1.log **PASS**。描述元相同。直接 c2/03 六位元組與 c2/01 兩位元組均與上次相同。bulk 82 分兩次收到 6 + 22 bytes，長度、NET 標頭與 90 01 前綴通過斷言。無須先查 04 或等 42 秒。未送 bulk OUT，掌機可自行逾時。04 的失敗原因未證實。

- **Rust 建議，未實作。** 只對 054c:0066 增加匹配及 Visor 03 初始化，驗證表長、筆數、唯一功能 02 及對應 bulk 端點後查 01。保留 0144 和 TX 行為。不宜只套 Standard。usb.rs 的 Pipe::fill 與 UsbSession::handshake 可望重組並分派 NET，尚無更動上層的實證需要。直接 WinUSB 探測不等同 nusb、完整 NET 雙向交握或 DLP 通過。
- **下一步待核准。** usbipd 目前未分享。僅在核准後重核即時 BUSID、唯一 054c:0066、無競用，單獨 bind、attach 至 PilotLinkM1，限讀 sysfs 描述元與 usbfs 存取檢查，結束 detach、unbind，複核 Windows 回復及分享狀態。分享會持續至取消，轉接期間 Windows 無法使用。不同步、不碰資料庫或卡。尚缺兩平台完整傳輸、專用相容空卡及第三機確認，六格 UNVERIFIED，Phase 05、06 未開始。僅文件與本機探測，未跑 Cargo 或里程碑驗收。

### Phase 04　SJ30 首次 WSL2 轉接與回復

2026-12-20，增量前 `f9bb82f`，使用者核准一次分享、轉接、唯讀檢查及解除。保留四項未追蹤內容，僅提交本檔。本機 `target/m7-vfs/sj30-p4mqalci/` 的 transfer.ps1、check.py、transfer.log 及唯讀匯出 result.txt。Linux 預檢 uid 0、無目標及競用程序，比對程式的 64 bytes 預期值已與 wake1.log 核對。

- **轉接 FAILED。** 13:09:47 等待，使用者按一次。13:10:21 唯一 054c:0066、WINUSB OK、9-1，usbipd bind --busid 9-1 成功，usbipd attach --wsl PilotLinkM1 --busid 9-1 非零退出。未保存 stderr 或確切退出碼，未取得 Linux 描述元、介面或 usbfs 權限，均 UNVERIFIED。
- **回復 PASS。** 無附加客戶端，依該筆分享 GUID 執行 unbind 退出 0。13:10:23 已無分享，13:10:25 Windows OK WINUSB。另以 usbipd list 確認 Not shared，CIM 確認 Problem 0，WSL sysfs 只見根集線器。無變更功能驅動、同步或資料存取。
- **僅主機端對照。** 事後 PilotLinkM1 為 Stopped。重跑預檢後以 wsl --list --running --quiet 觀察，0 秒運行、16 及 34 秒均停止。僅加 wsl -d PilotLinkM1 -- sleep 40 時第 34 秒仍運行，程序自然退出 0。原轉接距預檢約 34 秒，發行版閒置退出為可驗假設，缺原失敗當下狀態與 stderr，根因未定。
- 一次授權已用完。若另獲批准，維持相同接線及流程，只增加有期限的 WSL 保活，轉接前核對運行狀態，保存 stdout、stderr 及退出碼。一次即停，按實際狀態 detach、unbind 並複核。維持 Phase 04 及六格 UNVERIFIED，未改 Rust 或進行 Cargo 與驗收。

### Phase 04　SJ30 保持 WSL2 運行後轉接成功

2026-12-20，增量前 `98db15c`。使用者核准再一次，僅更新本檔，四項未追蹤內容保留。首次 UAC 取消時程序未啟動、紀錄為空，無分享。使用者就緒後啟動本機 `target/m7-vfs/sj30-p4mqalci/transfer2.ps1`，沿用 check.py，結果見 transfer2.log。維持原接線及無卡條件，增加 `wsl -d PilotLinkM1 -- sleep 240` 保活及轉接診斷。

- **轉接 PASS。** 13:18:22 主機就緒後按一次。13:18:52 唯一 054c:0066，9-1、WINUSB OK，bind 退出 0，確認 PilotLinkM1 及保活程序運行。13:18:54 `usbipd attach --wsl PilotLinkM1 --busid 9-1` 退出 0，stdout 空，stderr 僅資訊。usbipd 提醒轉接期間所有 WSL2 發行版均可見，實測限 PilotLinkM1。結果支持前次等待期間閒置退出的假設，無法追認前次確切失敗原因。
- **Linux 描述元 PASS。** 13:18:55 sysfs 與 usbfs 唯讀各取得 64 bytes，Device 18 與 Configuration 46 逐位元組符合 Windows wake1.log。介面 0 未繫結核心驅動，usbfs 0664，uid 0 讀取成功，os.access 回報可寫，未寫入。尚未驗證一般使用者、claim、控制傳輸、bulk、原版或 nusb。
- **回復 PASS。** detach、unbind 各退出 0。13:18:58 回到 WINUSB OK，CIM Problem 0、usbipd list Not shared。另核對 state 無分享或附加，Linux 再跑 check.py pre 確認已無目標。無同步、資料庫或卡片操作，未更換功能驅動。
- 下次若另獲轉接授權，可先在 Linux 核對 03、01 與 82 首框，區分 USB 可見性和 HotSync 傳輸。未修改 Rust、執行 Cargo 或驗收。兩平台完整交握、DLP、專用卡與第三機仍待確認。六格 UNVERIFIED，維持 Phase 04。

### Phase 04　SJ30 Linux 入站離線自測（2026-12-20）

增量前本機與遠端 `codex/m7-vfs` 均為 `c7f7694`，保留四項未追蹤內容。僅更新本檔。新診斷與紀錄在本機 `target/m7-vfs/sj30-in-zoets8bo/`。未執行舊腳本或實機轉接。假設維持接線、無卡與查詢順序，換用 Linux usbfs 仍能取得埠 2 與完整 NET 首框。

- **離線 PASS。** 新程式的 64 bytes 身分比對值與 wake1.log 一致。PilotLinkM1 x86_64 以系統標頭和 cc 斷言核對四個 ioctl 編號與資料指標偏移（abi.log）。`python3 -I - test` 以 inbound.py 為 stdin，14 例通過（linux-test.log）。涵蓋不同交易 ID、合併與分段、短查詢、重複埠、錯框、空讀、逾時及消失後釋放。Windows 舊紀錄只保存標頭和總長，內容開頭由 wake.py 斷言核對，不能宣稱全框逐位元組一致。
- **主機 PASS。** `python -I dry.py` 模擬 11 例（host-test.log），涵蓋 bind、attach 及讀取失敗後清理、拒絕錯誤分享與回復失敗回報。預檢先發現 WSL shell 展開變數，再發現程序比對誤中 init(PilotLinkM…)。改用 --exec 及程序名前綴後 `python -I host.py preflight` 退出 0（preflight.log、preflight2.log、preflight3.log）。實測前仍須重查競用、身分與分享狀態。
- **相容性。** 原版來源仍在，usb.c 的 0066 無專用旗標，generic 先查 04。現有 linuxusb.o、libpisock.so 無 libusb 相依、核心未啟用 visor。Graphify 及 usb.rs 複核 Sony 只有 0144，initialize 先查 04。可另評估 0066 專用 03 路徑與既有 NET 解析，保留 0144 及 TX 行為。
- **實機 UNVERIFIED。** 待使用者明確核准後才可 UAC 執行 `python -I host.py once`。保活 300 秒，READY 後等 180 秒，每次 USB 讀取限 5 秒，首框或任何異常即停，核對清理與回復。未改正式程式、未跑 Cargo。雙向交握、DLP、VFS 與第三機選定均未進行。
- **範圍複核。** git diff --check 通過。harness-validator retrospective --strict 退出 1，四項既有未追蹤內容均報 OUTSIDE_APPROVAL，進行中的紀錄無可辨識完工宣告。人工核對追蹤差異僅本檔，保留原狀，未通過完工關卡。

### Phase 04　SJ30 Linux 控制查詢成功、首筆 Bulk IN 逾時（2026-12-20）

增量前 `d192a50`。使用者明確核准一次 Linux 入站及清理。僅更新本檔，保留四項未追蹤內容。證據在本機 `target/m7-vfs/sj30-in-zoets8bo/`，含 authorized-pre.log、host.py、inbound.py、live.log、live.err、keep.out、keep.err 及 kernel-window.log。第一次 UAC 啟動 `python -I host.py once`。一般權限無法直接讀取提升權限建立的紀錄，依程序持續輪詢確認等待，事後由 READY 時間核實。另一次 UAC 只執行 export.py，將四份紀錄複製為 saved-* 並逐位元組核對，退出 0。未重跑實機。

- **連線與控制 PASS。** 主機與 WSL 競用預檢通過，保活 300 秒。21:53:46 READY，使用者按一次。21:54:39 確認唯一未分享的 054c:0066、9-1，WINUSB OK、Problem 0。bind、attach 各退出 0。PilotLinkM1 的 sysfs、usbfs 各 64 bytes 與 Windows 一致，介面 0 alt 0 無核心驅動，claim 成功。兩次 0xc2 查詢的 value/index 均為 0。03 回覆 6 bytes，唯一 HotSync 為埠 2，01 回覆 2 bytes。兩者均與 Windows 逐位元組一致。
- **入站 FAILED（1/1）。** Windows 同順序以 64 bytes 緩衝讀得 6＋22 bytes。Linux 21:54:43.648 首次讀 0x82，緩衝 64 bytes、逾時設定 5000 ms，usbfs 回報 Errno 110，沒有資料交給解析器。至 release 約 5052 ms（含錯誤收尾）。未進行第二次讀取，無從判定標頭、分段或交易 ID。Linux 與主機診斷均記錄退出 1。核心同次紀錄先見 unlink、URB -104，後見連線關閉與裝置移除。此順序與取消請求相容，不能判定掌機未送、轉接遺失或逾時根因。各時鐘不作跨來源毫秒級對時。
- **回復 PASS。** 21:54:48 已 release，檔案由 with 關閉，Linux 子程序已退出。detach、依本次 GUID unbind 各退出 0。21:54:51 recovery PASS。另查 usbipd state 無分享或附加，list 顯示 Not shared，Linux sysfs 目標數 0，Windows CIM 確認 WINUSB OK、Problem 0。沒有送 bulk OUT、DLP 或存取資料庫與卡片。
- **下一步待另核准。** 暫不進行雙向交握。從 Windows 首次偵測到 Linux 首讀約 4 秒，Windows 舊腳本未量測此延遲。可先離線準備 Windows 原生延遲對照，只將偵測至 03 的時間調至約 4 秒，維持 03、01、82、5 秒上限及一次即停。若仍收到首框，延遲本身不足以解釋本次差異。若同樣逾時則支持時序假設，仍不能單憑一次確定根因。未核准前不執行。原版與 Rust 相容性限制見前節，均未實測，未修改正式程式或執行 Cargo。SJ30 仍為候選，六格 UNVERIFIED，維持 Phase 04。
- **文件檢查。** git diff --check 通過。harness-validator retrospective --strict 退出 1，仍列四項既有未追蹤內容超出核准路徑及無完工宣告。人工複核僅本檔有追蹤差異，未宣告完工。

### Phase 04　SJ30 Windows 原生延遲約 4 秒仍收到首框（2026-12-20）

增量前 `a68d417`，保留四項既有未追蹤內容，僅更新本檔。使用者核准一次 Windows 原生延遲對照，測試偵測至 03 的約 4 秒等待是否足以在 WinUSB 重現 Linux 逾時。本機 `target/m7-vfs/sj30-delay-iwflrjnx/` 留存 delay.py、test.py、self.log、self2.log、live.log、live.err 及 result.txt。未重跑舊腳本。

- **離線 PASS。** 首次模擬的 CloseHandle 測試替身方法簽名錯誤，修正替身後 `python -I test.py` 四例通過。涵蓋合併、6＋22、跨標頭分段及逾時釋放。
- **實機 PASS（1/1）。** `python -I -u delay.py once` 預檢無競用，22:00:51 READY，使用者按一次。22:01:07.597 偵測唯一 054c:0066，核對 WinUSB、Problem 0、未分享及 64 bytes 描述元。以單調時鐘量測，偵測後 4002.560 ms 開始 03，4009.522 ms 開始 01，均為 0xc2、value/index 0，回覆與 Windows 及 Linux 先前結果相同，唯一 HotSync 埠 2。
- **NET PASS。** 4015.302 ms、4021.424 ms 開始兩次 0x82 讀取，每次緩衝 64 bytes、上限 5000 ms。先收 6 bytes 標頭（類型 01、交易 ID 255、宣告 22），再收 22 bytes、開頭符合 90 01，共 28 bytes。分段及可核對欄位與原生即時案例一致。22:01:11 WinUsb_Free 及 CloseHandle 成功，退出 0，stderr 空。事後 state 無分享或附加。無 UAC、bind、attach、bulk OUT、DLP 或資料庫操作。
- **判讀。** Windows 開啟 WinUSB 並核對描述元後等待，Linux 則在約 4 秒內經過分享、轉接及重新列舉。偵測起點也分別為裝置介面與 usbipd state。這段延遲在 Windows 未重現逾時，仍無法排除轉接期間的裝置狀態變化或其他時序差異，不能判定 USB/IP 遺失封包。建議先離線盤點現有主機追蹤能力，評估能否限定 SJ30 並區分 82 請求提交、完成或取消。另獲核准前不做任何實機重測。維持 Phase 04，SJ30 仍為候選，雙向交握、原版及 Rust 均未驗證，未改正式程式或執行 Cargo。
- **範圍檢查。** git diff --check 通過。harness-validator retrospective --strict 退出 1，四項既有未追蹤內容仍觸發 OUTSIDE_APPROVAL，無完工宣告。追蹤差異僅本檔，未通過完工關卡。

### Phase 04　SJ30 Bulk IN 追蹤能力離線盤點（2026-12-20）

增量前 `bddd4b5`，只更新本檔，保留四項既有未追蹤內容。本機 `target/m7-vfs/sj30-trace-somrimaw/` 記錄命令、時間、輸出及退出碼。只讀本機配置、事件範本、既有紀錄及核心型別。未啟動追蹤、掛載檔案系統、載入探針、停止服務、安裝套件或轉接。先前 5 秒逾時後的 unlink、-104 無法單獨證明是 82 的同一筆請求。

| 層次 | 現有證據 | 能否只收 SJ30 並判別事件 |
|---|---|---|
| Windows ETW | logman、tracerpt、wevtutil、WPR 可用。Get-WinEvent 及 wevtutil gp 核對 UCX 6/16 的端點位址與 PipeHandle、26 Start、27 Stop 的 IRP/URB、長度與狀態。USBHUB3 具身分欄位。見 win、templates、UCX、USBHUB3、USBPORT 各 log。 | 可評估以 HeadersBusTrace 配合裝置與端點事件事後關聯。未證實可在收集前依 VID/PID 和端點限定，亦未證實目標經過該提供者。Stop 的取消狀態與獨立取消請求有別。USBPORT 102 CANCEL 不能直接套用至 UCX。暫不做全機擷取。 |
| usbipd-win 5.3.0 | attach --help 僅提供裝置選擇等選項。server --help 列出獨立伺服器 Trace 等級，目前服務正在執行。上次實測時段的 Application 僅見 ConnectedClient 1/2 取得與釋放。見 attach、server、modules 各 log。 | BUSID 選擇轉接目標，不能據此推定日誌只含該裝置。未驗證 Trace 有每筆 SUBMIT、回覆及 UNLINK。PktMon 的 IP/連接埠篩選也不能直接限定 82。未切換服務。 |
| PilotLinkM1 | 5.15.153.1-microsoft-standard-WSL2，USB_MON、USBIP_DEBUG 未啟用，無 usbmon 節點。tracefs 可用但未掛載。KPROBE_EVENTS 啟用。見 linux、tracefs、config、scope、completion、devio、btf-fields、btf-completion 各 log。 | 已從 kallsyms 及 BTF 核對下列函式與 URB 型別。可設計記錄前過濾，實際掛接、欄位取值、篩選效果與完整性均 UNVERIFIED。掛接點屬共用核心，其他裝置呼叫也可能經過探針。 |

初查 linux.log 使用 sh 的大括號路徑失敗，已由 tracefs.log 及 config.log 分別查實目錄及掛載狀態。logman 的說明命令退出 1，僅參考其使用文字，提供者與事件欄位另由查詢確認。

**建議方案，尚未核准。** 先經授權在無 SJ30、無轉接時預檢。僅在私有掛載命名空間暫掛 tracefs，使用獨立追蹤實例與唯一探針群組。先核對核心版本、BTF、可掛接性及停用狀態下的事件格式與過濾式讀回。以合成欄位測試錯誤裝置、端點與取消後完成，不據此宣稱核心實測成功。核對既有追蹤未變、撤除本次探針與實例並卸載。若不能隔離記錄、需變更安全設定或清理不可確認，即停。

**下一次單變因實機提案。** 若另獲一次授權，唯一變因是增加 WSL 核心事件觀察。沿用成功轉接的保活、無卡接線、即時 BUSID、180 秒等待、相同 usbfs 同步讀取、03、01、82、64 bytes 緩衝與 5 秒上限，無額外等待。預先準備停用的探針，核對唯一裝置後依實際 Linux busnum、devnum、054c:0066、bulk、端點 82 設定每個事件的記錄過濾，讀回無誤才啟用。記錄偵測至首讀耗時與追蹤遺失計數，只留時間、請求關聯碼、長度與狀態等中繼資料。不得讀取傳輸緩衝。若無法限縮、異常或逾時即停，不重試，不送 OUT。所有出口停用並清除本次追蹤、釋放介面與控制代碼、detach、依 GUID unbind 並確認 Windows 及 Linux 回復。

- 同一 URB 進入 vhci_urb_enqueue 表示曾嘗試提交到虛擬控制器。usb_hcd_unlink_urb 或 vhci_urb_dequeue 表示請求取消。usbfs_blocking_completion 的 status 和 actual_length 判別成功、有錯或取消後完成。以 URB 關聯碼及時間順序區分重用，取消與完成可能先後出現。不可只依程序 PID 過濾。
- 假設 Linux 已提交，直到 5 秒才取消。若同筆先入列再取消、最終回報取消且無有效長度，支持此路徑。若先有成功完成及正長度，對照 usbfs 回傳。缺事件或有遺失時維持 UNVERIFIED。即使觀察到入列也不能證明 Windows 已收到或掌機已回覆。
- 未修改正式程式，未執行 Cargo 或實機測試。SJ30 仍為候選，維持 Phase 04，六格 UNVERIFIED。
- **文件核對。** git diff --check 通過。harness-validator retrospective --strict 退出 1，仍為四項既有未追蹤內容 OUTSIDE_APPROVAL 及無完工宣告。人工核對僅本檔有追蹤差異，未通過完工關卡。

### Phase 04　SJ30 無裝置 tracefs 預檢受阻，回復成功（2026-12-20）

增量前 `7be47a4`。使用者核准一次無裝置預檢及回復，未授權實機。本機 `target/m7-vfs/sj30-pre-uwpi86r9/` 留存 pre.py、環境、命令、時間、stdout、stderr 與退出碼。四項既有未追蹤內容保留，僅提交本檔。

- **離線 PASS。** usb-state.log 無 SJ30 或附加，before.log、check-env.log 只見根集線器。btf.log 核心函式及欄位與上次一致。`python3 -I -u - test` 以 pre.py 為 stdin，synthetic.log 退出 0。以合成 bus 1、dev 3、054c:0066、82、屬性 2 測試程式端條件，1 例符合、7 例排除。另核對交錯請求、取消後完成、識別碼重用與未完成。未經核心套用。
- **預檢 FAILED，1/1。** preflight.log 記錄 `unshare --mount --propagation private` 內執行 pre.py。命名空間與父程序不同，tracefs 暫掛成功。初始無自訂 kprobe、無實例、current_tracer nop、tracing_on 1、無啟用事件。新實例 tracing_on 已讀回 0。首筆 vhci_urb_enqueue 定義在第 74 行呼叫 write，第 23 行 Path.open('a') 回報 Errno 22，未到第 24 行寫入。退出 1。未建立任何探針，四項事件格式、過濾式核心讀回與執行期行為均 UNVERIFIED，不能據此判定核心拒絕探針語法。
- **清理 PASS。** 未啟用事件。確認無本次定義，移除本次實例，原探針清單、實例、tracer、tracing_on 及 set_event 與基準一致。卸載成功。after.log 複核父命名空間沒有 tracefs/debugfs 掛載，仍僅見根集線器。未轉接、安裝套件、改正式程式或執行 Cargo。
- **下一個單變因。** offline-open.log 僅用暫存檔與模擬錯誤，確認 Python 附加模式帶 O_CREAT、O_APPEND。改用 os.open 只指定 O_WRONLY，單次 os.write 核對完整長度並關閉，成功、短寫及開啟失敗停止測試通過。未證實旗標或附加模式的定位動作是 EINVAL 根因。若另獲一次無裝置授權，只替換 kprobe_events 的開啟與寫入方式，不加 O_TRUNC、不變更定義、預期欄位或條件，分別記錄 open、write、close。若同樣在 open 失敗即停止，若進入 write 則可區分開啟問題與定義解析。所有出口核對回復。
- **後續實機提案仍待另核准。** 先確認四項定義、欄位、過濾讀回及清理，再依前節僅增加 WSL 核心觀察。以即時 bus/dev 代替合成值，03、01、82 及 5 秒上限不變，關聯提交、取消與最終完成。若無法限縮記錄或有遺失，停止並標示 UNVERIFIED。維持 Phase 04。
- **文件檢查。** git diff --check 通過。harness-validator retrospective --strict 退出 1，四項既有未追蹤內容 OUTSIDE_APPROVAL，無完工宣告。僅本檔有追蹤差異，未通過完工關卡。

### Phase 04　SJ30 第二次無裝置 tracefs 預檢通過（2026-12-20）

增量前 `5d3d537`，保留四項既有未追蹤內容，僅更新本檔。使用者核准第二次無裝置單變因預檢及清理。本機 `target/m7-vfs/sj30-pre2-v29z2af7/` 保存 pre.py、usb-state.log、before.log、synthetic.log、preflight.log 及 after.log。無 USB 轉接、安裝、正式程式變更或 Cargo 測試。

- **單變因 PASS。** 沿用第一次核心 BTF、四筆相同探針定義及過濾條件。只為 kprobe_events 改用 os.open 指定 O_WRONLY、單次 os.write 核對長度並關閉。`python3 -I -u - test` 合成測試通過。`unshare --mount --propagation private` 內執行 pre.py，退出 0。四次定義及四次移除均開啟、完整寫入、關閉成功。支持首次失敗與附加模式開啟流程有關，未分辨特定旗標或定位操作。
- **事件與過濾 PASS，限停用狀態。** vhci_urb_enqueue、usb_hcd_unlink_urb、vhci_urb_dequeue、usbfs_blocking_completion 各自讀回 11、12、12、11 個自訂欄位，核對名稱、寬度與正負號。各事件均接受合成 bus 1、dev 3、054c:0066、端點 82 及屬性 2 的過濾式。對各讀回式在程式端驗證符合 1 例、排除 7 例。沒有啟用事件，實際掛接、核心執行期過濾、欄位取值與事件完整性仍 UNVERIFIED。
- **回復 PASS。** 已反序移除四筆定義及獨立實例。探針、實例、current_tracer、tracing_on、set_event 均符合原狀。卸載成功，父命名空間無 tracefs/debugfs 掛載，前後僅見根集線器。
- **下一步待另核准。** 建議一次 Linux 入站對照，唯一新增 WSL 核心觀察。先離線驗證整合腳本與失敗清理，保活、等待與 USB 轉接流程沿用前次。核對唯一裝置和即時 bus/dev，於獨立實例讀回每項過濾後才啟用。探針位於共用核心，其他裝置的呼叫也可能經過探針。只記錄指定請求中繼資料，檢查遺失及追蹤增加的延遲。保持 03、01、82、每次 5 秒及一框即停，對照同筆 URB 入列、取消及完成，異常不重試。所有出口解除追蹤並核對基準、釋放介面、解除本次轉接與分享、確認 Windows 回復。不送 bulk OUT，不進行 DLP。六格 UNVERIFIED，維持 Phase 04。
- **文件檢查。** git diff --check 通過。harness-validator retrospective --strict 退出 1，四項既有未追蹤內容 OUTSIDE_APPROVAL，無完工宣告。人工核對僅本檔有追蹤差異，未通過完工關卡。

### Phase 04　SJ30 核心追蹤與入站離線整合（2026-12-20）

增量前 `b6bef2a`，僅更新本檔，保留四項未追蹤內容。使用者核准本次工作一次 Linux 入站核心追蹤與完整回復。新本機目錄 `target/m7-vfs/sj30-live-bc6ch142/`。若中斷先查 once.lock、live.log、live.err、分享及程序狀態，不得重跑已使用的授權。

- **離線 PASS。** `python -I dry.py` 11 例、WSL `python3 -I -u - test` 以 inbound.py 為 stdin 14 例、`python -I host.py preflight` 通過。sim.py 在暫存目錄模擬 tracefs，沿用實際事件格式，前兩次替身缺少 CPU 統計及 glob 迭代器，修正後 sim3.log 退出 0。正常入站、逾時取消、過濾不符、啟用失敗、事件遺失、非目標事件六例均按預期停止及清理。
- **待單次實測。** 唯一新增 WSL 核心觀察。核對即時目標後才啟用，觀察同筆 URB 能否入列、是否在約 5 秒後取消及完成。原讀取順序、時間上限、無卡及不送 OUT 等限制不變。未更改正式程式，維持 Phase 04。

### Phase 04　SJ30 核心追蹤實測未通過 Windows 辨識（2026-12-20）

增量前 `c854f54`，四項未追蹤內容保留，僅更新本檔。證據在本機 `target/m7-vfs/sj30-live-bc6ch142/`，包括 once.lock、live.log、live.err、presence.log、checkstate.log 及 post-state、post-win、post-linux 各 log。單次授權已用完，未重試。

- **主機等待 FAILED。** UAC 確認後 `python -I host.py once` 啟動 300 秒保活。Windows、WSL 預檢後 22:20:57.255 READY，使用者按一次。22:21:24.613 起 usbipd state 在 9-1 顯示 0000:0001，未分享、未附加。22:21:58 的 CIM 篩選同時段見一筆 USB Error 43，輸出無執行個體識別，無法獨立確認對應。22:22:10.646 起 9-1 已消失。全程未見 054c:0066，22:23:57.688 記錄 TimeoutError: no SJ30，退出 1。未對異常身分操作，未展開早期 Code 43 排查。原因未定。
- **未進入 Linux 測試。** 無 bind、attach、tracefs 掛載、探針啟用、claim、03、01、82 或 OUT。本次未測到 USB 讀取的 5 秒上限。實際追蹤、Linux NET 入站及上次逾時原因均 UNVERIFIED。
- **事後核對。** 無本次分享、附加或探針須清除，未執行 detach、unbind。usbipd state 已無目標及附加，Windows 裝置離線，當下 WINUSB 與 Problem 0 無法驗證。Linux 僅見根集線器，無 tracefs/debugfs 掛載或遺留追蹤程序。未變更驅動、安全設定或正式程式，未跑 Cargo。
- **建議。** 若另獲單次核准，保持接線和實驗條件，在新證據目錄重用已測腳本，唯一 054c:0066、未分享且 WINUSB OK、Problem 0 才允許進入轉接。若再見異常身分且未出現目標即停止並重新評估，不自動重試。仍待取得第一筆實際 URB 追蹤，維持 Phase 04。
- **收尾。** 22:26:02 由 tasklist 確認本次主機與保活程序均已退出（process-end.log）。git diff --check 通過。harness-validator retrospective --strict 退出 1，既有四項未追蹤內容 OUTSIDE_APPROVAL，無完工宣告。人工核對追蹤差異僅本檔，未通過完工關卡。

### Phase 04　SJ30 第二次 Linux 核心追蹤取得 82 入列、取消與完成（2026-12-20）

增量前 `8494eb1`，保留四項既有未追蹤內容，僅更新本檔。使用者再核准一次，維持接線及測試條件。新本機目錄 `target/m7-vfs/sj30-live2-k8ya6ejs/`。comparison.log 確認 host.py、inbound.py、dry.py、sim.py 與上次整合版本逐位元組一致，沿用前次離線證據。初次主機預檢發現 HotSync Manager，停在等待前。使用者自行關閉後 `python -I host.py preflight` 退出 0，未重啟同步服務。

- **轉接與控制 PASS。** 一次 UAC 執行 `python -I host.py once`，22:45:05.465 READY，使用者按一次。22:45:16.309 偵測唯一 054c:0066，9-1，WINUSB OK、Problem 0。bind、attach 皆退出 0。PilotLinkM1 核對描述元、介面與 Linux bus 1、dev 4。四項過濾式均讀回符合即時位址、054c:0066、端點 82 及 bulk 屬性 2，才啟用追蹤。claim 介面 0 及 03、01 成功，回覆與前次及 Windows 相同，唯一 HotSync 埠 2。
- **追蹤 PASS，首框 FAILED。** live.log 保留 stdout、stderr 及時間，live.err 為主機例外，event-summary.txt 取自同筆 URB 的追蹤時間戳。第一次讀取 82，請求 64 bytes，上限 5000 ms。16 個 CPU 的追蹤緩衝統計所查遺失計數合計 0，取得以下四個事件。無第二次讀取。usbfs 報 Errno 110，Linux 與主機診斷退出 1。

| 相對入列時間（ms） | 事件 | 實收 bytes | 狀態 |
|---:|---|---:|---|
| 0.000 | vhci_urb_enqueue | 0 | ustatus -115 |
| 5039.424 | usb_hcd_unlink_urb | 0 | reason -2 |
| 5039.426 | vhci_urb_dequeue | 0 | reason -2 |
| 5040.750 | usbfs_blocking_completion | 0 | ustatus -2、unlinked -2 |

- **判讀。** 本次直接觀察到 Linux 進入虛擬控制器入列函式，約 5 秒後發起取消並以零長度完成，支持等待逾時後取消。kernel-window.log 另見 unlink、-104，之後才有連線關閉。該紀錄缺少同一 URB 識別，不用它取代完成回呼的 -2。兩次實際 Linux 讀取均逾時，Windows 即時及延遲對照均有首框。尚無證據確認 USB/IP 已將該請求交至 Windows 實體端點，或掌機是否送出資料。根因未定。
- **回復 PASS。** release 介面、停止追蹤、停用及反序移除四項探針、移除實例、核對原狀、卸載成功。檔案由 with 關閉。detach、依本次 GUID unbind 皆退出 0，22:45:29.838 recovery PASS。post-state、post-win、post-linux 各 log 複核無分享或附加、Not shared、WINUSB OK、Problem 0、Linux 僅根集線器，無 tracefs/debugfs 掛載。未送 bulk OUT 或進行 DLP、資料庫與卡片操作。
- **建議。** 先離線確認是否能在 USB/IP 連線或 Windows 端限定本次裝置，關聯 82 提交、回覆與取消，避免全機擷取。未另獲核准不啟動新追蹤或實測。SJ30 仍為候選，未改正式程式或執行 Cargo，原版及 Rust 未驗證。維持 Phase 04。
- **收尾。** 22:50:11 確認本次主機與保活程序均已退出，另由 tasklist 複核（process-end.log）。git diff --check 通過。harness-validator retrospective --strict 退出 1，既有四項未追蹤內容 OUTSIDE_APPROVAL，無完工宣告。追蹤差異僅本檔，未通過完工關卡。

### Phase 04　使用者核准 SJ30 改走 Windows 並移除 Linux 實機格（2026-12-20）

增量前 `fa1dedf`。依使用者決定，將 WSL2 入站逾時記入本機 status.md 的 Hardware Limitation。原生 Linux 未驗證，未認定為掌機故障。移除 SJ30 的 Linux 實機測試，不再追查 USB/IP。更新本檔與核准計畫，保留四項未追蹤內容。m130、Tungsten C 各兩格，SJ30 Windows 一格。維持其他驗收要求及 Phase 04。下一步依 A 使用 Windows WinUSB，僅驗證 NET 交握、ReadSysInfo 與正常收尾。
規劃核對：harness-validator planning --strict 檢查三份 Markdown 路徑及計畫通過。git diff --check 通過。

### Phase 04　A 換 session 交接（2026-12-20）

增量前 `8e35790`，僅更新本檔。使用者指定下一個 session 測試。已核對 Windows 首框證據、現有 NET 及 DLP 原始碼，下一步見最上方「SJ30 下一次工作範圍」。本次未啟動實機程序，未執行 Cargo。保留四項未追蹤內容與本機證據。
git diff --check 通過。harness-validator retrospective --strict 自 fa1dedf 核對三份核准文件，退出 1，另三項既有未追蹤內容超出清單且無完工宣告。未通過完工關卡。
