# T1 測試工具整合紀錄

2026-12-26 使用者核准 [T1](../milestone/t1-test-tools.md) 全部實作與驗證，另授權兩個隔離工作階段，限交接測試。分支 codex/test-tools-plan，起點 23ff27939cd29f2e406cf10d38856bce84d41a42。規劃前已有未追蹤 AGENTS.md、status.md，實作前另有未追蹤規劃和指南。保留 status.md。規劃檢查通過。

範圍為 AGENTS.md、README.md、doc/milestone/t1-test-tools.md、doc/task/t1-test-tools.md、tools/README.md、tools/test.py、tools/test_tools.py、tools/palm-os/check_trace.py。使用者另核准 Cargo.toml 的 Win32_System_Com 單項修正與雙平台重驗。無實機操作。

原腳本 frames 合成對照結果：正常、前置特殊框接正常框各取出一筆，後置特殊框、截斷、錯誤 CRC 都遭拒。空輸入回傳空清單，工具回報 UNVERIFIED。

## 環境差異與診斷

- Linux 單跑 vfs 成功後，quick-o_si5lvf 預檢回報埠占用。/proc/net/tcp 的本機 379E 為狀態 06。僅切換 SO_REUSEADDR，從 errno 98 變為可綁定。合成關閉連線案例修正前失敗（target/test-tools/linux-before.txt），修正後通過。實際監聽仍會阻擋。
- Windows 乾淨副本位於 %TEMP%/t1-check-jyzkpejq/clean。未帶 Cargo.lock 的 vfs-gsv3phj_ 編譯失敗，bluetooth.rs 的 WSAQUERYSETW、WSASetServiceW 缺失。保留舊鎖檔的 locked 副本 vfs-w4t59ekm、quick-sv7eqo5b 通過。以 cargo tree -e features -i windows-sys@0.61.2 --locked 比較 original-tree.txt、new-tree.txt，nusb 0.2.9 間接啟用 Win32_System_Com，0.2.10 不再提供。windows-sys 原始碼對兩者皆有此條件。保留新鎖檔，僅增加此 feature 後 vfs-x3_h1w03 通過。

## Phase 01 固定入口、離線移植與交接

Status: Complete

Verification: `python tools/test_tools.py -v` PASS，`python3 tools/test_tools.py -v` PASS，兩平台 `cargo test --test file` PASS、`cargo test --test vfs` PASS、`cargo build` PASS、`cargo test` PASS。

以基準版簽出內容加本次變更，移除對舊 target、鎖檔和本機腳本的依賴。Windows GNU 用 Python 3.14.3，PilotLinkM1（Debian 13 WSL2）用 Python 3.13.5，均為 Rust 1.100.1。Linux 使用 /root/.rustup/toolchains/1.100.1-x86_64-unknown-linux-gnu/bin 和 CARGO_TARGET_DIR=/tmp/t1.55rjK1aF/build。各自在專案根目錄以 Windows 的 python 或 Linux 的 python3 依序執行下列命令。原始紀錄在本機 `target/test-tools/t1-evidence/` 下各平台目錄。

| 命令（省略 Python） | windows | linux | 結果 |
| --- | --- | --- | --- |
| tools/test_tools.py -v | direct-win-tests.txt | direct-linux-tests.txt | Windows 5 項通過，略過 Linux 專用案例。Linux 6 項通過。涵蓋參數、清單、缺 Cargo、錯誤建置停止、埠占用及合成封包。 |
| tools/test.py run file --json | file-6_ot352w | file-sdc4ua0h | 各 5 項通過。 |
| tools/test.py run vfs --json | vfs-x3_h1w03 | vfs-gtbvaa7y | 各 1 項通過。 |
| tools/test.py run quick --json | quick-7ya8blsa | quick-9xxmy1hx | 建置及完整 66 項均通過，既有編譯警告仍在。 |

直接 Cargo 的四組紀錄依上方 Verification 順序為 windows/windows-direct-0.txt 至 -3.txt，Linux 在 target/test-tools/linux-direct-0.txt 至 -3.txt。結果與固定入口相符。指南範例執行 `python tools/test.py run trace --input FILE --json` 通過（target/test-tools/trace-ieospzyw）。故意破壞標頭但重算 CRC 的對照組正確指出 byte 0（trace-x_fjdn2t）。

### 交接驗證

Windows 的兩個隔離副本各產生 `python tools/test.py list --json` 和 `python tools/test.py run vfs --json`。後者以暫時的無效 RUSTFLAGS 產生真實失敗。授權只讀，兩個工作階段都從 AGENTS.md 找到 tools/README.md，從清單與結果選出 vfs，正確回報 cargo test --test vfs、exit 101、證據目錄與重跑命令。以 JSON 解析器核對輸出和 result.json。

- Codex CLI 0.179.0，gpt-6.3-astra，ephemeral。證據 codex-answer.txt，目錄 vfs-cslvv9md。
- Oh My Pi 19.8.14，Magnitude 本機 Muse-Glimmer-1.5-30B-Uncensored-RCO-10650M-IQ3_S_RCO.gguf，no-session、read。證據 omp-session.txt，目錄 vfs-xyv6kf1v。

交接驗證限讀取與判讀，執行測試由主工作階段負責。未測其他模型、模擬器或硬體。待使用者驗收後才開 PR。
