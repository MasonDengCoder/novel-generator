---
name: novel-emergence
description: 当写作过程中出现非规划的内容机会、需要记录并处置涌现时使用——通过 novel CLI 的 emergence 命令走完 pending→rated→decided→executed→archived 生命周期，处置决定封卷门禁
---

# novel-emergence — 涌现生命周期

## 概述

涌现是卷内出现的非规划内容机会，有独立状态机与处置流程。

**核心原则：涌现状态机（`pending → rated → decided → executed → archived`）只经 CLI 单向推进；未处置的涌现会阻断卷封卷。**

## 何时使用

- 写作中发现值得记录的内容机会（`emergence create`）。
- 对涌现评分、决策（接受/延期/拒绝）、执行、归档。

## 先决条件

- 世界与卷已就绪。
- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 创建 | `novel emergence create <volume_id> --title <text> --description <text> [--chapter <id>] [--json]` |
| 评分 | `novel emergence rate <id> --impact <0-10> --coherence <0-10> --cost <0-10> --urgency <0-10> [--rating <0-10>] [--reason <text>] [--json]` |
| 决策 | `novel emergence decide <id> --decision <accept\|defer\|reject> --reason <text> [--json]` |
| 执行 | `novel emergence execute <id> --target <chapter_id> [--note <text>] [--json]` |
| 归档 | `novel emergence archive <id> [--json]` |
| 查询 | `novel emergence list <volume_id> [--status <s>] [--json]` / `novel emergence get <id> [--json]` |

运行 `novel emergence --help` 查看完整参数。

## 工作流

1. **创建**：`novel emergence create <volume_id> --title ... --description ...`，初始 `pending`，记录 `id`。
2. **评分**：`novel emergence rate <id> --impact <0-10> --coherence <0-10> --cost <0-10> --urgency <0-10> [--rating <0-10>] [--reason ...]`（`pending → rated`）。四维度均必填、各 0-10；`--rating` 可选，缺省取四维均值。
3. **决策**：`novel emergence decide <id> --decision accept|defer|reject --reason ...`（`rated → decided`）。仅 `accept` 的涌现可进入执行。
4. **执行**：`novel emergence execute <id> --target <chapter_id>`（`decided → executed`，要求决策为 `accept`）。
5. **归档**：`novel emergence archive <id>`（`executed → archived`）。

## 硬规则

- 状态机单向推进：`rate` 要求当前 `pending`，`decide` 要求 `rated`，`execute` 要求 `decided` 且决策为 `accept`，`archive` 要求 `executed`。跳过阶段会非法状态转换（`invalid_state_transition`）。
- `decide` 还要求评分四维度齐全（`impact`/`coherence`/`cost`/`urgency` 均非空）；任一缺失 → 退出码 3 + `emergence_rating_incomplete`。
- 封卷门禁：卷内存在 `pending`/`rated`/`decided` 涌现时，`novel volume seal` 会被 `emergences_not_handled` 阻断。归档前先处置到 `executed` 或 `archived`。
- `archived` 涌现不可再修改。

## 常见错误

- 跳过评分直接决策 → 非法状态转换，错误码 `invalid_state_transition`（非零退出）。
- `reject` 的涌现仍去 execute → 决策非 `accept` 会阻断。
- 封卷前漏处置涌现 → `novel volume seal --dry-run` 先查，再逐条处置。

## 参考

- 涌现状态机：`contracts/cli/state-machine.md` §涌现状态机
- 封卷门禁：`contracts/cli/state-machine.md` §封卷前置检查门禁清单
- 命令 SSOT：`contracts/cli/commands.md`
