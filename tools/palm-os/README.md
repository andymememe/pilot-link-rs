# Palm OS 模擬器測試環境

本工具組供 Windows 與 Linux 重做 Palm OS 啟動、串列輸出和 Network HotSync 喚醒檢查。已執行的機型、平台與結果見 [M1 進度紀錄](../../doc/task/m1-palm-os-emulator.md)。

## 準備檔案與啟動

需要 Python 3、Chromium 系列瀏覽器、CloudpilotEmu 2.3.0 發布包與對應 ROM。以下命令從專案根目錄執行，將引號中的目錄換成當前主機上的實際路徑。把發布包及測試素材留在版本庫之外。[CloudpilotEmu 2.3.0 發布包](https://github.com/cloudpilot-emu/cloudpilot-emu/releases/tag/2.3.0)

| 官方發布檔案 | SHA-256 |
| --- | --- |
| `cloudpilot-emu-page-2.3.0.zip` | `8cc61b631108c75085b2c730a0e368c557e6b7a9f85e6edb2b7df994e328aa10` |
| `cloudpilot-emu-embedded-2.3.0.zip` | `32a3c245f105491ac6ed5619d004e240931b680b1e3a87c587c1b53e7e175bf7` |
| `cloudpilot-server-2.3.0-win-x64.zip` | `fc9c1f52ec0cb1a2bc49877bf7d299ea60be910c53ee9e2f99dc4f87ca4b9018` |
| `cloudpilot-server-2.3.0-linux-x64.tar.gz` | `6767171a0977832abe0adda69fb568ec268b18b00ede93a151e6387e5182eaf3` |

本機素材來源為 `G:\Reference\PalmOsTools`。WSL 內可經 `/mnt/g/Reference/PalmOsTools` 讀取同一份素材。

| 機型 | 來源目錄與映像 | ROM SHA-256 |
| --- | --- | --- |
| HandEra 330 | `Palm Emulators.all/Emulators.all/Handera/palmos352-en-handera330.rom` | `3ab421d2cdff39736289ce86d52a2319b1ac9d58f96b092b4e683caf2a506674` |
| Sony CLIÉ T615C | `Palm Emulators.all/Emulators.all/Sony Clie 320x320/ROMs/Sony_T615c.rom` | `89b45ae1e520eedb326b93d6262f72db8a97e375b30a8d52144cb6d5cca7a637` |
| Palm Tungsten T | `Palm Simulators.all/Simulators.all/Palm Tungsten T/enUS/TungstenT_enUS.rom` | `137902999dfa166742c1cc35f7f18c0c10eab1c72940feabdc0b7feffd07b1cb` |

啟動完整版。Windows 用 `python`，Linux 用 `python3`。

```sh
python tools/palm-os/serve.py "<解壓 cloudpilot-emu-page-2.3.0.zip 的目錄>"
```

在同一主機的瀏覽器開啟 `http://127.0.0.1:8087/cloudpilot-emu/`。在 Sessions 選 **+** 匯入 ROM，確認機型後儲存，進入模擬器並完成畫面上的初始設定。要建立可重設的基線時，對乾淨工作階段使用 **Save** 匯出 `.bin`，每次以這份副本開始測試。[工作階段匯出說明](https://github.com/cloudpilot-emu/cloudpilot-emu/blob/2.3.0/doc/debugging.md)

## 串列輸出

將 [serial.html](serial.html) 複製到嵌入版發布包中 `cloudpilot-emu.js` 所在的目錄，以 `serve.py "<該目錄>" --port 8088` 提供檔案。瀏覽 `http://127.0.0.1:8088/serial.html`，載入 ROM 或已完成初始設定的 `.bin`，等 Palm OS 啟動後開啟 HotSync。使用 **Local** 與 **Direct Serial**（HandEra 330）或裝置對應的串列連線方式，再點 HotSync 圖示。頁面會列印模擬器串列埠實際送出的十六進位資料，可用於查證 SLP 封包；測試頁未接上主機的 COM 或 tty。

## Network HotSync

在瀏覽器同一主機執行該平台的官方 `cloudpilot-server`，只監聽回環介面。Windows 可從 PowerShell 用完整路徑呼叫 `cloudpilot-server.exe`。如果更換網頁連接埠，代理程式的 `--trusted-origins` 必須與瀏覽器網址一致。

```sh
cloudpilot-server serve --bind 127.0.0.1 --insecure --trusted-origins http://127.0.0.1:8087
python tools/palm-os/net-wakeup.py
```

1. 在 CloudpilotEmu **Settings** 開啟 **Network redirection**，Proxy server 設為 `127.0.0.1`，按 **Test** 確認代理可達。
2. 在 Sony CLIÉ T615C 的 **System → HotSync** 開啟選單，將 **Modem Sync Prefs** 設為 **Network**。在 **Primary PC Setup** 將 **Primary PC Address** 設為 `127.0.0.1`，使用模擬器數字鍵盤輸入即可。
3. 回 HotSync 主畫面，選擇 **Modem**，若顯示 **Select Service**，開啟網路偏好設定後按 **Done** 使用目前的測試服務。按同步圖示，對照探針輸出的 **TCP connected** 與 **NetSync wake-up received**。
4. 探針只接收第一個喚醒封包，接著關閉連線，因此裝置會顯示同步失敗。要驗證完整握手或資料同步，需換成可回覆協定的 HotSync 對端，例如另行建置的 C 版 `pilot-xfer -p net:127.0.0.1 -l`。輪流使用 TCP 14238；若立即切換時顯示連接埠無法綁定，等上一個 TCP 工作階段結束再試。[原版 pilot-xfer 手冊](https://manpages.debian.org/unstable/pilot-link/pilot-xfer.1.en.html)

## Palm OS 5

將 Tungsten T 的整個 Simulator 應用程式目錄複製到隔離位置，保留 DLL、英文 ROM 與設定檔。修正副本 `palmsim.ini` 中的 `ROM=`，使其指向該副本中的 `enUS/TungstenT_enUS.rom`。從副本目錄啟動 `PalmSim.exe`。Windows 應用程式的啟動、Palm 畫面和 HotSync 結果分別記錄。Linux 可行性與 OS 5 實際傳輸結果以 M1 進度紀錄為準。
