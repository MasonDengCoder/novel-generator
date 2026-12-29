---
name: novel-repair
description: 当章节验证失败、需要最小化修复正文时使用——通过 novel CLI 取 repair 上下文、重写正文并重新进入验证循环，只修失败项、不扩大章节目标、不改冻结主线或 hard 约束
---

# novel-repair — 章节修复（repair 角色）

## 概述

验证失败时，repair 角色消费修复上下文，最小化修改正文，然后重新走验证。

**核心原则：只修 verifier/CLI 指出的失败项，不扩大章节目标，不改冻结主线、卷目标或 hard 约束。**

## 何时使用

- `novel-verify` 发现 hard 违规、裁决 `achieved=0`、stale 或格式问题。
- `novel chapter status <id> review` 被门禁阻断（退出码类别 `3` + `precondition_blocked`），需修复后重推。

## 先决条件

- 已定位失败项（来自 verifier 的错误/检查结果，或 `chapter status` 错误对象的 `details`）。
- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 取修复上下文 | `novel chapter context <id> --view repair --budget <n> [--json]` |
| 重写正文 | `novel chapter update <id> --content <file> [--json]` |
| 回退到 drafting（仅从 review 态） | `novel chapter status <id> drafting [--json]` |
| 回退到 outline（仅从 review 态） | `novel chapter status <id> outline [--json]` |

运行 `novel chapter --help` 查看完整参数。

## 工作流

1. **定位失败项**：读 verifier 的检查结果（`novel constraint check --chapter <id> --list --verify-hash --json`）或 `chapter status` 错误对象的 `details`。
2. **取修复上下文**：`novel chapter context <id> --view repair --budget <n> --json`，聚焦失败项与可修复空间。
3. **最小修复**：本地改正文文件，只修失败项。
4. **重写正文**：`novel chapter update <id> --content <file> --json`，拿到新 `contentHash`（旧裁决/旧检查结果随之 stale）。
5. **重新验证**：回到 `novel-verify` 重检重裁，再试 `chapter status <id> review`。

## 回退路径（仅从 `review` 态发起）

- 章正文需改且已在 `review` → `novel chapter status <id> drafting`（保留章契约与绑定）。
- 章契约/目标需重做且已在 `review` → `novel chapter status <id> outline`（回退后重做规划）。
- `drafting` 态的最小修复不回退：直接 `novel chapter update` 重写正文 → 重走 `novel-verify` → 重推 `review`。
- 合法回退仅 `review→drafting` / `review→outline`；`drafting→outline`、同态转换、`approved→任意` 均非法（退出码 `3` + `precondition_blocked`）。
- 回退不要求门禁（本就是打回重做），但重推 `review` 时门禁会重新校验。

## 硬规则

- 不扩大章节目标、不重写已通过且无需改动的部分。
- 不修改冻结主线、卷目标或 hard 约束——那属于结构变更，走 `novel-structure` 且仅限 `active` 卷。
- 任何重写都会使旧裁决/旧检查结果 stale，必须重检重裁，不得复用旧结果。

## 常见错误

- 修复后直接推 `review` 而未重裁 → stale 阻断。
- 顺手把整个章节目标改大 → 只修失败项。
- 从 `approved` 回退 → `approved` 是终态，不可回退；只能先看是否真需修复，如需则说明终态约束。

## 参考

- 修复循环与回退语义：`docs/设计亮点-写作流水线与写验分离.md` §5
- 状态机：`contracts/cli/state-machine.md`
