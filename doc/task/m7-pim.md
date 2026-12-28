# M7 第三批 PIM

## 使用者核准紀錄（2026-12-27）

使用者已審核通過本次 [AGENTS.md 的 status.md 流程修訂](../../AGENTS.md#local-statusmd-in-harness-checks)，並指示「請先記錄這次的修改，為我審核通過的，避免未來又要重新確認導致無限循環」。本次核准涵蓋該規則及本交接紀錄，適用於本批和後續里程碑。續作時直接引用此紀錄，沿用本批期初證據；確認根目錄 `status.md` 仍未追蹤且摘要相同後，逕列入唯讀範圍，無須再次詢問。此核准不代表 M7 驗收，也不變更裝置操作確認規則。

## Phase 01 原版離線對照（2026-12-27）

使用者核准[計畫](../milestone/m7-pim.md)及三階段流程，另要求解決每批重複詢問本機摘要的問題。分支 `codex/m7-pim`，規劃與首組測試基準 `85031330ded85d5e863a33d78d90166cb9c8af9b`。期初僅未追蹤的 `status.md`，摘要及副本見計畫。本組變更限 `AGENTS.md`、`doc/milestone/m7-pim.md`、`doc/task/m7-pim.md`。其餘核准路徑見計畫。

- 原先規劃檢查將期初即存在的 `status.md` 列為 OUTSIDE_APPROVAL。依新流程確認仍未追蹤、SHA-256 與期初副本相同後，加入唯讀清單。Windows 執行 `python <validator> --stage planning --base 85031330ded85d5e863a33d78d90166cb9c8af9b --plan doc/milestone/m7-pim.md --allow doc/milestone/m7-pim.md --allow AGENTS.md --allow status.md --json --strict` PASS，3 個路徑，0 項發現。拋棄式 Git 測試確認只有未變的未追蹤檔符合條件，修改、移除、忽略、暫存均不符合。
- Debian 13.8 WSL2 PilotLinkM1，原版目錄 `/tmp/pilot-link-c.rVUbWk/source/src`。初次 make 的 -C 參數被外層 shell 展開為空，改在原版目錄執行 `make pilot-memos` 成功，`./pilot-memos --version` 顯示 0.12.5。原始紀錄在 `target/m7-pim/` 的 reference-build.log、make.log。
- 從根目錄執行 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-memos -f target/m7-pim/MemoDB.pdb` PASS，退出 0，ref.err 空，ref.out 有 5 筆。合成 PDB SHA-256 為 `a1dcc7c615db366b874aeab96dbad5cec1a901feca48a9a819b5cd898aa4fc09`。以下按原順序核對主旨與正文，表中 LF 代表換行。

| 分類及正文 | 原版 | Rust 預期 |
| --- | --- | --- |
| 0 Unfiled，First | First | 相同 |
| 8 Work，Same LF Line 2 | Same，保留第二行 | 相同 |
| 15 Other，Same LF Line 3 | Same，保留第二行 | 相同 |
| 0 私人，Private synthetic | 輸出 | 略過 |
| 0 已刪除，Deleted synthetic | 略過 | 略過 |
| 0 Unfiled，40 個 A | 主旨加三點，正文不變 | 相同 |

## Phase 01 模擬器前置檢查（2026-12-27）

續作基準 `399feb29bc8301a8037af3f87629af950317e462`，與遠端一致。期初僅有未追蹤的 `status.md`，SHA-256 與原快照相同。本次交接只更新本檔。Debian 13.8 WSL2 PilotLinkM1 從根目錄執行 `cargo build --release --bin pilot-link` PASS（退出 0，47 個警告），見 `target/m7-pim/phase01-build.log`。

歷史備份只用於確認格式，不能替代本批合成樣本擷取。兩檔均為 MemoDB、DATA、memo，AppInfo 均為 282 bytes，無 SortInfo。

- HandEra 330／3.5.2，Windows 舊檔 `target/m4-win-uk5LGP/backup/MemoDB.pdb`，SHA-256 `673b4d43c6311fc33635709d49cf222ff167be518ad2a89f18968cc436d7f1a0`。唯一記錄以單一 NUL 結束，含 3 個 0x95、2 個 0xae。依 ASCII 規格應拒絕匯出，成功流程須在隔離副本使用純合成記錄。
- Sony CLIÉ T615C／4.1，`target/m61lab/lgslback/MemoDB.pdb`，SHA-256 `3cfd3f2a0dbe0e8c1a59545683e83062ee11876d68d0732f0651a23eaa2d53fa`。空庫，無法驗證記錄結尾。同目錄上層的 lgsllist.log、lgslbackup.log 顯示 ROM 0x04103000、24 庫及 MemoDB 保存成功。

## Phase 01 HandEra 列庫（2026-12-27）

使用者回覆「開始下一步」，確認前述單次無卡列庫。Debian 13.8 WSL2 PilotLinkM1、Chromium、CloudpilotEmu 2.3.0、HandEra 330／3.5.2 隔離副本，無卡，寫保護不適用。執行 `wsl -d PilotLinkM1 -- python3 target/m7-pim/hand.py`，內部執行一次 `pilot-link list --port /dev/pts/1 --timeout-secs 8`。腳本與 CLI 均退出 0，ROM 0x03523000，DLP 1.2，14 筆相異 RAM 資料庫，含唯一的 MemoDB／DATA／memo。原始證據在 PilotLinkM1 的 `/tmp/m7-pim-hand-xb6wx1sv/`，list.log SHA-256 為 `699f70cccfd1c15cc948c84e5c988705aa078f7f18d0783088a68971075bd6de`。

bridge.log 最後一筆封包後出現 HTTP GET 回覆的 BrokenPipeError（serial-bridge.py 第 41、86 行）。已停止，未重試。PTY 消失，8103 初次重新綁定回報 EADDRINUSE，查核僅見 TIME_WAIT，無監聽程序。`python3 tools/test.py run trace --input /tmp/m7-pim-hand-xb6wx1sv/bridge.log --json` PASS，34 框、略過 0，見 `target/test-tools/trace-_qr4ui7t`。此結果僅驗證框格式，未判定斷線原因。

下一步需另行確認隔離副本的合成樣本準備。本批兩機合成記錄擷取及原版逐筆比對仍為 UNVERIFIED。尚未進入 Phase 02。

### BrokenPipeError 原因調查（2026-12-27）

預期列庫後正常關閉。原始 bridge.log 第 26–28 行依序為 EndOfSync（0x2f）、成功回覆（0xaf 00 00 00）與主機 ACK，之後才有 HTTP GET 的寫入錯誤。list.log 和 bridge.log 最後修改時間分別為 15:01:44.568 和 15:01:46.318（UTC+8），相隔 1.750 秒。後續檢查 8103 的 TIME_WAIT 已消失。

假設是 Chromium 在空輪詢尚未回覆時結束。serial.html 第 40–42 行持續讀取，與 CLI 生命週期無關。target/m7-pim/browser.py 第 101–107 行在 CLI 完成後等 1.6 秒終止瀏覽器，橋接器仍在執行。serial-bridge.py 第 102–104 行閒置時最多等 100 ms，回傳空 bytes。第 86 行即使長度為零仍呼叫 write，底層 sendall 可能對已關閉的連線報 EPIPE。

Debian 13.8 PilotLinkM1、Python 3.13.5、Chromium 156.0.8078.129。從根目錄執行 `wsl -d PilotLinkM1 -- python3 -B target/m7-pim/poll-close.py` PASS（退出 0），證據在 `target/m7-pim/poll-close.log`。使用原頁面 transferSerial、原橋接器及空管線，僅改變 Chromium 結束時機。等空回覆完成才關閉（100 ms）無錯誤 1/1，GET 進入等待即關閉（0 ms）重現相同第 86 行 BrokenPipeError 1/1。無模擬器或實機操作。

對照確認關閉時序可造成相同錯誤，與原始紀錄吻合。原始輪詢沒有逐次時間及空回覆長度，不能直接證實最後一個 GET 的內容。此次僅診斷，未修改橋接器或測試流程。建議在測試收尾停止新輪詢並等待既有請求完成，再終止 Chromium。

## Phase 01 HandEra 合成資料擷取（2026-12-27）

基準 `399feb2`，續用前述範圍和期初證據。先在 PilotLinkM1 執行 `python3 -B target/m7-pim/poll-drain.py` PASS，3/3 次停止新輪詢並等待空回覆完成後才關閉 Chromium，未發生 BrokenPipeError。證據為 `target/m7-pim/poll-drain.log`。僅修改拋棄式頁面副本及測試腳本，專案橋接器未變。

使用者明確允許一次隔離副本擷取。Debian 13.8 WSL2 PilotLinkM1、Chromium 156、CloudpilotEmu 2.3.0、HandEra 330／3.5.2，無卡，寫保護不適用。`wsl -d PilotLinkM1 -- python3 -B target/m7-pim/fetch-hand.py` 以 installDatabase 在拋棄式副本載入上列合成檔，執行一次 `pilot-link fetch --name MemoDB --output copy --port /dev/pts/1 --timeout-secs 8`。退出 0，保存 1 庫，0 略過、0 失敗。輪詢收尾、PTY 釋放及原快照摘要複核通過。證據在 `/tmp/m7-pim-fetch-rbx7hwj1/`（fetch.log、bridge.log、copy/MemoDB.pdb、ref.out、ref.err）。`python3 tools/test.py run trace --input /tmp/m7-pim-fetch-rbx7hwj1/bridge.log --json` PASS，78 框、略過 0，見 `target/test-tools/trace-_hr2q0_x`。

**第 5 筆屬性異常，停止後續裝置操作，未重試。** 取回檔 SHA-256 為 `157138dacb988d6db9bb8bded98379e1b78d49c37d38b247efe91d5f09f1e788`。MemoDB／DATA／memo、280 bytes AppInfo、六筆順序和正文逐位元組相同，均以單一 NUL 結尾。索引屬性與分類合併位元組依序為 00、08、0f、10、00、00。輸入第 5 筆原為 80。對取回檔執行原版 `pilot-memos -f copy/MemoDB.pdb` 退出 0，六筆主旨、分類、正文均與取回檔相符，含私人與原標記刪除的合成記錄。

bridge.log 第 42 行的 ReadRecord 回覆為 UID 5、索引 4、長度 18、屬性 0x08（封存）、分類 0。何時從 0x80 轉為 0x08 尚無證據。`src/protocol/dlp.rs` 保留分開的屬性與分類，`src/palm_file.rs` 寫入時以 `(attributes & 0xf0) | category` 丟失封存位元。對照 UID 2 的屬性 0、分類 8，不能將 PDB 分類 8 當作封存。原版 `libpisock/pi-file.c` 在備份時略過封存及刪除記錄。離線讀取器無法從取回檔還原已丟失的標記。未變更 fetch 或驗收條件。Sony 合成樣本仍為 UNVERIFIED。

## RAM 資料庫匯出修正與離線回歸（2026-12-27）

Status: Complete

使用者回覆「核准修正」。本節僅記錄匯出修正與離線測試群，Phase 01 仍進行中。基準、期初變更和四個路徑見[補充核准](../milestone/m7-pim.md#phase-01-補充核准2026-12-27)。規劃檢查 strict 退出 0。read_db 完整讀取並成功關庫後，只在匯出路徑依 DLP 屬性 0x08 或 0x80 篩除記錄，涵蓋 fetch、backup 和 Palm Desktop 備份。未修改同步、還原核對、PDB 讀寫器及既有備份。先前已丟失旗標的 PDB 無法據此辨識封存記錄。

- Verification: `cargo test --lib exports_skip_archived` PASS。Windows 修正前在相同記錄斷言失敗（退出 101，5 筆而非 2 筆），修正後退出 0。核對單庫與 Palm Desktop 備份輸出的 UID、分類 8 和 15、私人旗標及正文。見 `target/m7-pim/export-red.log`、`export-green.log`。
- Verification: `cargo test` PASS。Windows GNU 及 Debian 13.8 WSL2 PilotLinkM1 各 67 項通過。`cargo build --verbose` 及 `cargo build --release --bin pilot-link` 兩平台均退出 0，紀錄為 `target/m7-pim/fix-{win,linux}-{build,test,release}.log`。rustfmt 將 read_db 簽名排為一行後，`rustfmt --edition 2024 --check src/protocol/dlp.rs` 通過。
- Verification: `python3 -B target/m7-pim/replay.py /tmp/pilot-link-m7-target/release/pilot-link` PASS。PilotLinkM1 以純本機 PTY 重播上述 78 框，每次主機送出的資料均與原始記錄相符。舊版參數為 `/tmp/m7-fix-_gdhxxzt/before`，重現舊檔摘要及 UID 5 誤留，預期斷言失敗。新版只保留 UID 1、2、3、4、6，AppInfo 及保留記錄逐位元組相符，輸出 SHA-256 為 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`。原版 pilot-memos -f 結果僅正規化時間後與原合成檔的五筆輸出相同。修正前後證據分別在 `/tmp/m7-fix-_gdhxxzt/tmpc8zxkrum/`、`/tmp/m7-fix-_gdhxxzt/tmpyrtxiyxl/`。

## Phase 01 HandEra 修正版單次重測（2026-12-27）

使用者確認「先做模擬器重測吧」。基準 `399feb2` 加上述修正，Linux release 執行檔 SHA-256 為 `d8ae843b9143e24e432ea74d22096c54a20725ef50067a3a10751386e95b86f9`。Debian 13.8 WSL2 PilotLinkM1、Chromium 156、CloudpilotEmu 2.3.0、HandEra 330／3.5.2 拋棄式副本，無卡，寫保護不適用。未操作實機。

- `wsl -d PilotLinkM1 -- python3 -B target/m7-pim/fetch-hand.py` PASS。以 installDatabase 載入同一合成 MemoDB，執行一次 `pilot-link fetch --name MemoDB --output copy --port /dev/pts/1 --timeout-secs 8`，退出 0，保存 1 庫，0 略過、0 失敗。輪詢完成，無 BrokenPipeError，PTY 釋放，8103 無監聽程序，原快照及測試輸入摘要不變。
- `python3 tools/test.py run trace --input /tmp/m7-pim-fetch-55f52_vx/bridge.log --json` PASS，78 框、略過 0，見 `target/test-tools/trace-nnerfuip`。ReadRecord 回覆仍含 UID 5、屬性 0x08、分類 0。取回 PDB 的 SHA-256 與修正版離線重播相同。280 bytes AppInfo 及 UID 1、2、3、4、6 的索引屬性、分類和正文與合成來源逐位元組一致，未含 UID 5。
- 在 `/tmp/m7-pim-fetch-55f52_vx/` 核對 fetch.log、bridge.log、copy/MemoDB.pdb、ref.out、ref.err。原版 `pilot-memos -f copy/MemoDB.pdb` 退出 0，僅正規化時間後五筆輸出均與合成來源對照相同。私人記錄仍在備份內，後續離線 memos 命令須另行略過。

本次只驗證 HandEra 的 fetch 修正。Sony 合成樣本仍為 UNVERIFIED，待另行確認。GPG 簽章逾時，變更保留於本機，尚未提交推送。

## Phase 01 Sony 離線對照與擷取準備（2026-12-27）

續用 `399feb2` 加本機匯出修正及上列 Linux release。PilotLinkM1 對先前 T615C／4.1 的 `target/m61lab/lgslback/MemoDB.pdb` 執行 `pilot-memos -f` 退出 0，stdout、stderr 均空；`pilot-link file -H -l` 退出 0，識別 MemoDB／DATA／memo、0 筆。來源 SHA-256 前後與前置檢查相符。紀錄在 `target/m7-pim/sony-empty-{reference,file}.{out,err}`。

隔離來源 sony-test-browser.json 的 SHA-256 為 `8ab435b4c9fdce60b5e3c58bd0b474990d1f9f98e8024bd23d1b064e0bfd6009`，單一 sony-t615c.rom 工作階段，機型識別 PEG-T600，無卡。已核對合成檔與 Linux 執行檔摘要。暫存腳本 sony.py、sony.sh、sony.cjs 語法檢查通過。Sony 合成檔匯入及 NetSync 擷取尚未執行，須取得單次確認後才啟動 `python target/m7-pim/sony.py`。歷史空庫結果不計入新版矩陣。

## Phase 01　Sony 擷取與兩機原版對照（2026-12-27）

Status: Complete

兩次操作均在 Debian 13.8 WSL2 PilotLinkM1、Chromium 156、CloudpilotEmu 2.3.0、Sony CLIÉ T615C／4.1 的不同拋棄式副本執行。使用上列修正版 Linux release 和合成檔，NetSync 經 127.0.0.1:8668 代理至 14238。無卡，寫保護不適用，未接觸實機。下列路徑相對於 `target/m7-pim/`。

- 使用者回覆「繼續」後，`python target/m7-pim/sony.py` 退出 1。代理測試和匯入成功，但腳本未檢查 Palm 畫面。sony-v3egnv8z/ 的 before.png、ready.png、end.png 摘要相同，匯入前已顯示 HotSync Problem，點擊座標落在對話框內。等候交握 15 秒逾時，僅留下空的 .incomplete。已停止，未自動重試。
- 使用者另行確認「允許這一次修正畫面檢查後的測試」。只調整啟動前畫面檢查，辨識既有對話框後按 OK，核對 main.png 的 Modem 選項及同步按鈕，匯入後再次核對畫面。證據為 sony-ytxr16af/ 的 ui.log、main.png、ready.png、fetch.log、sent.hex、copy/MemoDB.pdb、ref.out、ref.err。
- Verification: `python target/m7-pim/sony-check.py` PASS。內部執行一次 `pilot-link fetch --name MemoDB --output copy --port net:127.0.0.1 --timeout-secs 15`，退出 0，保存 1 庫，0 略過、0 失敗。原始快照及合成檔摘要不變。8098、8668、9225 及 14238 均無監聽或活動連線。
- Verification: `/tmp/pilot-link-c.rVUbWk/source/src/pilot-memos -f target/m7-pim/sony-ytxr16af/copy/MemoDB.pdb` PASS，退出 0。六個 ReadRecord 回覆中 UID 5 為封存 0x08、分類 0。PDB 的 280 bytes AppInfo、UID 1、2、3、4、6 的順序、分類、屬性與正文（含單一結尾 NUL）均與來源相同。SHA-256 為 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`，與 HandEra 修正版相同。僅正規化時間後，原版五筆輸出與期初對照完全相符。

兩機的 Phase 01 參考資料已齊。Phase 02 依核准計畫驗證離線匯出只留下 UID 1、2、3、6，另略過私人 UID 4。此處未執行 Phase 03 發行矩陣，也未完成里程碑驗收。GPG 簽章仍待本機確認，尚未推送。

## Phase 02　離線匯出（2026-12-28）

依核准計畫接續，基準 `b454c061171d88cdd3fd2ef2a205bf68ce8d50bc`，分支 `codex/m7-pim` 與遠端一致，無已追蹤變更。依 [Local status.md in Harness checks](../../AGENTS.md#local-statusmd-in-harness-checks) 核對唯一未追蹤檔 status.md 與期初副本均符合計畫摘要，只讀。核准修改限 `src/bin/pilot-link.rs`、`src/bin/memos/mod.rs`、`tests/memos.rs`、`README.md`、`doc/task/m7-pim.md`。

Status: Complete

- Verification: `cargo test --test memos` PASS。Windows GNU 和 Debian 13.8 WSL2 PilotLinkM1（Rust 1.100.1）各 3 項，`cargo test --bin pilot-link` PASS（17）、`python tools/test.py run file --json`（Linux 用 python3）PASS（5）。file 證據分別為 `target/test-tools/file-77ltfvvc`、`target/test-tools/file-tyoa7r15`。涵蓋主旨邊界、多行、空庫、略過、損壞及 CLI 錯誤。複查後把 AppInfo 截短案例改為保留完整正文，兩平台重跑 memos 各 3 項通過。
- Verification: `cargo test` PASS。兩平台各 71 項。`cargo build --verbose`、`cargo build --release --bin pilot-link` PASS，既有 47 個 lib 警告。WSL 預設 PATH 找不到 Cargo，首次 shell 展開 PATH 語法錯誤，改用 wsl --exec、期初 /tmp/pilot-link-m11.YDKEXM 下的 cargo 和 rustup、/tmp/pilot-link-m7-target 成功。`rustfmt --edition 2024 --check --config skip_children=true src/bin/pilot-link.rs src/bin/memos/mod.rs tests/memos.rs` PASS。
- Verification: `python target/m7-pim/phase02/check.py` PASS。`wsl -d PilotLinkM1 --exec python3 target/m7-pim/phase02/check.py` PASS。兩平台 release 執行 `pilot-link memos --file FILE` 和 `pilot-link memos -f FILE`，沿用上列 Phase 01 合成來源、CloudpilotEmu 2.3.0 HandEra 330／3.5.2 修正版和 Sony CLIÉ T615C／4.1 擷取檔及同檔 ref.out。12 次退出 0，stderr 空。僅正規化時間欄（Rust 用 UTC）和平台換行，排除原版私人 UID 4 後逐位元組相同，順序為 UID 1、2、3、6。輸入 SHA-256 與 Phase 01 一致，目錄清單不變。兩平台關閉 pipe 讀端後退出 1 並有診斷。
- 本機證據在 `target/m7-pim/phase02/`，含建置及測試 log、check.py、win-check.log、linux-check.log 和各次 .out／.err。Phase 02 推進條件已滿足。未重新操作裝置，Phase 03 四格連線流程仍為 UNVERIFIED，接續須逐次確認，更新相容性清單後另行驗收。Phase 01 已簽署並推送至本階段基準。

## Phase 03　跨平台離線驗證（2026-12-28）

基準 `74ba92c8d918c9a2c9718c26fde1416c599370a5`，codex/m7-pim 與遠端一致，無已追蹤變更。依 [Local status.md in Harness checks](../../AGENTS.md#local-statusmd-in-harness-checks) 核對唯一未追蹤檔 status.md 與期初副本，兩者 SHA-256 皆符合計畫，只讀。核准路徑沿用計畫，這組僅修改 `README.md`、`doc/task/m7-pim.md`，原始證據留在本機 `target/m7-pim/phase03/`。依使用者指示先完成無人值守項目，裝置操作留待逐次確認。

**離線測試群已完成。** Windows x86_64-pc-windows-gnu 與 Debian 13.8 WSL2 PilotLinkM1 均從根目錄使用 Rust 1.100.1。WSL 沿用 Phase 02 工具鏈和目標目錄。以下證據路徑相對於 `target/m7-pim/phase03/`。

- Verification: `cargo build --verbose` PASS。`cargo build --release --bin pilot-link` PASS。兩平台皆退出 0，既有 47 個 lib 警告。見 win-build.log、linux-build.log、win-release.log、linux-release.log。release SHA-256 分別為 `7f3db674a91662b5d827124e58628e9d84963d6d7e85695ecb243344a18ca5ef`、`8402c8a5a4dfae48884299c6c8d3f4ba1edcf0ddedc057c3bcf1756ab61ce74e`。
- Verification: `cargo test` PASS。兩平台各 71 項，退出 0。見 win-test.log、linux-test.log。沿用 Phase 02 同版聚焦測試與 file 工作的 JSON 結果。
- Verification: `wsl -d PilotLinkM1 --exec python3 target/m7-pim/phase03/verify.py` PASS。`python -X utf8 target/m7-pim/phase03/verify.py` PASS。對照工具為 Debian 的 `/tmp/pilot-link-c.rVUbWk/source/src/pilot-memos -f FILE`（0.12.5）。兩平台 release 分別執行 `pilot-link memos --file FILE` 和 `pilot-link memos -f FILE`，見 linux-verify.log、win-verify.log 和各次 .out、.err。以下三檔共 12 次 Rust 匯出及 3 次原版皆退出 0，stderr 空。以合成記錄另建逐筆預期值，僅正規化動態時間和平台換行。原版含 UID 4，Rust 略過私人 UID 4，保留 UID 1、2、3、6，分類、主旨、正文與順序均相符。每次檢查輸入 SHA-256 及目錄清單不變。
  - source 為 `target/m7-pim/MemoDB.pdb`，SHA-256 `a1dcc7c615db366b874aeab96dbad5cec1a901feca48a9a819b5cd898aa4fc09`。
  - hand 和 sony 分別為 Phase 01 CloudpilotEmu 2.3.0 HandEra 330／3.5.2 的 `/tmp/m7-pim-fetch-55f52_vx/copy/MemoDB.pdb`、Sony CLIÉ T615C／4.1 的 `target/m7-pim/sony-ytxr16af/copy/MemoDB.pdb`，兩份皆為 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`。只計入離線證據。
  - 同腳本測試兩平台 release，Unicode 路徑成功。錯庫、截斷、末筆缺失或內嵌 NUL、非 ASCII 和分類換行均退出 1，重複參數及誤傳連線選項退出 2，stdout 皆空且 stderr 有診斷。關閉 pipe 讀端時退出 1，見 win-pipe.err、linux-pipe.err。
- Verification: `wsl -d PilotLinkM1 --exec python3 target/m7-pim/phase03/edges.py` PASS。`python target/m7-pim/phase03/edges.py` PASS。額外合成檔 edges/MemoDB.pdb，SHA-256 `ba980cbd3e614cdfaefbadf31a0b1c156450f70037024224f47534aae71bc40f`。原版及兩平台兩選項皆退出 0，六筆完整輸出一致，含首行 39／40／41 bytes、空首行、Tab、尾端空白與連續 LF。見 *-edges.log、edges-ref.out 和 *-edges*.out。
- Verification: `python -X utf8 target/m7-pim/phase03/preflight.py` PASS。見 preflight.log。核對 HandEra 快照、Sony 快照及合成檔期初摘要，Sony 設定只有一個工作階段且無卡。已檢查本機 CloudpilotEmu 2.3.0 素材、瀏覽器、代理及橋接依賴檔案存在。未啟動模擬器、開啟串列埠或連線。

本組 Harness retrospective 檢查通過，0 項發現，見 harness.json。沿用期初快照與唯讀範圍檢查。此結果只涵蓋本次文件變更，四格流程和最終驗收仍待完成。

## Phase 03　四格模擬器流程

本組基準 `0690bf7712b563880483dc20bfac9c0351b2f2b5`，codex/m7-pim 與遠端一致。無已追蹤變更，依 [Local status.md in Harness checks](../../AGENTS.md#local-statusmd-in-harness-checks) 核對唯一未追蹤檔 status.md 和期初副本 SHA-256 均符合計畫。本組修改限 `doc/task/m7-pim.md` 和 `README.md`。使用者要求依核准計畫逐次確認。兩平台 release 摘要與前組相符，重跑 preflight.py 通過。原始證據留本機。

### Phase 03　Debian 13.8 WSL2 PilotLinkM1／HandEra 330（3.5.2）

使用者逐次確認隔離副本匯入、列庫與擷取。CloudpilotEmu 2.3.0、Chromium、Direct Serial、無卡，寫保護不適用。`wsl -d PilotLinkM1 --exec python3 -B target/m7-pim/phase03/linux-hand.py` 退出 0，證據在 `/tmp/m7-pim-matrix-hand-ggacs921/`（list-ready.png、list.log、fetch-ready.png、fetch.log、bridge.log、copy/MemoDB.pdb）和 `target/m7-pim/phase03/linux-hand.log`。橋接 127.0.0.1:8103，`pilot-link list --port /dev/pts/1 --timeout-secs 8` 退出 0，ROM 0x03523000、DLP 1.2、14 庫，MemoDB／DATA／memo 唯一。`pilot-link fetch --name MemoDB --output copy --port /dev/pts/1 --timeout-secs 8` 退出 0，1 保存、0 略過、0 失敗。輪詢結束、PTY 釋放、8103 無監聽，原樣本及快照摘要不變。

- Verification: `python3 tools/test.py run trace --input /tmp/m7-pim-matrix-hand-ggacs921/bridge.log --json` PASS，112 框、略過 0，見 target/test-tools/trace-qkdl7yi0。
- Verification: `python3 target/m7-pim/phase03/verify.py matrix-linux-hand /tmp/m7-pim-matrix-hand-ggacs921/copy/MemoDB.pdb` PASS。SHA-256 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`，見 matrix-linux-hand-check.log 及同標籤原始輸出。

### Phase 03　Debian 13.8 WSL2 PilotLinkM1／Chromium／Sony CLIÉ T615C（4.1）

使用者逐次確認隔離副本啟動、代理測試與匯入、列庫、擷取。CloudpilotEmu 2.3.0、無卡，寫保護不適用。`python -B target/m7-pim/phase03/sony.py linux` 退出 0。代理測試及 MemoDB 安裝成功。回環代理 8668 至 NetSync 14238。`pilot-link list --port net:127.0.0.1 --timeout-secs 15` 退出 0，ROM 0x04103000、DLP 1.2、24 庫，MemoDB／DATA／memo 唯一。`pilot-link fetch --name MemoDB --output copy --port net:127.0.0.1 --timeout-secs 15` 退出 0，1 保存、0 略過、0 失敗。已確認釋放及原快照摘要。證據在 `target/m7-pim/phase03/linux-sony-g7f4v4re/` 的 ui.log、list.log、fetch.log、sent.hex、*.png、copy/MemoDB.pdb。

- Verification: `python3 target/m7-pim/phase03/verify.py matrix-linux-sony target/m7-pim/phase03/linux-sony-g7f4v4re/copy/MemoDB.pdb` PASS。SHA-256 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`，見 matrix-linux-sony*check.log 與同標籤輸出。

### Phase 03　Windows GNU／Edge／Sony CLIÉ T615C（4.1）

使用者逐次確認隔離副本啟動、代理測試與匯入、列庫、擷取。CloudpilotEmu 2.3.0、無卡，寫保護不適用。`python -B target/m7-pim/phase03/sony.py win` 退出 0。代理測試及 MemoDB 安裝成功。回環代理 8668 至 NetSync 14238。`pilot-link list --port net:127.0.0.1 --timeout-secs 15` 退出 0，ROM 0x04103000、DLP 1.2、24 庫，MemoDB／DATA／memo 唯一。`pilot-link fetch --name MemoDB --output copy --port net:127.0.0.1 --timeout-secs 15` 退出 0，1 保存、0 略過、0 失敗。已確認釋放及原快照摘要。證據在 `target/m7-pim/phase03/win-sony-d5x8r_t3/` 的 ui.log、list.log、fetch.log、sent.hex、*.png、copy/MemoDB.pdb。

- Verification: `python3 target/m7-pim/phase03/verify.py matrix-win-sony target/m7-pim/phase03/win-sony-d5x8r_t3/copy/MemoDB.pdb` PASS。先在 WSL 產生原版結果，再以 Windows python 執行相同腳本和參數，比對 Windows release 通過。SHA-256 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`，見 matrix-win-sony*check.log 與同標籤輸出。

### Phase 03　Windows GNU／HandEra 330 前置檢查

首次找不到 COM7、COM13。使用者允許啟動既有 SerialLoom，`serialloom-cli.exe list` 等候逾 40 秒後停止查詢，未重試，未執行 ports。見 loom-list.log。系統重新出現兩埠，使用者在視窗確認 COM7 ↔ COM13 為啟動中的虛擬配對。

使用者確認後 `node target/m7-pim/phase03/win-hand.cjs COM7 COM13` 在匯入前停止，退出 1，未開 CLI 或發起 HotSync。見 phase03/win-hand.log、win-hand-dS7Gpy/bridge.log、win-hand-before.cjs。關閉時 GET 回覆記錄 WinError 10053。橋接結束，8097 無監聽，原快照及樣本摘要相符。CloudpilotEmu 2.3.0 的 isCardMounted() 型別為 Promise<boolean>，腳本直接取反會把無卡判為失敗。以 `node target/m7-pim/phase03/card-test.cjs` 模擬同一判斷，修正前 card=false 預期 true 實得 false，改為等待結果並嚴格檢查 false 後，無卡通過、有卡拒絕。見 card-red.log、card-green.log。只修正本機腳本。

### Phase 03　Windows GNU／Edge／HandEra 330（3.5.2）

使用者另行允許修正後啟動與匯入，再逐次確認列庫與擷取。`node target/m7-pim/phase03/win-hand.cjs COM7 COM13` 退出 0。Edge 159.0.4402.78、CloudpilotEmu 2.3.0、隔離副本、無卡，寫保護不適用。橋接 127.0.0.1:8097，SerialLoom COM7 ↔ COM13。`pilot-link.exe list --port COM13 --timeout-secs 15` 退出 0，ROM 0x03523000、DLP 1.2、14 庫，MemoDB／DATA／memo 唯一。`pilot-link.exe fetch --name MemoDB --output copy --port COM13 --timeout-secs 15` 退出 0，1 保存、0 略過、0 失敗。輪詢結束，CLI 和橋接均已結束，8097 無監聽，快照與樣本摘要未變。保留既有 SerialLoom 配對。證據見 win-hand-fixed.log 和 win-hand-diFs9Z/ 的 list.log、fetch.log、bridge.log、*.png、copy/MemoDB.pdb。

- Verification: `python tools/test.py run trace --input target/m7-pim/phase03/win-hand-diFs9Z/bridge.log --json` PASS，112 框、略過 0，見 target/test-tools/trace-6eq_62jt。
- Verification: `python -X utf8 target/m7-pim/phase03/verify.py matrix-win-hand target/m7-pim/phase03/win-hand-diFs9Z/copy/MemoDB.pdb` PASS。先在 WSL 以 python3 執行相同參數取得原版輸出。SHA-256 `d84b8b2baa4adf5b5a905ad6a64074bdb010c96d2d56f0930bbdab81ce9d81dd`，見 matrix-win-hand*check.log 與同標籤輸出。

## Phase 03　技術驗證彙整

Status: Complete

- Verification: `python target/m7-pim/phase03/audit.py` PASS，見 audit.log。按各格實際擷取檔核對原版 0.12.5 的 `pilot-memos -f FILE` 和對應平台 release 的 `pilot-link memos --file FILE`、`pilot-link memos -f FILE`。四次原版與八次 Rust 均退出 0、stderr 空。只有動態時間欄及平台換行正規化，私人差異另核對。原版含私人 UID 4，Rust 只輸出 UID 1、2、3、6。分類 0、8、15、重名、多行、40 bytes 主旨及完整正文均相符，UID 5 已在擷取時略過。四格均確認檔案 SHA-256 和輸入目錄清單未變。

| CloudpilotEmu 2.3.0 | Windows GNU／Edge | Debian 13.8 WSL2／Chromium |
| --- | --- | --- |
| HandEra 330／3.5.2 | PASS，SerialLoom，14 庫 | PASS，PTY，14 庫 |
| Sony CLIÉ T615C／4.1 | PASS，NetSync，24 庫 | PASS，NetSync，24 庫 |

全部使用 0690bf7 對應的程式碼，沿用上列兩平台相同 release 摘要、建置及各 71 項完整測試。各格皆從獨立副本匯入、列庫、擷取 1 庫，斷線後再匯出，未操作實機或卡。原始檔留在本機。此處完成技術測試，里程碑待使用者驗收，未開 PR。

**Harness 審查。** 依 AGENTS.md 核對未追蹤 status.md 及期初副本 SHA-256，僅列唯讀。以本組基準 0690bf7 查 README 和交接紀錄，另以期初 8503133 查核准計畫、補充核准和實作全批路徑。retrospective --strict 通過，分別 3、9 個路徑，0 項發現。見 target/m7-pim/phase03/harness-matrix.json、harness-full.json。保留逐次確認和原始輸出核對方式。後續若再用 Edge 腳本，須等非同步卡片狀態回傳，避免誤判。
