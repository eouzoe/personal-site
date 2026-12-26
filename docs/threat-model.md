# 威脅模型（零信任，2026-12-23）

前提：假設一切防禦終將被突破、建置環境與部署平台不可信、攻擊成本為零。本表每行：威脅 → 對應防線（證據）→ 殘餘風險（誠實列出）。

| 威脅 | 防線 | 殘餘風險 |
|---|---|---|
| 文章內容含惡意 HTML／script | esc 先逸出再白名單重引入；check 拒 script 標籤與 `on*` 屬性；產出 CSP `script-src 'none'`；md 渲染器有種子 fuzz 不變量測試（2000 案例：無 script/handler/協定相對連結、輸出標籤皆在白名單）。唯一例外 `verify.html`：check 跳過其掃描，因為它是全站唯一含 WASM 的頁面，靠頁內 Merkle proof＋釘選於 WASM 的簽章公鑰驗根（伺服器竄改該頁時，proof 與簽章皆無法自洽；其 `_headers` 區塊另有專用 CSP） | 解析器本身的未知誤差（無覆蓋率引導 fuzz，見工單 002） |
| 連結穿越（`../../`、admin 路徑） | url_ok 政策＋resolve_href 根目錄下界＋目標存在性；`<link>` 只能指向唯一的站內 CSS | 外部 https 連結只驗 host 形狀（政策明示） |
| dist 被竄改（加頁、刪頁、改字） | SHA256SUMS＋Ed25519 簽名＋EXPECTED 雙射＋check 重算比對（Merkle 層僅供 verify.html 單頁自驗，不計入完整性防線）；sign 前先刪舊 `.sig` 並跑結構檢查（ssh-keygen 對既有 `.sig` 的覆寫提示在非互動 stdin 下會靜默 exit 0 不寫檔，2026-12-23 實測根因）；ssh-keygen 由 PATH 解析且拒絕群組/其他人可寫的檔案與祖先目錄，principal 讀自 allowed-signers | 簽署私鑰外洩（見私鑰行）；`--unsigned-ok` 路徑不驗簽（顯式旗標，真實性僅來自簽章） |
| 建置環境漂移（日期、路徑、工具鏈） | 日期嚴格 YYYY-MM-DD 強制、CA derivation、工具鏈單一真相＋日期全等斷言；CI repro 兩腿（ubuntu-24.04 nix 與 rustup）實跑中 | 本機與 CI 的絕對路徑字串差異靠 repro 比對抓，不保證所有環境位元組全等 |
| 供應鏈（工具鏈、CI 腳本） | elan／verus／kani 與 action 釘版＋雜湊；CI 唯讀權限；零依賴主站 | GitHub runner 預設工具為信任根（rustup 自動補齊行為未實測於 GH） |
| 部署平台忽略 `_headers` | 部署閘門 `verify-deploy.py`（已實作，部署後執行） | 目前無部署，CSP/HSTS 僅為檔案層宣稱；`_headers` 僅 Cloudflare Pages／Netlify 等平台解析，其他平台（GitHub Pages 等）會靜默丟棄所有標頭，換平台必須先用該閘門實測 |
| 舊版重放（rollback） | 無（設計限制） | 簽章只綁內容、不綁序號或時間；能同時替換 dist＋sig 者可重放任何舊合法版本。瀏覽器端無可信的單調參照，靠簽章本身無法防。接受殘餘：部署流程以 `verify-deploy.py` 將線上 SHA 對到本機剛簽署的 dist 才算部署完成，歷史版本由 git tag 保存；內容本身無時效敏感資訊 |
| 解析器／渲染器對敵意輸入 panic | 大小與行數上限、checked_add 配置器、CJK／段落邊界測試 | 無系統性 fuzz；`md_to_html` 對任意輸入的良構性未證明 |
| 私鑰外洩 | 私鑰不入庫、`allowed-signers` 釘選 | 單金鑰仍為主要殘餘。生命週期：私鑰離線保存（本機 `~/.config/personal-site/`、0600、不進任何版控與雲端同步）；輪替＝產生新金鑰對→`allowed-signers` 加入新 principal 行→以新鑰重簽並部署→確認線上驗證通過後移除舊行；撤銷＝立刻移除該行並以新鑰重簽部署（舊版 dist 仍可用舊鑰驗證，撤銷只向前生效）；WASM 內釘選公鑰須與 `allowed-signers` 同步更新（`wasm_pinned_pubkey_matches_allowed_signers` 測試保證一致）；雙金鑰並行與備援金鑰未建置；歷史 commit 若含私鑰需視為已洩（目前查無）。發布流程：本機 build＋sign＋next-chain 後將 dist.tar.gz 上傳為該 tag 的 draft release 附件並以 SSH 格式簽署 tag（git tag -s），CI 驗 tag 簽章、下載附件、跑完整簽章 check 與 generation 對 LEDGER 單調性，通過才解除 draft 並附 SBOM/provenance；unsigned dist 不經 CI 發布 |
| 瀏覽器端攻擊（點擊劫持、MIME 嗅探） | `frame-ancestors 'none'`、`nosniff`、CORP（_headers 層） | 平台不套用標頭時失效（同部署行） |
| 審計者／維護者被假宣稱誤導 | 宣稱契約（`claims.toml` 每條綁 evidence 指令＋期望 exit code，`./site claimcheck` 執行核對；指令字串唯一定義在 claims.toml，其他 job 跑其超集閘門）、dist 篡改矩陣（mutation ledger）、nightly cargo-mutants 基線 | claimcheck 的 cmd 切分以空白為界，不支援引號參數；超集 job 與 claim 指令的涵蓋關係靠 claimcheck 本身驗證 |

| display demo／WASM 供應鏈 | verify-wasm 公鑰釘選（見文章行） | 「零依賴」僅適用根 crate 生成器；display workspace 依賴 wasm-bindgen 等，屬不同信任等級；demo 為未部署展示原型，其 page.rle/palette 無完整性綁定，僅本機展示 |

範圍外：瀏覽器本身漏洞、CA／TLS 基礎設施、讀者機器安全。
