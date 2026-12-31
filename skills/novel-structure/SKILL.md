---
name: novel-structure
description: 当需要规划小说的卷、主线节点、线索、卷目标、事件、小节、角色与旁门时使用——通过 novel CLI 的 volume/mainplot/thread/event/section/character/sideplot 命令建立叙事结构，卷状态、主线达成、线索绑定、事件终态、角色活跃状态与旁门收束只经 CLI 管理
---

# novel-structure — 卷 / 主线 / 线索 / 卷目标 / 事件 / 小节 / 角色 / 旁门

## 概述

规划小说的叙事骨架：建卷（含卷目标）、在卷内建主线节点（情节锚点）、建跨章节线索并绑定到章节，并按滚动规划窗口细化「卷 → 事件 → 小节」层级。

**核心原则：结构实体（卷/主线/线索/事件/小节/角色/旁门）是权威世界状态，只经 CLI 创建与更新；封卷/归档前置检查由 CLI 判定。**

## 何时使用

- 开新卷、查询卷、设置/查询/删除卷目标。
- 在卷内创建主线节点并维护其达成状态。
- 创建线索、绑定线索到章节、查询章节的线索绑定。

## 先决条件

- 世界已初始化（`novel info` 探测）。
- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 建卷 | `novel volume create <name> [--description <text>] [--order <n>]` |
| 查卷 | `novel volume info <id> [--json]` / `novel volume list [--json]` |
| 卷目标 | `novel volume goal set <volume_id> <node_id> [--description <text>] [--optional]`；`get <volume_id> [--json]`；`remove <volume_id> <goal_id>` |
| 建主线节点 | `novel mainplot node create <volume_id> --title <text> [--description <text>] [--target-chapters <id1,id2>] [--json]` |
| 查主线 | `novel mainplot node list <volume_id> [--json]` / `novel mainplot node get <node_id> [--json]` |
| 主线达成 | `novel mainplot node update <node_id> --achieved <0\|1>` |
| 建线索 | `novel thread create <volume_id> --name <name> [--description <text>] [--json]` |
| 绑定线索 | `novel thread bind <thread_id> --chapter <chapter_id> [--type <mention\|develop\|resolve>] [--note <text>]` |
| 查线索 | `novel thread list <volume_id> [--json]` / `novel thread query --chapter <chapter_id> [--json]` |
| 线索状态 | `novel thread update <thread_id> --status <active\|paused\|resolved>` |
| 建事件 | `novel event create <volume_id> --title <text> [--cause <text>] [--expected-outcome <text>] [--mainplot-node <id>] [--is-mainplot-critical] [--related-sideplot <sideplot_id>]` |
| 查事件 | `novel event list <volume_id> [--status <s>]` / `novel event get <event_id>` |
| 事件状态 | `novel event status <event_id> --to <active\|resolved\|deferred\|converted\|failed> [--follow-up <text>]` |
| 事件更新 | `novel event update <event_id> [--title/--cause/--expected-outcome/--mainplot-node/--is-mainplot-critical/--related-sideplot]` |
| 建小节 | `novel section create --event <event_id> --title <text> [--map/--phase/--time/--scene-intent/--mainplot-beat]` |
| 查小节 | `novel section list [--event <event_id>]` / `novel section get <section_id>` |
| 建角色 | `novel character create <volume_id> --name <text> [--identity <text>] [--arc <text>] [--active-status <active\|dormant>]` |
| 查角色 | `novel character list [--volume <id>] [--active-status <s>]` / `novel character get <character_id>` |
| 角色状态 | `novel character status <character_id> --to <active\|dormant>` |
| 角色快照 | `novel character snapshot <character_id> --kind <derived\|inferred> --content <text> [--source-refs <text>] [--reactivation]` |
| 建旁门 | `novel sideplot create <volume_id> --kind <subplot\|foreshadowing\|payoff\|promise> --title <text> [--summary <text>]` |
| 查旁门 | `novel sideplot list <volume_id> [--kind <k>] [--status <s>]` / `novel sideplot get <sideplot_id>` |
| 旁门状态 | `novel sideplot status <sideplot_id> --to <planted\|advanced\|payoff\|closed>` |
| 旁门更新 | `novel sideplot update <sideplot_id> [--title <text>] [--summary <text>]` |

运行 `novel <cmd> --help` 查看完整参数。

## 工作流

1. **建卷**：`novel volume create` 创建卷（`active` 态），记录返回的卷 ID。
2. **建主线**：`novel mainplot node create <volume_id> --title ...` 建情节锚点，记录节点 ID；`--target-chapters` 声明该节点期望在哪些章落地。
3. **绑卷目标**：`novel volume goal set <volume_id> <node_id>` 把主线节点设为卷目标（默认必达）；`--optional` 标为可选。必达目标未达成会阻断封卷。
4. **建线索并绑定**：`novel thread create` 建线索，`novel thread bind --chapter <id>` 绑定到具体章节（`--type` 标注 mention/develop/resolve）。
5. **维护达成**：写作推进后用 `novel mainplot node update --achieved 1` 标记达成；允许回退到 0。
6. **细化事件与小节**：当前卷按滚动规划窗口细化——`novel event create` 建事件（可绑主线节点、标主线关键），`novel section create --event <id>` 在事件下建小节。
7. **登记角色**：`novel character create` 建角色（姓名/身份/弧光/活跃状态）；写作后经 `novel character snapshot --kind inferred --content ... --source-refs ...` 登记当前快照；角色暂不出场时 `novel character status --to dormant`。
8. **登记旁门**：`novel sideplot create --kind subplot|foreshadowing|payoff|promise` 建旁门（支线/伏笔/爽点/承诺），写作中 `novel sideplot status --to planted|advanced` 推进；事件可经 `novel event create|update --related-sideplot <sideplot_id>` 绑定旁门（须属于本卷）。
9. **卷末收束**：封卷前把卷内事件推进到终态——`novel event status --to resolved|deferred|converted|failed`（`deferred`/`converted` 必须带 `--follow-up`）；旁门收束到终态——`novel sideplot status --to payoff|closed`；dormant 角色登记重激活快照——`novel character snapshot <id> --reactivation --content <text>`。

## 硬规则

- 卷 `sealing`/`sealed`/`archived` 后，其下实体写操作会被 CLI 拒绝（`volume_already_sealed` / `volume_already_archived`）；结构变更只在 `active` 卷内进行。
- 卷名唯一（重复冲突退出码类别 `4`）；同卷内线索名唯一（`thread_name_conflict`）。
- 事件终态是卷末封卷门禁之一：卷内事件未收束（`planned`/`active`）会阻断 `volume seal`（消息列出「事件终态」失败项）。
- dormant 角色重激活快照是卷末封卷门禁之一：卷内 dormant 角色未登记重激活快照会阻断 `volume seal`（消息列出「dormant 角色重激活快照」失败项）。
- 旁门终态是卷末封卷门禁之一：卷内旁门未收束（`open`/`planted`/`advanced`）会阻断 `volume seal`（消息列出「旁门终态」失败项，须 `novel sideplot status --to payoff|closed`）。
- 角色快照必须标记来源（derived/inferred）并保留 sourceRefs；重激活快照仅对 dormant 角色有效。
- 旁门 kind 创建后不可变；终态（payoff/closed）旁门不可再更新或推进。
- 主线达成、线索绑定、事件终态、角色活跃状态、旁门收束是结构化状态，由 CLI 管理，不靠「心里记得」或旁白。

## 常见错误

- 先写章节再补卷结构 → 先建卷与主线，再 `novel chapter create --volume <id>` 归属卷。
- 卷目标指向不存在的主线节点 → 先建主线节点再 `volume goal set`。
- 重复绑定同一「线索×章节」组合 → 会 `binding_already_exists`，先 `thread query` 确认。

## 参考

- 卷状态机与封卷门禁：`contracts/cli/state-machine.md`
- 命令 SSOT：`contracts/cli/commands.md`
