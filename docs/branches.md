# 分支模型、歷史與 Changelog

## 固定分支（只有五個常駐名）

| 分支 | 用途 | 生命週期 | CI Tier |
|---|---|---|---|
| `main` | 正式版，tag 只打在這裡 | 永久；只接受 fast-forward 落地 | Tier 5 人工審核（CI 跑 Tier 4 等級） |
| `dev` | 整合分支，temp PR 的合併目標 | 永久；只接受 fast-forward | Tier 2（verifyall） |
| `nightly` | 定版快照 | 可重置：每次以 dev 最新 tip 強制更新（歷史可丟棄） | Tier 3（kani blocking＋claims） |
| `canary` | 發布候選 | 可重置：自 dev 切出，升級或廢棄後重置 | Tier 4（＋VM 建置） |
| `temp/<slug>` | 單一 PR 的工作分支 | 用完即刪（合併後刪除本地與遠端） | Tier 1 |
| `exp/<slug>` | 實驗（Charon 抽取、證明嘗試等） | 結論出來就刪；永不直接合併，只把結論 cherry-pick 進 temp PR | 不觸發 CI（不在 push branches 內） |

`temp/` 與 `exp/` 的 slug 規則：`[a-z0-9][a-z0-9-]*`（由 `prcheck` 在該分支上強制）。

## 歷史規則

- 線性歷史：只 fast-forward，不產生 merge commit。
- 一個 commit 一個動作，標題為英文 Conventional Commits（見 `docs/pr-rules.md`）。
- 快照 commit（`docs: verify snapshot ...`）只在主線頂端出現，不夾在功能 commit 之間。
- 實驗分支用完刪除；其結論以 cherry-pick 或重寫為正式 PR 進入主線，原始實驗歷史不進主線。
- `nightly`／`canary` 的重置是例外允許 force-update 的兩個分支；其餘分支不 force-push。

## Changelog 與 Tag

- Tag 命名：`vX.Y.Z`（semver），只打在 `main`。破壞性變更在 commit 標題加 `!`，changelog 會列入 Changed 並標記。
- Changelog 不手寫維護：發布時以 `./site changelog` 從兩個 tag 之間的 commit 標題生成（依 Conventional 前綴分組），輸出存入該次發布的 commit。平時不維護 CHANGELOG.md，避免與歷史漂移。
- 分組：Added（feat）、Changed（refactor／破壞性）、Fixed（fix）、Tests（test）、Build（build）、CI（ci）、Docs（docs）。

## 晉升流程

`temp/<slug>`（prcheck＋Tier 1）→ 合併進 `dev`（Tier 2 verifyall 複驗）→ `nightly` 重置到 dev 並跑 Tier 3（kani＋claims）→ `canary`（Tier 4＋VM 建置＋瀏覽器量測）→ `main` 人工審核（changelog 生成、tag、破壞性變更確認）。

每一級晉升的資格是「下層的證據已附在快照／CI 報告」；沒有證據的晉升就是空喊，故 Tier 2 起的每次晉升都要求對應的 verify 快照存在。
