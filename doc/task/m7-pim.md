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

本組僅驗證合成檔。兩款模擬器的庫識別、AppInfo、記錄結尾與擷取仍為 UNVERIFIED。下一步先在 HandEra 330 隔離副本列庫。尚未進入 Phase 02。
