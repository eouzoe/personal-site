# 設計系統（檔案室）

狀態：token 與版面數值來自 `main.rs` 的 `CSS` 常數（唯一真相，2026-12-23 核對）；標「已強制」者由 `./site check` 驗證，標「規劃」者尚未實施，不假裝完成。

## Token（不複製數值）

所有色票、字級、行高與寬度只存在於 `main.rs` 的 `CSS` 常數（單一真相）；本檔不重抄數值，需要時直接讀該常數。語意分工：紙色底、墨色內文、深綠灰次級、黃銅邊線、藍綠連結、紫已訪；serif 內文、mono 只用於日期／印章／code 的登記 register。

版式規則（現行）：左對齊、無置中標題、邊距大於內文寬（檔案室留白）、footer 為雙線分隔的登記欄（stamp＋meta＋回 index 連結，首頁不自我連結）。

## 已強制（check 實際驗證）

- 對比度：body／meta／stamp 三組前景背景比值 ≥ 4.5（直接讀 dist 的 CSS 檔計算，未達標紅燈）。【已強制】
- 每頁恰一份外部 CSS 且 SRI 相符；頁面不含 script、handler 屬性、HTML 註解。【已強制】
- 標籤白名單與屬性白名單、閉合配對、href 解析後必須存在且不逃出根目錄。【已強制】

## 規劃（未實施，列入工單 002）

- tokens.css 化：把 CSS 常數抽成 CSS custom properties 並由 `policy.ncl` 生成（見架構文件）。
- 標題階層不得跳級、每頁 `<time datetime>`、深色模式（`prefers-color-scheme` 對應 token 組）、`::selection`、`@page` 細節。
- 內文行長上限（以 CJK 字計）寫入 check。

## 列印

`@media print`：白底、取消寬度上限。其餘列印樣式（避免區塊切斷）待補。
