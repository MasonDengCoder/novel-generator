---
name: novel-advance
description: 当需要推进章节状态（review/approved）、封卷归档或导出世界快照时使用——通过 novel CLI 的 chapter status/volume seal/volume archive/export 命令推进，状态门禁与封卷前置检查只由 CLI 判定
---

# novel-advance — 状态推进、封卷归档与导出

## 概述

收束阶段：把章节推进到 `review`/`approved`，把卷封卷归档，导出世界快照。

**核心原则：状态推进与封卷归档的门禁由 CLI 判定；本技能只触发命令并消费结果，绝不自行判断可推进性。**

## 何时使用

- 章节验证通过后推进 `review` / `approved`。
- 卷内章节全部 `approved` 后封卷、归档。
- 导出单章/单卷/全量快照。

## 先决条件

- 章节已由 `novel-verify` 完成规则检查与主线落地裁决。
- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 推进章节状态 | `novel chapter status <id> <outline\|drafting\|review\|approved> [--json]` |
| 封卷（可干运行） | `novel volume seal <id> [--dry-run] [--json]` |
| 归档卷 | `novel volume archive <id>` |
| 导出单章 | `novel export chapter <id> [--json]` |
| 导出单卷 | `novel export volume <id> [--json]` |
| 导出全量 | `novel export full [--json]` |

运行 `novel <cmd> --help` 查看完整参数。

## 工作流

1. **推进章节**：验证通过后 `novel chapter status <id> review --json`，通过后 `novel chapter status <id> approved --json`。合法前向转换仅 `outline→drafting→review→approved`；门禁失败返回非零退出码（类别 `3` + `precondition_blocked`），据错误对象 `details` 修复后重试。
2. **封卷**：卷内全部章节 `approved`、涌现已处置、必达目标已达成后，`novel volume seal <id> --json`（先用 `--dry-run` 检查）。推进到 `sealing`。
3. **归档**：`novel volume archive <id>` 在事务内生成卷末监测报告并推进到 `archived`（终态，冻结卷内全部实体）。
4. **导出**：用 `novel export volume/chapter/full --json` 产出机器消费快照（只读，不推进状态）。

## 硬规则

- **不自判**：不要「这章看起来可以 approved」就跳过 `chapter status`——门禁（正文已写、无 hard 违规、裁决 achieved=1 且绑定当前 hash、无 stale、无外部修改）由 CLI 判定。
- **终态不可逆**：`approved` 章节不可改正文/裁决；`archived` 卷内实体全部冻结。修改前必须先说明终态约束（如需修复走 `novel-repair` 的回退，但 `approved` 本身不可回退）。
- **封卷阻断要查清**：`volume seal` 失败时用 `--dry-run` 或错误 `details` 定位是「章节未 approved」「涌现未处置」还是「目标未达成」，逐项处置后再封。
- 归档后写操作会被 `volume_already_archived` 拒绝，不要绕过。

## 常见错误

- 跳过 `review` 直接 `approved`（`outline→approved`）→ 非法路径，退出码 `3`。
- 封卷前不 `--dry-run`，直接硬封 → 被阻断后才知道缺项。
- 归档后还想改章节 → 终态冻结，需另开新卷/新章。

## 参考

- 章节状态机与门禁：`contracts/cli/state-machine.md`
- 卷封卷/归档门禁：`contracts/cli/state-machine.md` §卷状态机
- 命令 SSOT：`contracts/cli/commands.md`
