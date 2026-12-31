# CLI Exit Codes Contract

> **本文件是 `novel` CLI 退出码语义的唯一事实来源（SSOT）。** 仓库内其余文档（含 `docs/`）不得重复定义退出码语义表，只能引用本文件。
> 退出码类别是稳定契约。来源：`CLAUDE.md` §9、§10。
> 任何硬阻断 MUST 以非零退出码返回，不得静默降级为提示。

退出码语义分两层：**§A 生效契约码**（有实现 + 契约测试背书，外部消费者可依赖）与 **§B 预留码**（登记语义意图与归属实现，未固化前外部消费者不得依赖）。

> **V2 默认（契约治理默认化）**：默认错误协议为 V2，进程退出码与 `--json` 信封 `exitCode` **由错误类别派生**（`ErrorCatalog` 类别 → 固定类别码），不再按实体细分。默认路径下，正文 hash 失配（`content_modified_externally`）属 `integrity` 类别 → 退出码 `5`；章节不存在（`chapter_not_found`）属 `not_found` 类别 → `6`；非法状态转换（`invalid_state_transition`）属 `precondition` 类别 → `3`。
>
> **V1 弃用兼容路径**：§A 中按实体细分的退出码（`11` 文件不存在 / `20` 章节不存在 / `21` 内容已被外部修改 / `41` 非法状态转换 / `42` 线索名称冲突 / `43` 主线节点不存在 / `44` 线索不存在 / `45` 涌现不存在 / `46` 绑定已存在 / `47` 涌现已归档）为 V1 协议遗留，仅在调用路径**显式选择 V1** 时生效；其 `ErrorObject` 与 per-entity 退出码逐字保持 V1 回归基线。默认路径不再产生这些细分码。V1 的物理移除由独立变更执行（须满足 `契约治理` 三条件齐备准则）。
>
> 映射权威源为 `ErrorCatalog`（错误 ID → 类别 → 退出码）与 `crates/novel-cli/src/errors/mod.rs::exit_code()`（V1 兼容）；文档与代码冲突时以代码为准改文档。错误码字符串侧详见 `error-codes.md` §A。

## §A 生效契约码

> 以下退出码已由对应命令实现并通过契约测试固化，外部消费者层可依赖这些语义。后续新增命令时复用同一类别表，不得各自发明退出码。

<!-- 退出码数值（机器列）唯一源：novel_cli::errors::ExitCode 判别式；类别/含义/固化来源（叙述列）为人可手改内容（drift 只锁机器列）。 -->
| 退出码 | 类别 | 含义 | 固化来源 |
|---|---|---|---|
| `0` | 成功 | 命令成功完成其操作。 | init/info 命令族 |
| `2` | 用法/参数错误 | 非法或缺失的参数、非法枚举值、路径参数非法。 | init/info 命令族 |
| `3` | 前置条件阻断 | 命令所需的世界状态不满足（如未初始化、状态机不允许）。 | init/info 命令族 |
| `4` | 资源冲突 | 资源已存在而拒绝操作（如 `.novel/` 已存在、约束重复定义）。 | init/info 命令族 |
| `5` | 状态冲突 | 检测到状态不一致或版本冲突（如 `contentHash` 不匹配、stale 检查结果）。 | 规则检查 |
| `6` | 数据不存在或引用无效 | 查询不存在的实体 ID（如 `setting get <不存在>`、`constraint render <不存在>`）。 | 项目引导 |
| `11` | 文件不存在 | 输入文件或正文文件不存在。 | 章节内容 |
| `20` | 章节不存在 | 章节 ID 不存在。 | 章节内容 |
| `21` | 内容已被外部修改 | 检测到正文 hash 不匹配，文件已被外部修改。 | 章节内容 |
| `41` | 非法状态转换 | 涌现状态机转换非法（如跳过阶段、后退、重复）。 | 命运编织 |
| `42` | 线索名称冲突 | 同一卷内线索名称重复。 | 命运编织 |
| `43` | 主线节点不存在 | 主线节点 ID 不存在。 | 命运编织 |
| `44` | 线索不存在 | 线索 ID 不存在。 | 命运编织 |
| `45` | 涌现不存在 | 涌现 ID 不存在。 | 命运编织 |
| `46` | 绑定已存在 | 同一线索与章节的组合已绑定。 | 命运编织 |
| `47` | 涌现已归档 | 不可修改已归档的涌现。 | 命运编织 |
| `70` | 内部/存储错误 | 内部异常、存储读写失败、迁移失败。 | init/info 命令族 |



















































## §B 预留码

> 以下码位登记语义意图与归属实现方向，**对应命令实现并通过测试前不生效**，外部消费者 MUST NOT 依赖其语义。预留码不是当前生效契约。

| 退出码 | 语义意图 | 归属实现方向 |
|---|---|---|
| `8` | 并发锁获取失败 | 章节内容 或 状态机与裁决 的写命令写锁竞争 |
| `9` | 生命周期复杂度评估阻断 | 命运编织 的涌现复杂度评估返回 `blocking` 等级时阻断关键推进 |

### 预留码升格路径

某预留码对应的命令实现并通过契约测试后，在归档时时把该码从 §B 移至 §A，标注为生效契约码，外部消费者方可依赖其语义：

- `8` → 由 章节内容 或 状态机与裁决（首个引入写锁竞争的命令）实现时升格
- `9` → 由 命运编织（涌现复杂度评估）实现时升格

> 升格时须同时在 `errors/mod.rs` 的 `ExitCode` enum 增加对应变体、补充 golden example 与契约测试，方可视为生效。

## 各命令使用的退出码

### `novel init`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建世界 |
| `2` | `<name>` 缺失 / 含路径分隔符 / `--path` 目录不存在 |
| `4` | `.novel/` 已存在 |
| `70` | 内部/存储错误 |

### `novel info`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出 |
| `2` | `--path` 目录不存在 |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel setting set`

| 退出码 | 场景 |
|---|---|
| `0` | 成功设置配置项 |
| `2` | `<name>` 为空或 `<value>` 缺失 |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel setting get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功查询配置项 |
| `2` | `<name>` 缺失 |
| `3` | 世界未初始化 |
| `6` | 配置项不存在 |
| `70` | 内部/存储错误 |

### `novel setting list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出配置项（含空列表） |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel setting import`

| 退出码 | 场景 |
|---|---|
| `0` | 成功导入配置项（UPSERT） |
| `2` | 参数错误：`--input` 缺失/文件不存在，或输入 JSON 非法/形状错误/`name` 为空 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `70` | 内部/存储错误（`storage`） |

### `novel constraint define`

| 退出码 | 场景 |
|---|---|
| `0` | 成功定义约束 |
| `2` | 必填参数缺失（`--type`、`--scope`、`--name`、`--content`、`--severity`）或 `--severity` 值非法 |
| `3` | 世界未初始化 |
| `4` | 同 `(type, scope, name)` 约束已存在 |
| `70` | 内部/存储错误 |

### `novel constraint render`

| 退出码 | 场景 |
|---|---|
| `0` | 成功查询/渲染约束（含空结果） |
| `2` | 参数错误：必填参数缺失、受控 view/scope 名非法、双形态参数互斥、`--scope chapter` 缺 `--chapter-id`、`--scope volume` 缺 `--volume-id`/`--chapter-id` |
| `3` | 世界未初始化 |
| `6` | 数据不存在：约束不存在（形态一）；卷不存在（形态二 `--volume-id`） |
| `20` | 章节不存在（形态二 `--chapter-id`） |
| `70` | 内部/存储错误 |

### `novel constraint list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出约束（含空列表、过滤结果） |
| `2` | `--severity` 值非法 |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel constraint check`

#### 批量写入检查结果

| 退出码 | 场景 |
|---|---|
| `0` | 成功写入检查结果 |
| `2` | 输入 JSON 格式错误或缺少必填字段 |
| `3` | 世界未初始化 |
| `5` | `contentHash` 与章节当前正文 hash 不匹配 |
| `6` | 章节不存在 |
| `70` | 内部/存储错误 |

#### 查询检查结果

| 退出码 | 场景 |
|---|---|
| `0` | 成功查询检查结果（含空数组） |
| `2` | 缺少 `--chapter` 参数 |
| `3` | 世界未初始化 |
| `5` | `--verify-hash` 启用且存在 stale 检查结果 |
| `6` | 章节不存在 |
| `70` | 内部/存储错误 |

### `novel constraint import`

| 退出码 | 场景 |
|---|---|
| `0` | 成功导入约束（冲突跳过计入 `skipped`） |
| `2` | 参数错误：`--input` 缺失/文件不存在，或输入 JSON 非法/枚举非法/name·scope·content 为空 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `70` | 内部/存储错误（`storage`） |

### `novel chapter create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建章节 |
| `2` | `<title>` 缺失或为空 |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel chapter update`

| 退出码 | 场景 |
|---|---|
| `0` | 成功写入正文 |
| `2` | `<id>` 或 `--content` 缺失，或输入文件非 UTF-8 |
| `3` | 世界未初始化 |
| `11` | 输入文件不存在 |
| `20` | 章节不存在 |
| `21` | 内容已被外部修改（hash mismatch） |
| `70` | 内部/存储错误 |

### `novel chapter get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功读取章节 |
| `2` | `<id>` 缺失 |
| `3` | 世界未初始化 |
| `11` | 正文文件缺失 |
| `20` | 章节不存在 |
| `21` | 内容已被外部修改（hash mismatch） |
| `70` | 内部/存储错误 |

### `novel chapter list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出章节（含空列表、hash 全部一致） |
| `3` | 世界未初始化 |
| `21` | 内容已被外部修改（`--verify-hash` 时发现 hash mismatch） |
| `70` | 内部/存储错误 |

### `novel chapter reimport`

| 退出码 | 场景 |
|---|---|
| `0` | 成功重新导入正文 |
| `2` | `<id>` 缺失 |
| `3` | 世界未初始化 |
| `11` | 正文文件缺失 |
| `20` | 章节不存在 |
| `70` | 内部/存储错误 |

### `novel chapter status`

| 退出码 | 场景 |
|---|---|
| `0` | 成功推进状态 |
| `2` | 参数错误：`<id>` 缺失或 `<target-status>` 非四态之一 |
| `3` | 前置条件阻断：世界未初始化、非法路径、门禁未满足、终态不可转换 |
| `20` | 章节不存在 |
| `21` | 内容已被外部修改（hash mismatch） |
| `70` | 内部/存储错误 |

典型阻断场景：

- **非法路径**：`outline → approved`（跳过 `drafting` 与 `review`）等，返回退出码 3。
- **门禁阻断**：进入 `review` 时正文未写入、存在 hard 违规、裁决未达成、裁决或检查 stale，进入 `approved` 时门禁不再满足，均返回退出码 3。
- **终态不可转换**：从 `approved` 推进至任意状态，返回退出码 3。
- **外部修改**：正文 hash mismatch，返回退出码 21（优先于门禁判定）。

### `novel chapter context`

| 退出码 | 场景 |
|---|---|
| `0` | 成功渲染（含空 fragments、无数据层 omitted） |
| `2` | 参数错误：`<chapter-id>` 缺失、`--view` 缺失或非三枚举之一、`--budget` 缺失或非正整数（`usage`） |
| `3` | 前置条件阻断：世界未初始化（`world_not_initialized`）；或预算不足以装填必需 P0/P1_min（`context_budget_exceeded`，复用前置条件阻断退出码 3，靠错误码区分场景） |
| `20` | 章节不存在（`chapter_not_found`） |
| `21` | 内容已被外部修改（hash mismatch，`content_modified_externally`，先于 budget 检查） |
| `70` | 内部/存储错误（`storage`） |

> 预算超限（P0/P1_min 超预算）是"可恢复前置阻断"：退出码复用 3（前置条件阻断类别），错误码用细分 `context_budget_exceeded` 区分场景（与 `world_not_initialized` 等同属 `precondition_blocked` 通用码的细分码）。不新增退出码数值，避免扩大 §A 退出码集合。外部消费者据错误码区分"硬前置阻断"与"预算不足可恢复（调高预算或拆章）"。

### `novel residue write`

| 退出码 | 场景 |
|---|---|
| `0` | 成功写入残余或标记为空 |
| `2` | `<chapter-id>` 缺失，或 `--content`/`--empty` 均缺/同时出现（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；章节已 approved 或卷已归档（`precondition_blocked`） |
| `6` | 章节不存在（`chapter_not_found`）；`--content` 文件不存在（`file_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel residue get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功读取残余 |
| `2` | `<chapter-id>` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `5` | 残余文件被外部修改（`content_modified_externally`） |
| `6` | 章节不存在（`chapter_not_found`）；无残余记录（`residue_not_found`）；残余文件缺失（`file_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel phase-log add`

| 退出码 | 场景 |
|---|---|
| `0` | 成功新增四相日志 |
| `2` | `<chapter-id>`/`--phase`/`--dimension`/`--note` 缺失，或维度非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；卷已归档（`precondition_blocked`） |
| `6` | 章节不存在（`chapter_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel phase-log list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出（无日志时为空列表） |
| `2` | `<chapter-id>` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 章节不存在（`chapter_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel verdict set-mainplot-landing`

| 退出码 | 场景 |
|---|---|
| `0` | 成功写入裁决 |
| `2` | 参数错误：`<chapter-id>`、`--node-id` 缺失或 `--achieved` 非 0/1 |
| `3` | 前置条件阻断：世界未初始化或章节已 approved |
| `20` | 章节不存在 |
| `21` | 内容已被外部修改（hash mismatch） |
| `70` | 内部/存储错误 |

### `novel verdict get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功查询裁决 |
| `2` | 参数错误：`<chapter-id>` 或 `--node-id` 缺失 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 裁决不存在（`verdict_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel verdict list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出裁决（含空列表） |
| `2` | 参数错误 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | `--chapter-id` 指定章节不存在（`chapter_not_found`） |
| `70` | 内部/存储错误（`storage`） |

## Volume Management Commands

### `novel volume create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建卷 |
| `2` | `<name>` 缺失或 `--order` 值非法（< 1） |
| `3` | 世界未初始化 |
| `4` | 卷名已存在（资源冲突） |
| `70` | 内部/存储错误 |

### `novel volume info`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出卷信息 |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel volume list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出卷（含空列表） |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel volume seal`

| 退出码 | 场景 |
|---|---|
| `0` | 封卷检查通过（干运行或已推进状态） |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 前置条件阻断：章节未 approved、涌现未处置、目标未达成、卷已封闭 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

典型阻断场景：

- **章节状态阻断**：卷内存在非 `approved` 状态的章节。
- **涌现处置阻断**：卷内存在未处置的涌现记录（预留逻辑）。
- **目标达成阻断**：卷的必达目标未达成（预留逻辑）。
- **卷已封闭**：卷状态为 `sealed` 或 `archived`，不可重复封卷。

### `novel volume archive`

| 退出码 | 场景 |
|---|---|
| `0` | 成功归档卷 |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 前置条件阻断：卷未封卷（状态非 `sealed`）或已归档 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel volume goal set`

| 退出码 | 场景 |
|---|---|
| `0` | 成功设置卷目标 |
| `2` | `<volume-id>` 或 `<mainplot-node-id>` 缺失/非法 |
| `3` | 前置条件阻断：卷已归档 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel volume goal get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出卷目标（含空列表） |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel volume goal remove`

| 退出码 | 场景 |
|---|---|
| `0` | 成功删除卷目标 |
| `2` | `<volume-id>` 或 `<goal-id>` 缺失或非法 |
| `3` | 前置条件阻断：卷已封闭或归档 |
| `6` | 卷或目标不存在 |
| `70` | 内部/存储错误 |

### `novel mainplot node create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建主线节点 |
| `2` | `<volume-id>` 或 `--title` 缺失/非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在或 target-chapters 中某章节不存在 |
| `70` | 内部/存储错误 |

### `novel mainplot node list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出（含空列表） |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel mainplot node get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出节点详情 |
| `2` | `<node-id>` 缺失或格式非法 |
| `3` | 世界未初始化 |
| `43` | 主线节点不存在 |
| `70` | 内部/存储错误 |

### `novel mainplot node update`

| 退出码 | 场景 |
|---|---|
| `0` | 成功更新状态 |
| `2` | `<node-id>` 或 `--achieved` 缺失/非法 |
| `3` | 世界未初始化 |
| `43` | 主线节点不存在 |
| `70` | 内部/存储错误 |

### `novel thread create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建线索 |
| `2` | `<volume-id>` 或 `--name` 缺失/非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在 |
| `42` | 线索名称冲突 |
| `70` | 内部/存储错误 |

### `novel thread bind`

| 退出码 | 场景 |
|---|---|
| `0` | 成功绑定线索 |
| `2` | `<thread-id>` 或 `--chapter` 缺失/非法，或 `--type` 非法 |
| `3` | 世界未初始化 |
| `6` | 线索或章节不存在 |
| `44` | 线索不存在 |
| `46` | 绑定已存在 |
| `70` | 内部/存储错误 |

### `novel thread list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出（含空列表） |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel thread query`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出（含空列表） |
| `2` | `--chapter` 缺失或非法 |
| `3` | 世界未初始化 |
| `6` | 章节不存在 |
| `70` | 内部/存储错误 |

### `novel thread update`

| 退出码 | 场景 |
|---|---|
| `0` | 成功更新状态 |
| `2` | `<thread-id>` 或 `--status` 缺失/非法 |
| `3` | 世界未初始化 |
| `44` | 线索不存在 |
| `70` | 内部/存储错误 |

### `novel emergence create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建涌现 |
| `2` | `<volume-id>`、`--title` 或 `--description` 缺失/非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在或章节不存在 |
| `70` | 内部/存储错误 |

### `novel emergence rate`

| 退出码 | 场景 |
|---|---|
| `0` | 成功评分 |
| `2` | `<emergence-id>` 缺失，或四维度（`--impact`/`--coherence`/`--cost`/`--urgency`）缺失/任一评分越界 |
| `3` | 世界未初始化 |
| `41` | 非法状态转换：当前状态不是 `pending` |
| `45` | 涌现不存在 |
| `70` | 内部/存储错误 |

### `novel emergence decide`

| 退出码 | 场景 |
|---|---|
| `0` | 成功决策 |
| `2` | `<emergence-id>`、`--decision` 或 `--reason` 缺失/非法 |
| `3` | 世界未初始化，或评分四维度不完整（`emergence_rating_incomplete`） |
| `41` | 非法状态转换：当前状态不是 `rated` |
| `45` | 涌现不存在 |
| `70` | 内部/存储错误 |

### `novel emergence execute`

| 退出码 | 场景 |
|---|---|
| `0` | 成功执行 |
| `2` | `<emergence-id>` 或 `--target` 缺失/非法 |
| `3` | 世界未初始化 |
| `6` | 目标章节不存在 |
| `41` | 非法状态转换：当前状态不是 `decided` 或决策不是 `accept` |
| `45` | 涌现不存在 |
| `70` | 内部/存储错误 |

### `novel emergence archive`

| 退出码 | 场景 |
|---|---|
| `0` | 成功归档 |
| `2` | `<emergence-id>` 缺失/非法 |
| `3` | 世界未初始化 |
| `41` | 非法状态转换：当前状态不是 `executed` |
| `45` | 涌现不存在 |
| `47` | 涌现已归档：不可修改已归档的涌现 |
| `70` | 内部/存储错误 |

### `novel emergence list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出（含空列表） |
| `2` | `<volume-id>` 缺失或非法，或 `--status` 非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在 |
| `70` | 内部/存储错误 |

### `novel emergence get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出涌现详情 |
| `2` | `<emergence-id>` 缺失或格式非法 |
| `3` | 世界未初始化 |
| `45` | 涌现不存在 |
| `70` | 内部/存储错误 |

## Event & Section Commands

### `novel event create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建事件 |
| `2` | `<volume-id>`/`--title` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；卷非 active（`volume_already_sealed`/`volume_already_archived`） |
| `6` | 卷不存在（`volume_not_found`） |
| `6` | 主线节点不存在（`mainplot_node_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel event get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出事件详情 |
| `2` | `<event-id>` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 事件不存在（`event_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel event list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出（无事件时为空列表） |
| `2` | `<volume-id>` 缺失或状态非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel event update`

| 退出码 | 场景 |
|---|---|
| `0` | 成功更新事件字段 |
| `2` | `<event-id>` 缺失或未提供任何字段（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；所属卷 archived（`volume_already_archived`） |
| `6` | 事件不存在（`event_not_found`） |
| `3` | 终态事件不可更新（`invalid_state_transition`） |
| `6` | 主线节点不存在（`mainplot_node_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel event status`

| 退出码 | 场景 |
|---|---|
| `0` | 成功推进事件状态 |
| `2` | `<event-id>`/`--to` 缺失，或状态非法，或非 deferred/converted 提供 `--follow-up`（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；deferred/converted 缺 `--follow-up`（`event_follow_up_required`）；所属卷 archived（`volume_already_archived`） |
| `6` | 事件不存在（`event_not_found`） |
| `3` | 非法状态转换（`invalid_state_transition`） |
| `70` | 内部/存储错误（`storage`） |

### `novel section create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建小节 |
| `2` | `--event`/`--title` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；事件所属卷非 active（`volume_already_sealed`/`volume_already_archived`） |
| `6` | 事件不存在（`event_not_found`） |
| `6` | 主线节拍不存在（`mainplot_node_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel section get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出小节详情 |
| `2` | `<section-id>` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 小节不存在（`section_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel section list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出（无小节时为空列表） |
| `2` | 参数非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 事件不存在（`event_not_found`） |
| `70` | 内部/存储错误（`storage`） |

## Character Commands

### `novel character create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建角色 |
| `2` | `<volume-id>`/`--name` 缺失，或活跃状态非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；卷非 active（`volume_already_sealed`/`volume_already_archived`） |
| `6` | 卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel character get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出角色详情 |
| `2` | `<character-id>` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 角色不存在（`character_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel character list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出（无角色时为空列表） |
| `2` | 活跃状态非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel character update`

| 退出码 | 场景 |
|---|---|
| `0` | 成功更新角色字段 |
| `2` | `<character-id>` 缺失或未提供任何字段（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；所属卷 archived（`volume_already_archived`）；迁入目标卷非 active（`volume_already_sealed`/`volume_already_archived`） |
| `6` | 角色不存在（`character_not_found`）；迁入目标卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel character status`

| 退出码 | 场景 |
|---|---|
| `0` | 成功推进角色活跃状态 |
| `2` | `<character-id>`/`--to` 缺失，或状态非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；所属卷 archived（`volume_already_archived`） |
| `6` | 角色不存在（`character_not_found`） |
| `3` | 同状态转换（`invalid_state_transition`） |
| `70` | 内部/存储错误（`storage`） |

### `novel character snapshot`

| 退出码 | 场景 |
|---|---|
| `0` | 成功登记快照 |
| `2` | `<character-id>`/`--kind`/`--content` 缺失，或 kind 非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；所属卷 archived（`volume_already_archived`）；active 角色 `--reactivation`（`invalid_state_transition`） |
| `6` | 角色不存在（`character_not_found`） |
| `70` | 内部/存储错误（`storage`） |

## Sideplot Commands

### `novel sideplot create`

| 退出码 | 场景 |
|---|---|
| `0` | 成功创建旁门 |
| `2` | `<volume-id>`/`--kind`/`--title` 缺失，或种类非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；卷非 active（`volume_already_sealed`/`volume_already_archived`） |
| `6` | 卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel sideplot get`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出旁门详情 |
| `2` | `<sideplot-id>` 缺失（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 旁门不存在（`sideplot_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel sideplot list`

| 退出码 | 场景 |
|---|---|
| `0` | 成功列出（无旁门时为空列表） |
| `2` | 种类/状态非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel sideplot update`

| 退出码 | 场景 |
|---|---|
| `0` | 成功更新旁门字段 |
| `2` | `<sideplot-id>` 缺失或未提供任何字段（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；终态旁门不可更新（`invalid_state_transition`）；所属卷 archived（`volume_already_archived`） |
| `6` | 旁门不存在（`sideplot_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel sideplot status`

| 退出码 | 场景 |
|---|---|
| `0` | 成功推进旁门状态 |
| `2` | `<sideplot-id>`/`--to` 缺失，或状态非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；非法转换/同状态/终态再转换（`invalid_state_transition`）；所属卷 archived（`volume_already_archived`） |
| `6` | 旁门不存在（`sideplot_not_found`） |
| `70` | 内部/存储错误（`storage`） |

## Cycle Commands

### `novel cycle status`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出创作周期阶段 |
| `2` | 未知子命令（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`） |
| `70` | 内部/存储错误（`storage`） |

### `novel cycle advance`

| 退出码 | 场景 |
|---|---|
| `0` | 成功推进阶段 |
| `2` | `--to` 缺失或阶段非法（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；跳步/回退/同阶段（`invalid_state_transition`）；阶段门禁未满足（`cycle_gate_blocked`） |
| `70` | 内部/存储错误（`storage`） |

### `novel cycle final-check`

| 退出码 | 场景 |
|---|---|
| `0` | 成功执行终检（含 `passed=false` 的只读结果） |
| `2` | 未知子命令（`usage`） |
| `3` | 世界未初始化（`world_not_initialized`）；非封典阶段（`final_check_not_in_phase`） |
| `70` | 内部/存储错误（`storage`） |

## Export & Verify Commands

### `novel export volume`

| 退出码 | 场景 |
|---|---|
| `0` | 成功导出（含未归档卷的 warning） |
| `2` | `<volume-id>` 缺失或非法 |
| `3` | 世界未初始化 |
| `6` | 卷不存在（`volume_not_found`） |
| `70` | 内部/存储错误 |

### `novel export chapter`

| 退出码 | 场景 |
|---|---|
| `0` | 成功导出 |
| `2` | `<chapter-id>` 缺失 |
| `3` | 世界未初始化 |
| `11` | 正文文件缺失（`file_not_found`） |
| `20` | 章节不存在（`chapter_not_found`） |
| `21` | 内容已被外部修改（`content_modified_externally`，hash mismatch） |
| `70` | 内部/存储错误 |

### `novel export full`

| 退出码 | 场景 |
|---|---|
| `0` | 成功导出（含 hash 失配 warnings、空世界） |
| `2` | 参数错误 |
| `3` | 世界未初始化 |
| `70` | 内部/存储错误 |

### `novel verify integrity`

| 退出码 | 场景 |
|---|---|
| `0` | 全部分项通过 |
| `2` | 参数错误 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `5` | 状态不一致：stale 裁决、归档卷内非 approved 章节等（`state_conflict`） |
| `11` | 正文文件缺失（`file_not_found`） |
| `21` | hash mismatch（`content_modified_externally`） |
| `70` | 悬空引用（`not_found`）或内部/存储错误（`storage`） |

### `novel verify boundary`

| 退出码 | 场景 |
|---|---|
| `0` | 无撞极（未检四极边界仅列入报告，不阻断） |
| `2` | 参数错误 |
| `3` | 世界未初始化（`world_not_initialized`）或存在撞极（`boundary_collision`） |
| `70` | 内部/存储错误（`storage`） |

### `novel verify convergence`

| 退出码 | 场景 |
|---|---|
| `0` | 遥测成功（空世界亦返回 0，`volumes: []`） |
| `2` | 参数错误 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `70` | 内部/存储错误（`storage`） |

## View Commands

### `novel view summary`

| 退出码 | 场景 |
|---|---|
| `0` | 汇总成功（空世界亦返回 0，全零计数） |
| `2` | 参数错误 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `70` | 内部/存储错误（`storage`） |

### `novel view entity`

| 退出码 | 场景 |
|---|---|
| `0` | 成功解析实体并返回邻域 |
| `2` | 参数错误：`<entity-type>` 非受控枚举或 `<id>` 缺失 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `6` | 实体不存在（按类型返回对应 `*_not_found`） |
| `70` | 内部/存储错误（`storage`） |

### `novel view graph`

| 退出码 | 场景 |
|---|---|
| `0` | 成功输出关系图（空世界返回 `nodes: []`、`edges: []`） |
| `2` | 参数错误 |
| `3` | 世界未初始化（`world_not_initialized`） |
| `70` | 内部/存储错误（`storage`） |
