# M1 執行紀錄 — Palm OS 模擬器測試環境

- 2026-12-10，使用者核准 [實作計畫](../milestone/m1-palm-os-emulator.md)。分支以 `486012a` 為底，主工作樹的未提交變更未帶入。
- 已定位 HandEra 330、Sony CLIÉ T615C、Tungsten T 與候選 Tungsten W 的本機素材。已將測試用副本和 emulator 套件放在 Windows 使用者的本機目錄。
- Windows GNU 以 Rust 1.100.1 執行 `cargo test --offline` 通過，單元及文件測試皆為 0 筆。Linux、裝置啟動和握手尚待驗證。
- 既有 Debian WSL 為 Debian 10，預設套件庫已移除其 Release。瀏覽器驗證改用獨立的 Debian trixie WSL 環境；保留原 Debian 的套件來源。
