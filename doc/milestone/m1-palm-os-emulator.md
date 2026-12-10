# M1 事前實作計畫 — Palm OS 模擬器測試環境

狀態為已核准，核准日期為 2026-12-10。這份計畫涵蓋 主工作樹 status.md 所列的 M1 中的模擬器基線。規劃分支為 `codex/m1-palm-os-emulator`，起點為 `486012a`。依主工作樹的 `AGENTS.md`，執行與驗證證據見同名進度紀錄。

## 交付成果

- 從 Windows 與 Linux 可依同一份操作說明啟動第一批適用的 Palm OS 模擬工作階段，確認裝置型號、OS 版本與 HotSync 應用程式可開啟，並保存可重設的乾淨工作階段。
- 以一組支援 Network HotSync 的 68K ROM，從模擬器發起連線，分別在 Windows 與 Linux 上的測試對端記錄可辨識的 HotSync 握手資料。若 C 版 `pilot-xfer` 可在驗證環境建置，保留一次原版交互運作紀錄。TCP 連通、握手和完成同步各自以實際觀察記錄。
- 為之後的 SLP／PADP／CMP 實作保留 serial 測試路徑。先使用現有模擬器能力確認可否取得串列資料；優先驗證轉接可行性，並記錄 Windows／Linux 需要的環境。首輪驗收以模擬器啟動和一條可重做的 HotSync 握手為主。
- 本輪處理測試工具、配置與操作指引。Rust HotSync 功能開發、全部傳輸方式、所有機型的互通與實機驗收，留在各自的里程碑或後續擴充批次。

## 工具與首批驗證矩陣

從 `G:\Reference\PalmOsTools` 讀取既有素材，將工作階段與設定寫到隔離的本機測試目錄。模擬器的 ROM 路徑在本機配置，測試使用空白工作階段和合成資料。版本化文件記錄來源、相對路徑、版本和雜湊。

| 機型與初始素材 | Windows | Linux | 驗證內容 |
| --- | --- | --- | --- |
| HandEra 330，`palmos352-en-handera330.rom` | CloudpilotEmu | CloudpilotEmu | 啟動、核對 Palm OS 3.5.2、開啟 HotSync；測試嵌入版的 serial 介面。 |
| Sony CLIÉ T615C，`Sony_T615c.rom` | CloudpilotEmu | CloudpilotEmu | 啟動、由系統確認 OS 版本、開啟 HotSync；先以此機型驗證 Network HotSync，若素材的 HotSync 不支援此模式，改用已盤點且確認具備此模式的 68K ROM並記錄實際機型。 |
| Palm Tungsten T，`TungstenT_enUS.rom` 與對應的 `PalmSim.exe` | 本機 Palm OS Simulator | 評估 Windows 版 Simulator 能否在 Linux 環境執行 | 啟動、核對 OS 5 的確切版本、開啟 HotSync，查證 CradlePort 或 TCP 串列模式是否能交付 HotSync 資料。Linux 結果及兩平台的 OS 5 握手沒有證據時標為未驗證。 |

CloudpilotEmu 的官方文件列有 HandEra 330 與 Sony T650C 系列，Sony T615C 的 ROM 相容性仍以實際載入驗證。OS 5 支援的 Tungsten E2 和本機 Palm OS Simulator 的 Tungsten T 使用不同的 ROM；CloudpilotEmu 現有的網路及嵌入 serial 路徑適用於 OS 4 及更早版本，不能拿來宣告 OS 5 HotSync 已驗證。Palm OS 1／2 的測試素材與連線方式尚待盤點，已有 Palm OS 6 Simulator 素材可供日後單獨評估。[支援機型](https://cloudpilot-emu.github.io/) · [串列介面](https://cloudpilot-emu.github.io/embedded/) · [Network HotSync 文件](https://github.com/cloudpilot-emu/cloudpilot-emu/blob/master/doc/networking.md)

## 核准後的執行與驗證

1. 採用官方發布的 CloudpilotEmu 固定版本，在本機提供可供兩個 OS 重做的瀏覽器啟動方式。Windows 先使用既有瀏覽器；Linux 驗證需以 Linux 環境執行，紀錄是 Debian WSL 或其他 Linux 主機。若需要代理程式，測試端點綁定回環介面。
2. 逐列載入現有 ROM，保存各自的乾淨測試工作階段。掌上端設定使用隔離的測試名稱。確認現有 Palm OS Simulator 的設定、啟動參數及可能的串列路徑。
3. 擷取握手與失敗案例，驗證可區分連線成功、逾時及中斷。若使用 C 版原版工具，從參考碼另外建置或使用已查證的版本，並記錄版本、平台與觀察結果。
4. 撰寫操作指引與對照表，列出啟動方式、連接埠、ROM 來源、啟動／握手／同步結果及限制。依專案規則執行本機 `cargo test` 與 Windows／Linux 建置，將各段驗證與進度記在 `doc/task/m1-palm-os-emulator.md`，再隨實作分段提交與推送。
5. 交付時以驗收矩陣為準。若某個必要組合無法執行或沒有成功證據，保留為未驗證；若要改變首批機型或傳輸路徑的驗收範圍，先提交修訂讓使用者核准。
