# 威脅模型（零信任，2026-12-23）

前提：假設一切防禦終將被突破、建置環境與部署平台不可信、攻擊成本為零。本表每行：威脅 → 對應防線（證據）→ 殘餘風險（誠實列出）。

| 威脅 | 防線 | 殘餘風險 |
|---|---|---|
| 文章內容含惡意 HTML／script | esc 先逸出再白名單重引入；check 拒 script 標籤與 `on*` 屬性；產出 CSP `script-src 'none'`；md 渲染器有種子 fuzz 不變量測試（2000 案例：無 script/handler/協定相對連結、輸出標籤皆在白名單）。唯一例外 `verify.html`：check 跳過其掃描，因為它是全站唯一含 WASM 的頁面，靠頁內 Merkle proof＋釘選於 WASM 的簽章公鑰驗根（伺服器竄改該頁時，proof 與簽章皆無法自洽；其 `_headers` 區塊另有專用 CSP） | 解析器本身的未知誤差（無覆蓋率引導 fuzz，見工單 002） |
| 連結穿越（`../../`、admin 路徑） | url_ok 政策＋resolve_href 根目錄下界＋目標存在性；`<link>` 只能指向唯一的站內 CSS | 外部 https 連結只驗 host 形狀（政策明示） |
| dist 被竄改（加頁、刪頁、改字） | SHA256SUMS＋Ed25519 簽名＋EXPECTED 雙射＋check 重算比對；sign 前先刪舊 `.sig` 並跑結構檢查（ssh-keygen 對既有 `.sig` 的覆寫提示在非互動 stdin 下會靜默 exit 0 不寫檔，2026-12-23 實測根因） | 簽署私鑰外洩（輪替程序未文件化，見下）；`--unsigned-ok` 路徑不驗簽（顯式旗標） |
| 建置環境漂移（日期、路徑、工具鏈） | 日期嚴格 YYYY-MM-DD 強制、CA derivation、工具鏈單一真相＋日期全等斷言 | 尚未在 GitHub CI 實跑（待推送驗證） |
| 供應鏈（工具鏈、CI 腳本） | elan／verus／kani 與 action 釘版＋雜湊；CI 唯讀權限；零依賴主站 | GitHub runner 預設工具為信任根（rustup 自動補齊行為未實測於 GH） |
| 部署平台忽略 `_headers` | 部署閘門 `verify-deploy.py`（已實作，部署後執行） | 目前無部署，CSP/HSTS 僅為檔案層宣稱 |
| 解析器／渲染器對敵意輸入 panic | 大小與行數上限、checked_add 配置器、CJK／段落邊界測試 | 無系統性 fuzz；`md_to_html` 對任意輸入的良構性未證明 |
| 私鑰外洩 | 私鑰不入庫、`allowed-signers` 釘選 | 輪替與撤銷流程未文件化；歷史 commit 若含私鑰需視為已洩（目前查無） |
| 瀏覽器端攻擊（點擊劫持、MIME 嗅探） | `frame-ancestors 'none'`、`nosniff`、CORP（_headers 層） | 平台不套用標頭時失效（同部署行） |
| 審計者／維護者被假宣稱誤導 | 宣稱矩陣（等級對應證據，`claims.toml`＋`./site claims` 已實作）、mutation score（nightly 基線進行中）、verify-all 報告簽名 | 矩陣以 expires 棘輪防漂移 |

範圍外：瀏覽器本身漏洞、CA／TLS 基礎設施、讀者機器安全。
