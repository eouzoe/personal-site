# 分支模型、版本與 Changelog

## 常駐分支（只有四個）

| 分支 | 用途 | 版本與 Changelog |
|---|---|---|
| `main` | 正式版歷史 | 只在此打 semver tag（`vX.Y.Z`）；CHANGELOG.md 只在 tag commit 生成並存入，不平時維護 |
| `dev` | 整合分支（pr/* 的合併目標） | 無版本號；changelog 僅為生成命令的輸出，不入庫 |
| `nightly` | 定版快照（可重置到 dev 最新 tip） | 標識為 `nightly-YYYYMMDD.<shortsha>`，消耗零正式版號；notes 由生成器即時產生，不存版本庫 |
| `canary` | 發布候選（自 dev 切出，準備下一個正式版） | 預備版號 `vX.Y.Z-rc.N`，只在此通道遞增；changelog 草稿在切出時生成，晉升 main 時同內容去 rc 落定 |

## 工作分支（短命，用完即刪）

- `pr/<slug>`：一個 PR 一條，合併後刪除（本地 abandon＋遠端刪分支）。slug 規則 `[a-z0-9][a-z0-9-]*`（prcheck 強制）。
- `spike/<slug>`：實驗分支（Charon 抽取、證明嘗試等）。**不觸發 CI**（不在 push branches 內）、永不直接合併、結論出來即刪，只把結論 cherry-pick 進正式 PR。

## 晉升車道（依變更性質分流，不是每條都要跑全程）

| 車道 | 適用 | 路徑 | 版本影響 |
|---|---|---|---|
| 內容車道 | 改文字、改版式、修小 bug（docs/site 類別、非破壞性） | `pr/*` → `dev` → `main` | 無版本提升；變更累積在 Unreleased，下次發版時由生成器一次帶入 |
| 功能車道 | 新功能（feat 類別） | `pr/*` → `dev` → `nightly`（Tier 3 複驗）→ `main` | 發版時 minor +1 |
| 破壞車道 | 破壞性變更（標題含 `!`）或大型重構 | `pr/*` → `dev` → `nightly` → `canary`（Tier 4＋VM 建置）→ `main` | 發版時 major +1；canary 期間的 rc 編號不消耗正式版號 |

## 版本號紀律（極度珍貴）

- 正式版號只在 `main` 的發版 commit 消耗；`nightly` 用日期＋短 sha 標識，永不遞增 semver。
- `Cargo.toml`／`package.json` 的 `version` 欄位只有在 canary 預備與 main 發版時可改（prcheck 強制：其他分支改版號即紅燈）。
- 高頻小改動不會腐蝕版號：內容與修復在 Unreleased 累積，下一次發版才一次反映（patch 僅在正式發版時 +1）。
- 發版（major/minor 晉升）前置條件：對應等級的 CI 已綠（見 ci-tiers.md），且 changelog 由生成器產出、內容與區間 commit 一一對應。

## 歷史規則

- 線性歷史：只 fast-forward，不產生 merge commit。
- 一個 commit 一個動作，英文 Conventional Commits 標題（見 `docs/pr-rules.md`）。
- 快照 commit（`docs: verify snapshot ...`）只出現在主線頂端，不夾在功能 commit 之間。
- `nightly`／`canary` 的重置是唯二允許 force-update 的分支；其餘分支不 force-push。
- Changelog 不手寫：`./site changelog` 從兩個 tag 之間的標題生成（依前綴分組），發布時才存入；平時不維護 CHANGELOG.md，避免第二份副本漂移。
