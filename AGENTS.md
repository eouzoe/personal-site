# personal-site

## Hard rules

- 繁體中文；Shell 一律 Nushell，不用 Bash。
- 版控用 jj，不用 git commit。未經使用者明確要求，不要 commit、push 或新建工作區。
- 簽署私鑰永不進倉庫；`allowed-signers` 是唯一公開釘選。
- 程式碼與設定檔零註解（npins 生成檔除外，其內容由生成器決定）；需要說明就改命名，不寫會過時的文檔。
- 新增檔案前先確認它有實際用途，沒有用途就不寫。
- 單一事實來源：同一個事實只許存在一處（程式常數、生成物或 policy 檔）；文件只能引用路徑與指令，禁止手抄數值、清單與宣稱到第二份文件，漂移即視為 bug。
- 減法優先：新增任何機制前先回答「刪掉哪個舊機制而不損失宣稱」；無法回答就不新增。宣稱必須有會變紅的檢查佐證，文件寫「已強制」而無檢查者，視同錯誤文件。
- PR 規則見 `docs/pr-rules.md`：一個 PR 一個動作、檔案 ≤10、行數 ≤200、零注釋、單一類別、英文 Conventional Commits 標題；提交前先跑 `./site prcheck`，推送 `pr/<slug>` 分支後 CI 重跑同一檢查。
- 分支模型見 `docs/branches.md`：常駐分支僅 main/dev/nightly/canary；工作分支用 `pr/<slug>`、實驗分支用 `spike/<slug>`（用完即刪，不直接合併，只 cherry-pick 結論）；歷史線性 fast-forward，tag 只打在 main，changelog 由 `./site changelog` 生成，版本號只在 canary 預備與 main 發版時消耗（prcheck 強制）。

## 任務執行協議

- 接到任務先定 PR 拆分：預計幾個 PR、每個 PR 的檔案範圍、要跑的測試與閘門、預期結果；寫不出一句話的拆法就先拆任務。
- 執行中把所有測試與驗證在本機先跑完（`./site prcheck`＋相關套件＋全鏈 `verify-all`），目標是推送後 CI 一次綠、不靠 CI 試錯。
- 最後一步必定是拆成 PR commits：一個 PR 一個動作、英文標題、零注釋；不是把變更堆成一個 commit。
- 單寫入模型：本倉庫為單一寫入者（agent），無併發問題、不接受他人 PR；不做併發模型檢查（loom 等）、不設分支保護機制，閘門等級以分支名编码即可。
- 編譯器等級約束：出貨程式碼 `#![forbid(unsafe_code)]`、CI 全程 `-D warnings`；實驗性 feature 只准在 `cfg(kani)` 等驗證配置下，常態建置必須能在 stable 編譯。

## 工具鏈真相源

- Rust：`rust-toolchain.toml`（nightly-2026-12-21）；`pkgs.nix` 斷言 fenix 日期與它一致。
- Lean：工具鏈版本見 `formal/lean-toolchain`（Lean v4.37.1）；elan 安裝器釘版 v4.2.4（見 ci.yml），執行用 `~/.elan/bin/lean`。
- Verus/Kani：官方安裝法，不進 Nix。

## 驗證指令（全綠才算完成）

    cargo test --offline
    cargo clippy --offline --all-targets -- -D warnings
    cargo fmt --check
    cargo miri test --offline
    ~/.elan/bin/lean formal/spec.lean
    ~/.elan/bin/lean --run formal/spec.lean   # 後 git diff formal/vectors.txt 應為空
    python3 formal/gen_verify.py --check      # verify.rs 與 formal/esc_char.rs 同源
    verus formal/verify.rs                    # 官方 zip 二進位
    nix-build --extra-experimental-features 'nix-command ca-derivations' site-package.nix
    ./verify-all                              # 全鏈報告；Kani 重型步驟由 CI 權威執行，本機預設 VERIFY_SKIP_KANI=1，只在簽快照前跑全鏈

## 目錄

- `main.rs` 生成器兼檢查器（`./site`、`./site sign`、`./site check [--unsigned-ok]`）
- `content/` 文章來源（敵意輸入處理）
- `formal/` Lean 規格、差分向量、Verus 證明
- `pkgs.nix` 唯一組裝（npins→pkgs→fenix）；`site-package.nix` CA derivation
- `vm-image.nix`、`guest-system.nix` NixOS 內建 vmVariant 入口
- `dev-shell.nix`、`devenv.nix` 開發環境（devenv 僅便利層，非建置前提）
- `display/` Wasm 顯示原型（core 內核＋建置工具，與 HTML 管線並存）
- `docs/` 主題文件（design-system、threat-model、architecture）＋帶日期的 verify 快照；活文檔的宣稱必須有閘門測試佐證，見 README 宣稱矩陣
