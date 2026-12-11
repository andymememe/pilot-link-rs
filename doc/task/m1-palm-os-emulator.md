# M1 執行紀錄 — Palm OS 模擬器測試環境

- 2026-12-10，使用者核准 [實作計畫](../milestone/m1-palm-os-emulator.md)。分支以 `486012a` 為底，主工作樹的未提交變更未帶入。
- 已定位 HandEra 330、Sony CLIÉ T615C、Tungsten T 與候選 Tungsten W 的本機素材。已將測試用副本和 emulator 套件放在 Windows 使用者的本機目錄。
- Windows GNU 以 Rust 1.100.1 執行 `cargo test --offline` 通過，單元及文件測試皆為 0 筆。Linux、裝置啟動和握手尚待驗證。
- 既有 Debian WSL 為 Debian 10，預設套件庫已移除其 Release。瀏覽器驗證改用獨立的 Debian trixie WSL 環境；保留原 Debian 的套件來源。

- 已新增 [可重做的啟動與測試指引](../../tools/palm-os/README.md)，以及僅監聽回環介面的 web 伺服器、串列觀察頁與 NetSync 喚醒探針。
- Windows Edge 載入 HandEra 330 和 Sony CLIÉ T615C 映像，兩者可開啟 HotSync，嵌入版提供 serial 介面。Sony 會話確認為 OS 4.1；以 CloudpilotEmu 2.3.0 代理連到 Windows 探針，實際收到 transaction 0xff 的 22 位元組喚醒資料，開頭為 90 01。探針結束後 Palm 如預期提示同步失敗，完整同步待驗證。
- Linux Debian 13 WSL 的 Chromium 156 已可啟動 Sony CLIÉ T615C 並呼叫 HotSync。HandEra 330 可載入 ROM，但從初始設定狀態以 API 直接叫用 HotSync 觸發模擬器 assertion，需完成設定後重查。
- Rust 1.100.1 已在 Windows GNU 和 Debian Linux 通過建置與 cargo test；分支兩個測試套件均為 0 筆。已用合成資料驗證 NetSync 探針的有／無標頭格式、截斷、無效標頭與接收逾時。

## 2026-12-10 驗證結果

| 機型及路徑 | Windows | Linux |
| --- | --- | --- |
| HandEra 330、Direct Serial | Edge 完成校正、開啟 HotSync，收到 SLP 封包 | Debian 13 WSL Chromium 完成校正、開啟 HotSync，收到同樣的 SLP 封包 |
| Sony CLIÉ T615C、Palm OS 4.1、NetSync | Edge 連到 Windows 回環探針，收到第一個 NetSync 喚醒封包 | Debian 13 WSL Chromium 連到 Linux 回環探針，同樣收到喚醒封包；原版 C 版 pilot-xfer 0.12.5 成功查詢 24 個資料庫，退出碼 0 |
| Tungsten T、Palm OS 5 Simulator | 程序建立視窗並載入 TungstenT_enUS.rom。視窗仍停在 powered off 畫面，OS 版本畫面與 HotSync 未驗證 | Debian 環境未裝 Wine，未啟動此 Windows Simulator，尚未驗證 OS 5 |

- HandEra 330 完成初始設定後，前次直接叫用 HotSync 所遇到的 assertion 未再出現。雙平台可觀察到 SLP 簽名 be ef ed，含 type 02 的封包。這次 serial 觀察止於模擬器送出的位元組，尚未連上主機 COM／tty。
- Sony 連線的 transaction 為 0xff，payload 為 90 01 00 00 00 00 00 00 00 20 00 00 00 08 02 00 00 00 00 00 00 00。設定過的 sony-t615c-configured.bin 已匯出，並在 Windows 嵌入版重新載入驗證；映像保存在本機 fixtures 目錄。
- 以暫存原版來源執行 configure --enable-conduits --with-included-popt --without-bluez --without-libpng --without-java --without-perl --without-python，依序建置 popt、libpisock 與 src/pilot-xfer。Debian 13 GCC 14 需要將原版既有的 incompatible-pointer-types、implicit-function-declaration 和 int-conversion 診斷由錯誤降回警告。原版參考目錄未更動。執行 pilot-xfer -p net:127.0.0.1 -l，確認 Linux 回環上能完成握手後進行 DLP 資料庫列舉。
- 本輪已驗證列出的 68K 測試路徑。Tungsten T 的完整啟動與傳輸仍未驗證，里程碑驗收尚未完成。

## 2026-12-11 Tungsten T 重現與驗收證據

| 項目 | Windows | Linux |
| --- | --- | --- |
| 模擬器與版本 | 原生 32 位元 Palm OS Simulator，`TungstenT_enUS.rom`。Info 確認 Palm OS 5.0 | Debian 13.8 WSL x86_64、Wine 10.0 32 位元 prefix、Xvfb；同一個 ROM，Info 確認 Palm OS 5.0 |
| 啟動對照 | 各自使用乾淨副本。保留 `UseHostBatteryInfo=1` 或改為 `0`，按 Esc 後都可重現關機畫面。兩種設定下 **Reset → Soft** 都能進入校正或偏好設定；完成校正後可開啟 HotSync | 使用者授權後接受首次執行的 PalmSource 評估授權。**Reset → Soft** 可讓停在關機畫面的模擬器回到校正畫面；校正後進入應用程式主畫面。後續閒置關機可用 F1 喚醒 |
| Network HotSync | 啟用 NetLib 重導，Palm 顯示 `HotSync operation complete`；透過 localhost 轉送至 WSL 原版對端，列出 46 個資料庫，退出碼 0 | 已啟用 NetLib 重導，對端在 Linux 回環上列出 48 個資料庫，退出碼 0。Palm 顯示 Network HotSync 4.0 的清理畫面 |

- 兩個 HotSync 測試均使用 `pilot-xfer -p net:127.0.0.1 -l`。兩份工作階段分別初始化，列舉數量依各自資料庫內容而異。這項驗證涵蓋連線、握手與 DLP 唯讀列舉；OS 5 串列與資料寫入仍未驗證。
- 電池資訊設定的對照排除了它是此症狀的必要條件。已找到可重做的恢復方法；舊版模擬器在初始關機畫面忽略 Esc 的內部原因仍未確認。
- Windows GNU 以 Rust 1.100.1 重跑 `cargo build --offline` 與 `cargo test --offline`，均通過。測試數仍為 0。Linux 沿用本 M1 同一份 Rust 原始碼與清單的 Rust 1.100.1 建置及 `cargo test` 成功紀錄，本輪變更為測試操作指引與進度文件。
- 核准矩陣的 HandEra 330、Sony CLIÉ T615C 與 Palm Tungsten T 已具備上述啟動及其對應傳輸證據。M1 技術驗證完成，待使用者驗收。
