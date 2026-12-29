---
name: novel-write
description: 当需要为 novel 世界撰写或重写某一章正文时使用——通过 novel CLI 的 chapter 命令创建章节、取 writer 上下文包并写入正文，遵守写验分离（writer 只写正文，不自评主线落地、不写裁决与规则检查结果）
---

# novel-write — 章节写作（writer 角色）

## 概述

writer 角色的唯一职责是产出章节正文：建章、取写作上下文、撰写、经 CLI 写入正文。

**核心原则：writer 只写正文，绝不写裁决（`verdict`）或规则检查结果（`constraint check`）——写与验分离。**

## 何时使用

- 新建一章、重写某章正文。
- 写作前需要获取本章的约束/裁决/检查/线索等上下文。

## 先决条件

- 世界已初始化，卷与主线结构已就绪（`novel-structure`）。
- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 建章 | `novel chapter create <title> [--volume <volume_id>] [--json]` |
| 查章 | `novel chapter get <id> [--json]` / `novel chapter list [--json] [--verify-hash]` |
| 取写作上下文 | `novel chapter context <id> --view writer --budget <n> [--json]` |
| 写正文 | `novel chapter update <id> --content <file> [--json]` |
| 重导入外部改动 | `novel chapter reimport <id>` |

运行 `novel chapter --help` 查看完整参数。

## 工作流

1. **建章**：`novel chapter create <title> [--volume <id>] --json`，记录返回的 `id`。
2. **取上下文**：`novel chapter context <id> --view writer --budget <n> --json`。消费返回的 `fragments`（P0 权威/门禁 + P1 章契约最小集），尊重 `audit`（压缩项）与 `overflow`（省略项）。预算不足（`context_budget_exceeded`，退出码类别 `3`）时调高 `--budget` 或拆章，不得自行补全省略片段。
3. **撰写正文**：把草稿写到本地临时文件（Markdown，UTF-8）。此步不触碰世界状态。单章正文默认约 3000 字（以 `wordCount` 为准，中文按字、去 Markdown 标记），明显短于此应在写入前补足。
4. **写入正文**：`novel chapter update <id> --content <file> --json`。成功后取回 `contentHash` 与 `wordCount`；该 hash 是后续验证/裁决的绑定锚点。

## 硬规则

- **字数基准**：每章正文默认约 3000 字（按 `wordCount` 计，中文按字、去 Markdown 标记）。写完以 `chapter update` 返回的 `wordCount` 核对，明显低于目标时补足场景、铺垫与过程，不用单场景短章充数；用户另有要求时以用户为准。
- **不自评**：不写 `verdict set-mainplot-landing`，不写 `constraint check`——交给 `novel-verify`。
- **只经 CLI 写正文**：不直接编辑 `.novel/content/chapters/*.md`；绕过 CLI 的编辑会在下次 `chapter update`/`get`/`status` 被 hash 检测拦截（`content_modified_externally`）。
- **已冻结不写**：章节 `approved` 或所属卷 `archived` 时 `chapter update` 会被 CLI 拒绝；不得绕过。
- 写入正文会改变 `content_hash`，使旧裁决/旧检查结果 stale——这是预期的，重新验证即可。

## 常见错误

- 「这章应该落主线节点 X，我自己写个 achieved=1」→ 落点裁决由 verifier 写。
- 直接编辑 `.novel/content/chapters/*.md` 改正文 → 走 `novel chapter update`。
- 忽略 `chapter context` 的 `overflow.omitted`，自行脑补缺省上下文 → 尊重 packet，预算不足就调参。
- 写正文后忘记保留新 `contentHash` → verifier 需要它绑定裁决与检查结果。

## 参考

- 写作流水线与写验分离：`docs/设计亮点-写作流水线与写验分离.md`
- Chapter Context Packet：`contracts/cli/views-scopes.md` §A 组 4、`contracts/cli/json-output.md`
- 命令 SSOT：`contracts/cli/commands.md`
