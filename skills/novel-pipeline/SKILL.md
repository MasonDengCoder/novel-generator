---
name: novel-pipeline
description: 当需要开始或继续一部小说的创作、或需要总览 novel 世界状态管理的完整流水线与硬边界时使用——通过 novel CLI 子进程编排写验分离的章节写作流程，并强制遵守硬边界（不直连 SQLite/.novel、非零退出码即停、状态只经 CLI 推进）
---

# novel-pipeline — 创作总编排与硬边界

## 概述

`novel` CLI 是世界状态日志的唯一入口。本技能是全部 `novel-*` 技能的**入口与总纲**：给出完整创作流水线、角色分工，以及所有技能必须遵守的硬边界与通用消费规则。

**核心原则：世界状态只经 `novel` 子进程访问；写与验分离；任何非零退出码都是硬阻断。**

## 何时使用

- 开始一部新小说的创作（初始化世界 → 设定 → 结构 → 逐章写作 → 收束）。
- 继续已有小说创作，需要知道下一步属于哪个阶段、调用哪个技能。
- 需要核对通用消费规则或硬边界时。

## 流水线（15 步 → 技能）

按顺序推进，每步失败即停在原步修复，不得跳步：

| 阶段 | 步骤 | 技能 |
|---|---|---|
| 世界引导 | 0 初始化世界、写入设定与约束 | `novel-world` |
| 结构规划 | 1 建卷、主线节点、线索、卷目标 | `novel-structure` |
| 章节写作 | 2 建章、取 writer 上下文、撰写、写正文 | `novel-write` |
| 章节验证 | 3 规则检查、主线落地裁决 | `novel-verify` |
| 修复 | 4 验证失败时最小修复 | `novel-repair` |
| 涌现 | 5 提取并处置涌现机会 | `novel-emergence` |
| 收束 | 6 推进 review/approved、封卷归档、导出 | `novel-advance` |

> 标准章节写作流水线的 15 步细分与命令映射见 `docs/创作技能规范.md` §5。

## 通用消费规则（所有技能必须遵守）

1. **唯一入口**：只经 `novel` 子进程访问世界状态。绝不直接读写 SQLite 或 `.novel/` 下任何文件（含 `content/`、`tmp/`、`locks/`）。
2. **`--json` + `schemaVersion`**：面向机器判断的读取一律 `--json`；校验成功输出的 `schemaVersion`，不支持即停止。
3. **非零退出码 = 硬阻断**：任何 `novel` 命令非零退出都不得继续推进。解析结构化错误对象再决策：
   - V2 默认信封：`schemaVersion`、`status=failed`、`errorId`、`category`、`exitCode`、`message`，可选 `recovery`/`details`。
   - V1 兼容对象：`code`、`message`、`exitCode`，可选 `suggestion`/`details`。
   - 两种形态都要能处理；以 `exitCode` 与 `errorId`/`code` 为准决定后续（修复/回退/调参/人工）。
4. **状态只经 CLI 推进**：章节 `review`/`approved` 只经 `novel chapter status`；卷封卷/归档只经 `novel volume seal|archive`。绝不自行判断可推进性。
5. **正文只经 CLI 写入**：只经 `novel chapter update <id> --content <file>`；绕过 CLI 的编辑会被 hash 检测拦截。
6. **执行目录**：在含 `.novel/` 的目标项目目录执行，或用 `--path <dir>`；`novel` 需在 `PATH`（开发态用 `target/debug/novel`）。

## 角色 → 技能

- **writer**：`novel-write` — 只写正文，不自评、不写裁决/检查结果。
- **verifier**：`novel-verify` — 独立执行规则检查与主线落地裁决，绑定写入时刻正文 `content_hash`。
- **repair**：`novel-repair` — 只修 verifier/CLI 指出的失败项。
- **outliner / world-builder**：`novel-structure` / `novel-world`。
- 正文 hash 变化 → 旧裁决与旧检查结果 stale，必须重检重裁。

## 硬边界（禁止自我合理化）

- 不打开 SQLite 连接执行任何 SQL；不读 `.novel/content/` 正文文件作为状态来源；不写 `.novel/` 任何文件。
- 不 import/require/link CLI 内部 Rust 模块；不依赖 SQLite 表结构、migration、内部路径或 Rust 模块名。
- 不自行判断章节可否进 `review`/`approved`、卷可否封卷/归档。
- 不重排/删除/重压缩/补全 Chapter Context Packet 的 P0/P1 片段。
- 忽略非零退出码继续推进 = 违规。

「规则没有明确禁止」「这样更快」「这次情况特殊」不是绕过理由；边界外操作先停下来问用户。

## 常见错误

- 直接读 `.novel/content/chapters/*.md` 取正文 → 改走 `novel chapter get <id> --json`。
- 看到非零退出码仍继续推进 → 必须停下读错误对象。
- writer 顺手写 `verdict` / `constraint check` → 违反写验分离，交给 verifier。
- 自己判断「这章可以 approved 了」→ 交给 `novel chapter status <id> approved`，由 CLI 门禁判定。

## 进度回馈（每章完成后）

完成一章（写作→验证→涌现→状态推进）后，向用户回馈进度：**简略但关键信息不丢**。固定用「摘要 + 一张小表」，覆盖：

| 项 | 内容 |
|---|---|
| 章节 | 号 / 标题 / 字数 / 状态 |
| 主线落点 | 节点 ID + 是否 achieved |
| 剧情推进 | 战果与代价（关键数字变化） |
| 验证 | 规则检查（hard 通过数）、裁决、线索绑定、涌现处置 |
| 卷目标 | 已达成 vs 未达成 |
| 完整性 | passed / 失败项 |
| 下一步 | 落点 |

失败/阻断单独点明（状态机门禁、参数报错及修正）。正文细节不再铺陈。

## 参考

- 技能规范与流水线映射：`docs/创作技能规范.md`
- 命令 SSOT：`contracts/cli/commands.md`；退出码：`contracts/cli/exit-codes.md`；错误码：`contracts/cli/error-codes.md`；JSON/错误信封：`contracts/cli/json-output.md`；状态机：`contracts/cli/state-machine.md`；受控 view/scope：`contracts/cli/views-scopes.md`
