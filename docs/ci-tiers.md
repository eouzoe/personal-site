# CI 分層（具體分工；job 與觸發以 ci.yml 為準，結構由 ci_structure 測試釘住）

理念：每一層只補下層缺的觀測面。本機只跑 Tier 0（秒級），重型驗證全部在 CI。產品面小改動（docs/site 類別）不觸發正式驗證層的重型項目。

| Tier | 觸發 | Jobs | 目的 |
|---|---|---|---|
| 0 本機 | 每次變更 | `prcheck`、受影響類別的測試 | 開發者先自證，秒級到分鐘級 |
| 1 pr | push `pr/<slug>` | prcheck、fast（Nix 建置＋刪產出重建比對＋追蹤檔檢查）、native（test/clippy/fmt/miri/ASan）、formal（Lean＋leanchecker＋Verus，僅 formal 類別或定版分支）、display（僅 display 類別或 main，經 nix dev-shell） | 快閘：抓廉價錯誤，目標十分鐘內 |
| 2 dev | 合併到 `dev` 前 | Tier 1 ＋ verifyall（全鏈＋快照簽章＋tree 規則＋vnu validity；`VERIFY_SKIP_KANI=1` 為設計：Kani 由獨立 blocking job 在 nightly/canary/main 把關，verifyall 快照不重複付一份） | 整合證據合流 |
| 3 nightly | `nightly` 定版 | Tier 2 ＋ kani（blocking）＋ claims（逐條重跑綁定指令核對等級與 README 表格） | 重型證明層，只在定版點付全價 |
| 4 canary | `canary` | Tier 3 ＋ VM 完整建置（fast job 的 canary/main 步驟） | 部署目標本體建置證明 |
| 5 main | 人工 | 無額外 CI；人工審核 changelog／tag／破壞性變更 | 合併是人的決定 |

類別閘門：`prcheck` 輸出變更類別，formal 與 kani 只在 formal 類別或定版分支執行；display 由路徑 diff 把關。產品面改動（site/docs 類別）不跑 Lean/Kani/Verus 全套，只跑 native＋fast；正式驗證的變更（formal 類別）才付證明層成本。

效率機制（皆已設定於 ci.yml）：cargo registry 快取（display job）、kani 二進位快取、wasm-bindgen 改用 Nix 套件（版本與 runtime 鎖定一致，不再現場編譯）。Nix store 快取（cache-nix-action）已於 2026-12-25 移除：整 store 快取在 Nix DB schema 漂移時還原即失敗，冷建置較慢但正確；vnu 以 GitHub 可執行 fat jar＋sha256 釘版使用（上游重新發布會令雜湊不符而 fail-closed）。

## 跨機器/跨系統重現（Tier 3，nightly/canary/main 閘門）

`repro-build` 矩陣（ubuntu-24.04 rustup、ubuntu-22.04 rustup、macos-15 rustup、ubuntu-24.04 nix/fenix）各建一次 `dist`，上傳 `MERKLE_ROOT`；`repro-compare` 下載全部並要求逐位元相等，任一腿不一致即紅燈。此為 C8 的 CI 固化位置，不依賴公開頁面、不在本地跑。
