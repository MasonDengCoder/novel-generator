---
name: novel-world
description: 当需要初始化一个 novel 世界、写入世界观/风格设定或定义创作约束规则时使用——通过 novel CLI 的 init/info/setting/constraint 命令建立世界骨架与不变式，设定与约束只经 CLI 写入
---

# novel-world — 初始化世界、设定与约束

## 概述

建立小说世界的骨架：创建 `.novel/` 世界、写入项目级设定（世界观/文风/四极），并定义创作约束规则（plot/character/world/style/custom）。

**核心原则：设定与约束是世界状态的一部分，只经 CLI 写入，绝不直接改 SQLite 或 `.novel/`。**

## 何时使用

- 开始一部新小说（`novel init`）。
- 探测世界状态（`novel info`）。
- 写入/查询世界观、风格、四极设定。
- 定义/查询创作约束规则。

## 先决条件

- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 创建世界 | `novel init <name> [--path <dir>] [--json]` |
| 探测世界 | `novel info [--json] [--path <dir>]` |
| 写设定 | `novel setting set <name> <value> [--path <dir>]` |
| 读设定 | `novel setting get <name> [--json]` / `novel setting list [--json]` |
| 渲染设定视图 | `novel setting render --view <intro\|four-poles\|world\|style\|summary\|full\|llm> [--json]` |
| 定义约束 | `novel constraint define --type <plot\|character\|world\|style\|custom> --scope <scope> --name <name> --content <content> --severity <info\|warning\|hard>` |
| 查询约束（单条） | `novel constraint render --type <t> --scope <s> --name <n> [--json]` |
| 查询约束（受控批量） | `novel constraint render --view <llm\|human> [--scope <world\|volume\|chapter> --chapter-id <id> --volume-id <id>] [--json]` |
| 列出约束 | `novel constraint list [--scope <prefix>] [--severity <s>] [--json]` |

运行 `novel <cmd> --help` 查看完整参数。

> **视图归类依赖 setting 名字关键字（实现细节，非契约）**：`setting render` 按 `name` 关键字把 setting 归入视图——含 `intro/summary/简介/摘要` → `intro`；含 `pole/四极/边界/limit/constraint` → `four-poles`；含 `style/风格/文风/叙事/tone` → `style`；含 `world/世界/设定/setting`（且不含 style 类关键字）→ `world`。`llm` = intro∪four-poles∪world∪style 并集；`full` 返回全部；`summary` 为兜底（无 intro 类时返回全部）。
> 名字不含任何关键字的 setting（如 `genre`）不会进入 `llm` 等细分视图，只在 `full` 出现。若写前依赖 `--view llm`，setting 名需含对应关键字；否则用 `--view full` 取全量。

## 工作流

1. **初始化**：在目标目录执行 `novel init <name>`（目录已存在 `.novel/` 会冲突退出，需换目录或先确认）。之后用 `novel info --json` 确认 `schemaVersion` 与 `counts`。
2. **写设定**：用 `novel setting set` 逐条写入世界观、风格、四极、禁用表达等；用 `setting get/list` 或 `setting render --view llm` 取回供写作注入。
3. **定义约束**：用 `novel constraint define` 写规则；`--severity hard` 的规则会进入章节写作 P0 上下文并作为状态门禁。同一 `(type, scope, name)` 重复定义会冲突退出（退出码类别 `4`）。
4. **查询约束**：写作前用 `constraint render --view llm --scope chapter --chapter-id <id>` 取本章相关规则。

## 硬规则

- `init` 后世界落在 `<dir>/.novel/`；不要落在 novel-generator 仓库根目录。
- 约束 `--content` 存纯文本，CLI 不校验格式；规则有效性由 `novel constraint check`（验证阶段，见 `novel-verify`）负责。
- `setting render` / `constraint render` 是只读命令，不推进状态机、不更新 `updated_at`。

## 常见错误

- 用临时 JSON 文件存设定当正式存储 → 用 `novel setting set` 写入 SQLite。
- 在 `init` 之前调用其它命令 → 先 `novel info` 探测 `world_not_initialized`。
- 混淆 `setting render --view world` 与 `constraint render --scope world`（同名异义，按「命令 × 参数」消歧）。
- 写了 `genre` 之类无名关键字的 setting，却在 `--view llm` 里找不到 → 不是丢失，是没归入细分视图；用 `--view full` 或给名字加关键字（如 `world-魔法体系`）。

## 参考

- 受控 view/scope 名：`contracts/cli/views-scopes.md`
- 命令 SSOT：`contracts/cli/commands.md`
