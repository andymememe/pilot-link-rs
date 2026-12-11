# pilot-link 0.12.5 架構與 HotSync 原始碼導讀

以本機 `G:\Reference\pilot-link-0.12.5` 的 C 原始碼與標頭為準。以下以 Palm 發起連線、桌面執行 `pilot-xfer -l` 為主線，同時追蹤串列與 NetSync。文中的來源路徑相對於原版根目錄，後附函式或符號供搜尋。原版版本及相關檔案識別見 [M1.1 對照紀錄](task/m1.1-codegraph-architecture.md)。線上查閱可用 [Debian Sources 的 0.12.5-5 快照](https://sources.debian.org/src/pilot-link/0.12.5-5/)，其套件包含 Debian 修補。

## 元件與分工

| 元件 | 用途與相依關係 | 原版入口 |
| --- | --- | --- |
| 命令列工具與 conduits | 工具決定要列舉、擷取、備份、安裝或操作哪類資料。共用的 `libpiuserland` 處理連線與選項。工具利用 `libpisock` 送出 DLP 命令，備份／安裝再利用 Palm 檔案介面。 | `src/pilot-xfer.c` 的 `main`、`palm_list`、`palm_backup`，`src/userland.c` 的 `plu_connect`，`src/Makefile.am`。 |
| `libpisock` 的 socket 層 | 管理 Palm socket 的描述符、全域登錄、狀態、裝置與協定佇列。統一對工具提供 `pi_socket`、`pi_bind`、`pi_listen`、`pi_accept_to`、`pi_read`、`pi_write` 和 `pi_close`。 | `libpisock/socket.c`，`include/pi-socket.h` 的 `pi_socket_t`，`include/pi-source.h` 的 `pi_device_t`、`pi_protocol_t`。 |
| `libpisock` 的裝置後端 | 將統一操作轉成串列埠、TCP、USB 或 Bluetooth 的開啟、等待與位元組收送。USB 的通用層會使用建置時選定的 libusb 或平台後端。 | `libpisock/serial.c`、`unixserial.c`、`inet.c`、`usb.c`、`libusb.c`、`linuxusb.c`、`freebsdusb.c`、`darwinusb.c`、`bluetooth.c`，`libpisock/Makefile.am`。 |
| `libpisock` 的傳輸協定 | SLP（Serial Link Protocol）做訊框定界與校驗。PADP（Packet Assembly/Disassembly Protocol）在 SLP 之上做分段、重組、確認與重試。CMP（Connection Management Protocol）透過 PADP 協商串列連線。NET 自有訊框和交握。SYS 與 `syspkt` 用於系統／除錯協定路徑。 | `libpisock/slp.c`、`padp.c`、`cmp.c`、`net.c`、`sys.c`、`syspkt.c`。 |
| DLP | Desktop Link Protocol 把系統資訊、資料庫、記錄、資源、VFS 及同步結束等操作編成請求與回覆。相同的 DLP 命令可以由 PADP 或 NET 承載。 | `libpisock/dlp.c` 的 `dlp_exec`，`include/pi-dlp.h`、`include/pi-error.h`。 |
| Palm 檔案與應用資料 | `pi-file` 讀寫本機 PDB／PRC 格式，並透過 DLP 擷取或安裝裝置上的資料庫。應用資料 codecs 解讀記錄內容，例如行事曆、聯絡人、備忘錄與待辦事項。 | `libpisock/pi-file.c` 的 `pi_file_retrieve`、`pi_file_install`，`pi-header.c`，`calendar.c`、`contact.c`、`memo.c`、`todo.c` 等。 |
| `libpisync` | 在 `libpisock` 之上提供記錄層的合併與同步。以 `SyncHandler` 的桌面端回呼處理本地資料，再用 DLP 讀寫 Palm 資料庫。快速同步可讀裝置標記為已修改的記錄，慢速同步則走逐筆比對路徑。 | `libpisync/sync.c` 的 `sync_MergeFromPilot_fast`、`sync_MergeFromPilot_slow` 與 `sync_MergeToPilot_*`，`include/pi-sync.h`。 |
| 介面、建置與驗證資源 | `include/` 為 C 標頭。 `bindings/` 提供 Java、Perl、Python、Tcl 介面。 `tests/` 收錄資料編解碼與協定測試程式。 `doc/` 有手冊及 USB、除錯資料。 `configure.ac`、`m4/` 與 Makefile 決定建置功能，`popt/` 提供選項解析，`darwin/` 提供 macOS 封裝資源。 | 根目錄 `Makefile.am`、`src/Makefile.am`、`libpisock/Makefile.am`、`libpisync/Makefile.am`、`doc/man/pilot-xfer.1`。 |

`pilot-xfer --sync` 在 `main` 設定 `UPDATE | SYNC` 後呼叫 `palm_backup`。研究記錄級同步與衝突處理時，入口在 `libpisync/sync.c` 的 `SyncHandler` 與合併函式。研究 `pilot-xfer` 的目錄備份與更新策略時，從 `src/pilot-xfer.c` 的 `palm_backup` 追蹤。

## 裝置後端與協定堆疊

`pi_device_t` 提供 bind、listen、accept、connect、close 和產生底層 protocol 實例等裝置操作。`pi_protocol_t` 提供 read、write、flush、get／setsockopt 與自己的狀態。上層透過 `pi_protocol_next` 尋找下一層並呼叫它的讀寫回呼，接收時逐層取出自己的標頭與資料。

`pi_devsocket` 依連線名稱挑後端，例如 `serial:`、`usb:`、`net:`、`bluetooth:` 或 `bt:`。對 `PI_PF_DLP` 的被動 accept 路徑，後端呼叫 `pi_socket_init`，由 `protocol_queue_build` 先窺看輸入的啟動封包，再選擇 PADP／SLP 或 NET。它會辨識帶 SLP 簽名與標頭校驗的 PADP 喚醒，也會辨識帶 NET 標頭及部分無標頭的 NET 喚醒。串列與 USB 的 accept 同時有 CMP 和 NET 分支，因此追查裝置行為時，要同時記錄裝置後端和實際被選中的協定。主動發起的 `pi_connect` 會走另一條建置與交握路徑。定位於 `libpisock/socket.c` 的 `protocol_queue_build`、`pi_connect`，以及 `serial.c`、`usb.c`、`inet.c` 對應的 accept。

| 典型路徑 | 交握所用的命令佇列 | DLP 資料交換所用的一般佇列 |
| --- | --- | --- |
| 傳統 Direct Serial | CMP → PADP → SLP → 串列後端 | PADP → SLP → 串列後端 |
| TCP NetSync | NET → TCP 後端 | NET → TCP 後端 |
| USB 或 Bluetooth 裝置連線 | 依後端與啟動封包選出的 CMP 或 NET 路徑 | 依對應路徑經 PADP／SLP 或 NET 到裝置後端 |

命令與一般佇列各自建立 protocol 實例。`ps->command` 會影響按 level 查找 protocol 的結果。後端有時必須將協商結果寫進兩邊，例如 CMP 的 PADP 長封包旗標。讀 `socket.c` 時可對照 `protocol_queue_find`、`protocol_queue_find_next` 與 `pi_send`／`pi_recv`。後兩者的對外資料入口固定從一般佇列第一層呼叫讀寫。

## 一次 HotSync 怎麼跑

```mermaid
sequenceDiagram
    participant CLI as pilot-xfer
    participant Host as libpisock 桌面端
    participant Palm as Palm HotSync
    CLI->>Host: plu_connect 建立並等待 DLP socket
    Palm->>Host: 使用者按 HotSync，裝置喚醒或發起 TCP 連線
    Host->>Host: accept 並從輸入選擇協定堆疊
    alt 串列 PADP／SLP 路徑
        Palm->>Host: CMP 喚醒經 PADP／SLP 傳送
        Host->>Palm: CMP Init，必要時切換串列速率
    else TCP NetSync 路徑
        Palm->>Host: NET 喚醒
        Host-->>Palm: NET 交握第一個回應
        Palm->>Host: NET 交握下一筆訊息
        Host-->>Palm: NET 交握第二個回應
        Palm->>Host: NET 交握末筆訊息
    end
    Host->>Palm: DLP ReadSysInfo、OpenConduit
    CLI->>Host: palm_list 要求讀取資料庫清單
    loop 每批資料庫
        Host->>Palm: DLP ReadDBList
        Palm-->>Host: 資料庫資訊或 DLP 狀態
    end
    Host->>Palm: DLP AddSyncLogEntry
    CLI->>Host: pi_close
    Host->>Palm: DLP EndOfSync
    Palm-->>Host: 回覆，桌面端清理連線
```

1. **桌面開始等待。** `pilot-xfer` 解析 `-p` 或 `PILOTPORT`，`plu_connect` 依序呼叫 `pi_socket(PI_AF_PILOT, PI_SOCK_STREAM, PI_PF_DLP)`、`pi_bind`、`pi_listen`、`pi_accept_to`。在 TCP NetSync 路徑，`inet.c` 的預設 TCP 埠為 14238。對串列後端，accept 主要是等候 Palm 送來的輸入。
2. **Palm 喚醒，桌面端完成協定交握。** 串列路徑由 `pi_serial_accept` 呼叫 `cmp_rx_handshake`。CMP 讀取對端版本及速率，向相容裝置送 CMP Init，後端再依協商結果設定串列速率。NET 路徑由 `pi_inet_accept` 呼叫 `net_rx_handshake`，順序是收、送、收、送、收。對照 `net_tx_handshake` 可找到呼叫端三筆交握訊息的定義。TCP 建連、NET 喚醒、NET 交握完成是三個可分別觀察的事件。
3. **建立 DLP 作業所需的資訊。** `plu_connect` 在 accept 後呼叫 `dlp_ReadSysInfo`，傳送桌面支援的 DLP 版本並讀取 ROM／產品資訊。具備延伸回覆的裝置還會回傳 DLP 版本與最大記錄大小，原版把這些資訊記到 socket。然後 `plu_connect` 呼叫 `dlp_OpenConduit`，再由工具執行所選操作。
4. **交換 DLP 命令。** 以 `-l` 為例，`palm_list` 用 `dlp_ReadDBList` 取得一批資料庫資訊，從上一批的索引接續。 `dlp_request_write` 將命令、參數數量和參數內容編成位元組，經 `pi_write` 送到一般協定佇列。 `dlp_response_read` 經 `pi_read` 讀回回覆。 `dlp_exec` 核對命令並處理 Palm OS 回傳狀態，部分機型有明列的命令對應例外。
5. **結束工作階段。** `palm_list` 會呼叫 `dlp_AddSyncLogEntry`，然後回到 `main` 呼叫 `pi_close`。因此 `-l` 的資料庫操作是唯讀，但完整流程可能新增 Palm 端的同步日誌。對仍連線的非 SYS stream，`pi_close` 嘗試送出 `dlp_EndOfSync(sd, 0)`。成功後移除 socket、關閉裝置、銷毀協定佇列與釋放資源。 `dlp_EndOfSync` 可標記工作階段已結束，以免後續 close 再送一次。追蹤錯誤時，須檢查 DLP 結束狀態和 `pi_close` 的回傳值。

## 看封包時如何對照到原始碼

| 所在層 | 封包或狀態線索 | 建議追的程式 |
| --- | --- | --- |
| SLP | 10 位元組標頭，從 `be ef ed` 開始，含目的地、來源、類型、兩位元組長度、交易 ID 和標頭加總校驗。資料後接兩位元組 CRC-16，涵蓋標頭與資料。 | `include/pi-slp.h`、`libpisock/slp.c` 的 `slp_tx`、`slp_rx`。 |
| PADP | PADP 置於 SLP 資料內。一般標頭四位元組，包含類型、旗標及兩位元組長度或偏移，長格式擴充此欄位。 `FIRST`／`LAST` 區分分段邊界，接收端回 ACK。 | `include/pi-padp.h`、`libpisock/padp.c` 的 `padp_tx`、`padp_rx`。 |
| CMP | 位在 PADP 內的啟動命令，包含版本、旗標及 baud rate。交握完成後的 DLP 資料走一般佇列。 | `include/pi-cmp.h`、`libpisock/cmp.c` 的 `cmp_rx_handshake`、`cmp_init`。 |
| NET | 標頭六位元組，依序為資料類型、交易 ID、四位元組大端長度。接收程式略過 tickle，初始還處理特定無標頭的喚醒。TCP 是位元組流，應累積到完整標頭與宣告長度後才判斷訊框。 | `include/pi-net.h`、`libpisock/net.c` 的 `net_rx`、`net_tx`、`net_rx_handshake`。 |
| DLP | 上層追命令、參數與回覆狀態，底層追 SLP／PADP 或 NET 的交易 ID。主機端連線、逾時或壞封包錯誤，與裝置端回覆的 Palm OS 錯誤是不同的觀察值。 | `libpisock/dlp.c` 的 `dlp_exec`、`libpisock/socket.c` 的 `pi_palmos_error`，以及 `include/pi-dlp.h`、`include/pi-error.h`。 |

可以先從 [M1 的 HandEra 330、Sony CLIÉ T615C 與 Tungsten T 紀錄](task/m1-palm-os-emulator.md)選一條路徑。HandEra 的串列樣本適合對照 SLP 標頭和 PADP 層。Sony 的探針輸出適合對照 NET 喚醒。Tungsten T 的原版 `pilot-xfer -l` 則可作為已完成交握和 DLP 列舉的例子。原版的 `doc/README.debugging` 說明如何依層級開啟記錄。

本導讀的流程及欄位依 0.12.5 原始碼查證。圖中的交握說明是程式呼叫順序，已實測的機型與行為以 M1 紀錄為準。
