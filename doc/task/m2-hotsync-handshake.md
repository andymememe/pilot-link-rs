# M2 進度與驗證紀錄

使用者核准 [M2 實作計畫](../milestone/m2-hotsync-handshake.md)及其中的 Direct Serial、驗證矩陣與路徑範圍。起始點為 `cd667968f7adfc7a1c8d56a1e8ba952eb5b1aa88`，`codex/m2-hotsync-handshake` 分支。規劃前未追蹤項目記在計畫中。實作前只有規劃文件屬於本輪待提交差異。規劃 validator 檢查一條核准路徑及一份計畫，無發現。

| 階段 | 狀態 |
| --- | --- |
| Phase 01 串列橋接與原版對照 | Debian 原版對照已通過。Windows 虛擬 COM 待驗證。 |
| Phase 02 Rust Direct Serial 交握 | 進行中。 |

## Phase 01 串列橋接與原版對照

- Debian 13.8 WSL2、Chromium、CloudpilotEmu 2.3.0 與 HandEra 330／Palm OS 3.5.2。`python3 -B tools/palm-os/serial-bridge.py <測試目錄> --port 8096 --trace` 建立 `/dev/pts/2`。ROM 沿用 M1，SHA-256 `3ab421d2cdff39736289ce86d52a2319b1ac9d58f96b092b4e683caf2a506674`。
- 驗證 `pilot-xfer -p serial:/dev/pts/2 -l` PASS。從 Palm 的 Local／Direct Serial 發起，原版 0.12.5 完成 12 個測試資料庫的唯讀列舉。原版 CMP 交握使用 SLP 交易 `ff`，交握片段以十六進位列於下表。原版後續的 DLP 流程僅為確認 Palm 接受主機交握的參考。
- Windows `pnputil /enum-devices /class Ports /connected` 與 `HKLM:\HARDWARE\DEVICEMAP\SERIALCOMM` 只列出實體 PCIe／Bluetooth COM 埠。尚未確認現有虛擬 COM 配對。Windows HandEra 330 雙向橋接及 Rust 模擬器連線為 `UNVERIFIED`。

| 方向 | 交握封包 |
| --- | --- |
| Palm → 主機 CMP Wake | `be ef ed 03 03 02 00 0e ff af 01 c0 00 0a 01 00 01 02 00 00 00 01 c2 00 86 b1` |
| 主機 → Palm PADP ACK | `be ef ed 03 03 02 00 04 ff a5 02 c0 00 0a 1a 85` |
| 主機 → Palm CMP Init | `be ef ed 03 03 02 00 0e ff af 01 c0 00 0a 02 80 01 02 00 00 00 01 c2 00 88 cc` |
| Palm → 主機 PADP ACK | `be ef ed 03 03 02 00 04 ff a5 02 c0 00 0a 1a 85` |
