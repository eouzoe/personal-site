# personal-site

純文字靜態個人網站（zero-JS，見下方宣告範圍）。建置與驗證指令見 AGENTS.md「驗證指令」節。

宣告範圍：主站管線（`main.rs` → `dist/`）是 zero-JS、不含 WASM；樣式為同源外部 CSS，首次造訪共兩個請求（HTML＋CSS），之後 CSS 走 immutable 快取。
`display/` 是獨立的 Wasm 顯示原型，與主站並存但不互相引用，
不得搬入 `dist/`（會破壞主站 CSP 的 `script-src 'none'` 宣稱）；
倉庫層級因此不是「全倉 zero-JS」，只是主站產出是。

## 本機建置

    nix-build --extra-experimental-features 'nix-command ca-derivations' site-package.nix
    # 或用 Cargo（profile 與 Nix 配方同源，工具鏈見 rust-toolchain.toml）：
    cargo build --release
    ./target/release/site
    SIGNING_KEY=/path/to/key ./target/release/site sign
    ./target/release/site check

簽名與驗證都使用 ssh-keygen（路徑由 SSH_KEYGEN_BIN 決定，預設 PATH 搜尋）；
`./site sign` 會先跑結構檢查、刪除既有 `.sig` 再簽名（ssh-keygen 對既有 `.sig` 的覆寫提示在非互動環境會靜默跳過）。
此變數只應指向可信二進位，Nix 沙箱內無法由訪客設定。金鑰必須未加密。

## 本機預覽

    python3 -m http.server 8000 -d dist --bind 127.0.0.1

## display 原型（獨立，不進 dist/）

新 clone 一鍵建置（來源在 `display/demo/`，SRI 由腳本計算，字型已 vendored 在 `display/assets/`）：

    python3 display/build_demo.py
    python3 display/serve.py
    # 開 http://127.0.0.1:8736/demo.html

需要 `wasm-bindgen` 在 PATH（版本須與 display-runtime 相容）；字型可用
`FONT_SERIF`／`FONT_MONO`／`FONT_DISPLAY` 覆寫，缺失時錯誤訊息會列出可選路徑。
建置需 rustup 環境（`rust-toolchain.toml` 已宣告 `wasm32-unknown-unknown` target，
rustup 會自動補齊）；Nix dev-shell 的 fenix 工具鏈只有 host target，不要在 nix-shell 內跑。

## 宣稱矩陣（哪一層保證什麼）

| 宣稱 | 等級 | 依據（可重跑） |
|---|---|---|
| esc 特殊字元表 | tested | Rust 單元測試 + Verus 生成檔證明（`formal/gen_verify.py --check` 後 `verus formal/verify.rs`） |
| esc 完整輸出 | proven（Lean） | `esc_safe` 定理 + 差分向量 |
| url 政策與路徑解析 | tested | Lean `urlOk` 三定理＋`resolveSegs_no_dotdot` 根目錄逃逸證明＋128 條 ASCII 窮舉差分向量＋11,718 筆 resolvePath 窮舉差分 |
| slug 政策 | tested | Kani `slug_policy`（本機與 nightly/canary CI 執行，見 docs 快照）+ Lean `validSlug_chars` |
| 頁面結構與完整性 | checked | `./site check`（掃描器 + EXPECTED + 簽名） |
| 建置可重現 | checked | Nix CA derivation 刪產出強制重建比對（本地實跑得到同一路徑；CI fast job 已設定，待推送 GitHub 後首次觸發驗證） |
| dist 內容真實性 | signed | SHA256SUMS + Ed25519 簽名（`allowed-signers` 釘選；SRI 同用 SHA-256） |

未達等級的宣稱不在此表：VM 完整建置未跑畢、正式部署未定（無網域，security.txt 維持模板）。

第三方複驗：`./verify-all` 一鍵重跑全鏈並印出每步的 exit code 與輸出雜湊；
設 `SIGNING_KEY` 可對報告簽名。Kani 較慢，`VERIFY_SKIP_KANI=1` 跳過並在報告標示 SKIP。

文件索引（`docs/`，依賴的事實以程式碼與測試為準，文件僅記錄設計當下的想法）：設計系統見 `docs/design-system.md`、威脅模型見 `docs/threat-model.md`、架構與真相源決策見 `docs/architecture.md`、最近一次完整驗證報告見 `docs/2026-12-23-verify.md`（含簽名）。
