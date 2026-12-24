# 架構分層與單一真相源（2026-12-23 定案，尚未全部實作）

## 分層（由內到外）

1. **政策層（policy.ncl，規劃中）**：標籤／屬性 allowlist、slug 文法、URL 形式、header 集合、預算、設計 token。以 Nickel contracts 強制形狀，匯出 JSON 供生成器消費。唯一可手寫的政策來源。
2. **生成層**：由 policy.ncl 的匯出與 Lean 證明產出 Rust 常數表、差分向量、README 宣稱表；比對測試保證生成物與版控一致（模式同 `gen_verify.py` 的生成＋`--check`）。
3. **渲染層**：`main.rs` 的 markdown→HTML（先逸出再白名單重引入）、`display-build` 的光柵排版。
4. **檢查層**：`check_inner`（掃描器、連結解析、完整性雙射）、`./site claims`（規劃中：讀 claims.toml 逐條重跑命令，宣稱等級 > 證據等級即 exit 1）。
5. **證明層**：Lean（esc/url/slug/RLE 模型＋公理釘選）、Verus（esc_char 生成檔）、Kani（esc_char 表、slug 政策）。
6. **發行層**：Nix CA derivation（內容身分）、`verify-all`（全鏈報告＋簽名）、`verify-deploy.py`（規劃中：線上標頭與簽章核對）。

文件分層：`docs/` 只放帶日期或主題的決策與快照（design-system、threat-model、本檔、verify 報告）；活的宣稱在 README 矩陣；工單在 `orders/plan/`。

## 真相源格式決策（2026-12-23 修訂，查證後）

查證結果：純 Rust 的 CUE 實作（cue-rust 0.2.0）2026-06 才發佈、採用極小，官方 Rust API 仍是未完成的 umbrella issue；cue-rs 綁定仍需 Go 工具鏈建置。抄 cue-rust 子集自搓的問題在於 CUE 的統一語意（格、合併、默認值）_subtle_，子集實作會在邊界靜默走樣，成本以週計，不值。

**定案（分層）**：
- **宣告層用 Nickel**（`policy.ncl`）：本身就是 Rust 實作的單一二進位（Nix 可取得），有漸進型別與 contracts 可在匯出時強制形狀（如 port 範圍、清單元素型別），匯出 JSON/TOML 供生成器消費。它只在建置期存在，不進主站 Runtime 依賴，零依賴的出貨二進位不受影響。
- **語意層用 Lean**：URL／slug／日期／RLE 的分類與性質在 Lean 定義並證明（iff 分類定理、resolve 不逃根），這是「形式化等級真相」真正該住的地方——config 語言的 contracts 是執行期檢查，Lean 是證明。
- **生成層**：Rust 生成器讀 Nickel 匯出的 JSON 與 Lean 的證明輸出，產出 Rust 常數表、差分向量、README 宣稱表；比對測試保證生成物與版控一致。

TOML 僅保留給工具鏈與工單等非政策設定，不再是政策真相源。

## 下一級工程（工單 002，依序）

1. **突變分數**：以 Rust 測試內的 dist 突變矩陣（現有 9 案例起步）輸出 mutation score，納入 verify-all；check 從「形狀檢查」升級為可量化分數。
2. **掃描器狀態機證明**：`scan_html` 已抽為純函數並有表驅動單元測試（14 案例）＋端到端篡改矩陣；Lean WellFormed 文法證明仍待做（接受 ⟹ 無 script／handler／註解、屬性 ⊆ allowlist）。
3. **resolve_href containment（已完成 2026-12-23）**：Lean 證 `resolveSegs_no_dotdot`／`resolvePath_sound`（結果段落永不含 `..`），並以 11,718 筆窮舉差分向量綁定 Rust 實作。urlOk true 集合的 iff 分類定理仍待做（同為下項）。
4. **RLE 有界證明（已完成）**：Kani harness `rle_decode_bounded` 實跑 SUCCESSFUL；隨機往返＋任意位元組解碼不 panic 的屬性測試在 display-core。Lean RLE roundtrip 模型與 Rust 語意差異（fuel vs dst 長度、encode 歸屬 display-build）仍待在宣稱矩陣註明或刪除。
5. **claims engine**：`claims.toml`（每條：id、level、command）＋`./site claims` 執行並核對等級；README 表由它輸出。
6. **policy.ncl 生成鏈**：政策常數抽出，生成 Lean／Rust／README 片段，比對測試防漂移。

## 簽名 VM（借用 oikos，2026-12-23 定案待 oikos 端補 secret volume）

查證 oikos 現況（`~/src/active/oikos`）：task 是 firecracker microvm（erofs store、無網路、`microvm.interfaces == []` 已斷言），workspace 由 Nix derivation 固定 staging，輸出走 `/oikos-out` volume；**沒有 secret 注入機制**——私鑰若放進 workspace 會進 Nix store，不可接受。

我方已落地：`tasks/sign.nix`（task 定義：guest 內以 `/run/secrets/signing.key` 簽名、sig 複製到 `/oikos-out`；command 先檢查 guest 內有 ssh-keygen，缺則 exit 127）、`sign-via-oikos.nu`（宿主 staging＋runner 呼叫＋驗簽，runner 不存在時明確拒絕）。guest 簽名需要 ssh-keygen 可用——oikos erofs store 是否含 openssh 未確認，VM 端尚未實跑（誠實標示）。宿主預設簽名是 ssh-keygen（先刪舊 `.sig` 再簽，見 threat-model）。

oikos 端待補的最小變更：task 支援 optional read-only secret volume（宿主 secret 目錄以 root 擁有 0600 掛入 `/run/secrets`）。本機非 NixOS 宿主、runner 未安裝，故 VM 端到端尚未實跑。

## 已完成（本輪）

- `<link>` href 政策（只能指向唯一的站內 CSS）、EXPECTED 雙射、日期嚴格 YYYY-MM-DD 強制（無回退）、首頁按日期新→舊排序、CJK 段落無縫接續。
- Damage 型別刪除（runtime 的列切片才是真實效能機制，見 display-core）。
