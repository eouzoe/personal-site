# personal-site

個人純文字網站：零 JS（verify 頁除外）、零第三方、零 cookie。生成器與檢查器在單一檔案 `main.rs`（根 crate 零依賴），內容以先逃脫再白名單重引入方式渲染，發布以 Ed25519 簽署清單核對。

## 事實存放處（唯一，不抄錄）

- 宣稱與殘餘風險登記：`claims.toml`
- 威脅模型：`docs/threat-model.md`
- 設計原則：`docs/design.md`
- 建置、驗證與部署閘門定義：`.github/workflows/ci.yml`（本機驗證即跑其中各 job 的命令；無第二份清單）
- 工具鏈版本：`rust-toolchain.toml` 與 `pkgs.nix`（含一致性斷言）
- 簽署信任錨：`allowed-signers`（WASM 內釘選公鑰須與之同步，測試保證）

## 範圍

- 「零依賴」僅適用根 crate 生成器。`display/` 是獨立的展示原型（WASM 光柵內核與 demo），未部署，屬不同信任等級，見威脅模型對應列。
- 正式部署目標為 NixOS VM 映像（`vm-image.nix`，oikos 式沙箱路線），CI 建置但不開機；實際開機驗證為手動流程。
- `_headers` 僅 Cloudflare Pages／Netlify 等平台解析，換平台須先跑 `verify-deploy.py` 實測。

## 回報安全問題

見 `SECURITY.md`。
