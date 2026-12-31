# CLI Error Codes Contract

> **本文件是 `novel` CLI 错误码字符串语义的唯一事实来源（SSOT）。** 仓库内其余文档（含 `docs/` 与 `reference/`）不得重复定义错误码表，只能引用本文件。
> 错误码字符串是稳定契约（错误对象 `code` 字段取值）。来源：`CLAUDE.md` §9、§10。
> 任何硬阻断 MUST 以非零退出码 + 结构化错误对象返回，不得静默降级为提示。

错误码字符串集合分两层：**§A 生效契约码**（有实现层 `ErrorCode` enum + golden + 契约测试背书，外部消费者可依赖）与 **§B 预留码**（登记语义意图与归属实现方向，未固化前外部消费者不得依赖）。

> 本文件与 `contracts/cli/exit-codes.md` 并列对称：`exit-codes.md` 管 `exitCode` 数值集合，本文件管 `code` 字符串集合。两者通过"错误码↔退出码映射"交叉引用，本文件不重复定义退出码语义。

> **V2 默认（契约治理默认化）**：CLI 默认错误协议为 V2，`--json` 失败输出为 `V2ErrorEnvelope`（错误 ID 在 `errorId` 字段，`code` 字段属 V1 弃用兼容路径），进程退出码与信封 `exitCode` **由错误类别派生**（`ErrorCatalog` 类别 → 固定类别码）。因此本文下方手写场景表中「退出码」列的**按实体细分值**（如 `11`/`20`/`21`/`41`–`47`）为 **V1 兼容期语义**，仅在调用路径显式选择 V1 时生效；默认路径下这些细分码收敛为类别码（`not_found`→`6`、`integrity`→`5`、`precondition`→`3`、`conflict`→`4`）。§A 自动生成表的「对应退出码」列由 `ErrorCatalog` 类别派生（默认路径权威值）；手写场景表用于 V1 兼容语义与场景索引。V1 物理移除由独立变更执行（须满足 `契约治理` 三条件齐备准则）。权威映射以 `ErrorCatalog` 为准。

## §A 生效契约码

> 以下错误码已由对应命令实现并通过契约测试固化，外部消费者层可依赖这些语义。后续新增命令时复用同一错误码集合，不得各自发明错误码字符串。

<!-- 错误码字符串 / 对应退出码（机器列）唯一源：novel_cli::errors::ErrorCode strum serialize；含义/固化来源（叙述列）为人可手改内容（drift 只锁机器列）。 -->
| 错误码 | 含义 | 对应退出码 | 固化来源 |
|---|---|---|---|
| `usage` | 非法或缺失的参数、非法枚举值、路径参数非法。 | `2` | init/info 命令族 |
| `precondition_blocked` | 命令所需的世界状态不满足（如未初始化、状态机不允许）。 | `3` | init/info 命令族 |
| `resource_conflict` | 资源已存在而拒绝操作（如 `.novel/` 已存在、约束重复定义）。 | `4` | init/info 命令族 |
| `external_modification` | 检测到绕过 CLI 的外部修改（正文 hash 不匹配等）。 | `5` | init/info 命令族 |
| `not_found` | 查询不存在的实体（如配置项、约束规则）。 | `6` | 项目引导 |
| `storage` | 内部异常、存储读写失败、迁移失败。 | `70` | init/info 命令族 |
| `setting_not_found` | 指定的配置项不存在。 | `6` | 项目引导 |
| `constraint_not_found` | 指定的约束规则不存在。 | `6` | 项目引导 |
| `constraint_already_exists` | 同 `(type, scope, name)` 的约束已存在。 | `4` | 项目引导 |
| `world_not_initialized` | 世界未初始化（`.novel/` 不存在）。 | `3` | init/info 命令族 |
| `chapter_not_found` | 章节 ID 不存在。 | `6` | 章节内容 |
| `content_modified_externally` | 正文文件已被外部修改（hash 失配）。 | `5` | 章节内容 |
| `file_not_found` | 输入文件或正文文件不存在。 | `6` | 章节内容 |
| `invalid_content` | 章节正文输入文件非 UTF-8 文本（编码或格式不可解析）。 | `2` | 章节内容 |
| `content_hash_mismatch` | 输入 JSON 中的 `contentHash` 与章节当前正文 hash 不匹配。 | `5` | 规则检查 |
| `stale_rule_checks` | 检查结果已过期（正文已修改），`--verify-hash` 验证失败。 | `5` | 规则检查 |
| `invalid_input` | 输入 JSON 格式错误或缺少必填字段。 | `2` | 规则检查 |
| `volume_not_found` | 指定的卷不存在。 | `6` | 卷管理 |
| `volume_already_sealed` | 卷已封闭，拒绝重复封卷或在 sealing/sealed 卷下新增/修改下属实体。 | `3` | 卷管理 |
| `chapters_not_approved` | 卷内存在非 `approved` 状态的章节，阻断封卷。 | `3` | 卷管理 |
| `emergences_not_handled` | 卷内存在未处置的涌现（`pending`/`rated`/`decided`），阻断封卷。 | `3` | 卷管理 |
| `goals_not_achieved` | 卷的必达目标对应主线节点未 `achieved=1`，阻断封卷。 | `3` | 卷管理 |
| `volume_not_sealed` | 卷状态非 `sealed`，拒绝归档。 | `3` | 卷管理 |
| `volume_already_archived` | 卷已归档，拒绝任何修改其卷属性或下属实体的写操作。 | `3` | 卷管理 |
| `invalid_state_transition` | 涌现状态机转换非法（跳过阶段、后退、重复）。 | `3` | 命运编织 |
| `thread_name_conflict` | 同一卷内线索名称重复。 | `4` | 命运编织 |
| `mainplot_node_not_found` | 主线节点 ID 不存在。 | `6` | 命运编织 |
| `thread_not_found` | 线索 ID 不存在。 | `6` | 命运编织 |
| `emergence_not_found` | 涌现 ID 不存在。 | `6` | 命运编织 |
| `binding_already_exists` | 同一线索与章节的组合已绑定。 | `4` | 命运编织 |
| `emergence_archived` | 不可修改已归档的涌现。 | `3` | 命运编织 |
| `emergence_rating_incomplete` | 涌现评分四维度（impact/coherence/cost/urgency）不完整，无法决策。 | `3` | 命运编织 |
| `residue_not_found` | 该章节尚无残余记录。 | `6` | 残余 |
| `context_budget_exceeded` | 上下文预算不足以装填必需 P0/P1_min 片段（可恢复——调高 `--budget` 或拆章）。 | `3` | Chapter Context Packet |
| `state_conflict` | 检测到状态不一致或版本冲突（如 `contentHash` 不匹配、stale 检查结果）。 | `5` | 规则检查 |



















































> 映射表是 `error-codes.md` 与 `exit-codes.md` 的交叉引用，不重复定义退出码语义：退出码数值与类别以 `exit-codes.md` §A 为准，错误码字符串以本文件 §A 为准。
> **通用码 `external_modification` 与细分码 `content_modified_externally` 显式区分**：通用码 `external_modification` → 退出码 `5`（状态冲突），细分码 `content_modified_externally` → 退出码 `21`（内容已被外部修改）。二者是不同错误码字符串、对应不同退出码，映射权威源为 `crates/novel-cli/src/errors/mod.rs::exit_code()`（`ExternalModification`→`5`、`ContentModifiedExternally`→`21`）。文档与代码冲突时以代码为准改文档，不得反向改代码。细分码 `content_modified_externally` 见下方细分表。

### 卷管理细分错误码（卷管理 / 归档与导出）

以下 7 个卷错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），补登本表使其成为生效契约码。退出码全部复用既有类别（`6`/`3`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `volume_not_found` | `not_found` | 指定的卷不存在。 | `novel volume info <id>`、`novel volume seal <id>`、`novel volume archive <id>`、`novel chapter create --volume <不存在>` | `6` |
| `volume_already_sealed` | `precondition_blocked` | 卷已封闭，拒绝重复封卷或在 sealing/sealed 卷下新增/修改下属实体。 | `novel volume seal <已封闭卷>`、`novel chapter create --volume <sealing/sealed卷>` | `3` |
| `chapters_not_approved` | `precondition_blocked` | 卷内存在非 `approved` 状态的章节，阻断封卷。 | `novel volume seal <id>` | `3` |
| `emergences_not_handled` | `precondition_blocked` | 卷内存在未处置的涌现（`pending`/`rated`/`decided`），阻断封卷。 | `novel volume seal <id>` | `3` |
| `goals_not_achieved` | `precondition_blocked` | 卷的必达目标对应主线节点未 `achieved=1`，阻断封卷。 | `novel volume seal <id>` | `3` |
| `volume_not_sealed` | `precondition_blocked` | 卷状态非 `sealed`，拒绝归档。 | `novel volume archive <未封卷>` | `3` |
| `volume_already_archived` | `precondition_blocked` | 卷已归档，拒绝任何修改其卷属性或下属实体的写操作。 | `novel volume archive <已归档卷>`、`novel chapter create --volume <archived卷>`、`novel chapter update <归档卷内章节>`、`novel emergence rate <归档卷内涌现>` | `3` |

> 以上卷错误码为细分码，JSON 输出的 `code` 字段优先使用细分码（如 `volume_already_archived`），便于外部消费者区分不同"前置条件阻断"场景。外部消费者也必须能处理通用码 `precondition_blocked`/`not_found` 兜底。

### 命运编织细分错误码（命运编织）

以下 7 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出，见 `crates/novel-cli/src/errors/mod.rs`），对应退出码 41–47（见 `exit-codes.md` §A）。退出码不复用既有通用类别（41–47 为 命运编织 专属码），此处补登细分 `code` 字符串使其成为生效契约码：

| 细分错误码 | 对应退出码 | 含义 | 示例命令 | 归属通用码（兜底） |
|---|---|---|---|---|
| `invalid_state_transition` | `41` | 涌现状态机转换非法（跳过阶段、后退、重复）。 | `novel emergence decide <未评分>`、`novel emergence execute <未决策>` | `precondition_blocked`（退出码 3 兜底，但 命运编织 场景优先用 41） |
| `thread_name_conflict` | `42` | 同一卷内线索名称重复。 | `novel thread create --name <重复名>` | `resource_conflict`（退出码 4 兜底） |
| `mainplot_node_not_found` | `43` | 主线节点 ID 不存在。 | `novel mainplot node get <不存在>`、`novel mainplot node update <不存在>` | `not_found`（退出码 6 兜底） |
| `thread_not_found` | `44` | 线索 ID 不存在。 | `novel thread bind <不存在>` | `not_found`（退出码 6 兜底） |
| `emergence_not_found` | `45` | 涌现 ID 不存在。 | `novel emergence rate <不存在>` | `not_found`（退出码 6 兜底） |
| `binding_already_exists` | `46` | 同一线索与章节的组合已绑定。 | `novel thread bind <已绑定组合>` | `resource_conflict`（退出码 4 兜底） |
| `emergence_archived` | `47` | 不可修改已归档的涌现。 | `novel emergence rate <已归档>`、`novel emergence archive <已归档>` | `precondition_blocked`（退出码 3 兜底） |

> 以上 命运编织 错误码为细分码，JSON 输出的 `code` 字段优先使用细分码（如 `thread_name_conflict`），便于外部消费者区分命运编织场景的不同失败类型。退出码 41–47 为 命运编织 专属码（见 `exit-codes.md` §A），与通用兜底码（3/4/6）不同——外部消费者处理时应以退出码 41–47 为准识别 命运编织 场景，细分 `code` 字符串供精确分支。契约测试见 `contracts/cli/contract-tests/{mainplot,thread,emergence}_contract_test.rs`。

### 事件与小节细分错误码（设定分层与滚动规划）

以下 3 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），退出码复用既有通用类别（`6`/`3`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `event_not_found` | `not_found` | 指定的事件不存在。 | `novel event get <不存在>`、`novel event update <不存在>`、`novel event status <不存在>`、`novel section create --event <不存在>` | `6` |
| `section_not_found` | `not_found` | 指定的小节不存在。 | `novel section get <不存在>` | `6` |
| `event_follow_up_required` | `precondition_blocked` | 事件收束为 `deferred`/`converted` 时未绑定后续去向。 | `novel event status <id> --to deferred`（缺 `--follow-up`） | `3` |

> 以上事件/小节错误码为细分码，JSON 输出的 `code` 字段优先使用细分码（如 `event_not_found`），便于外部消费者区分事件/小节场景的不同失败类型。事件状态机非法转换复用 `invalid_state_transition`（`precondition` 类别，V2 退出码 3）；主线节点引用缺失复用 `mainplot_node_not_found`（`not_found` 类别，V2 退出码 6）。契约测试见 `contracts/cli/contract-tests/{event,section}_contract_test.rs`。

### 角色细分错误码（角色）

以下 1 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），退出码复用既有通用类别（`6`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `character_not_found` | `not_found` | 指定的角色不存在。 | `novel character get <不存在>`、`novel character update <不存在>`、`novel character status <不存在>`、`novel character snapshot <不存在>` | `6` |

> 角色错误码为细分码，JSON 输出的 `code` 字段优先使用细分码（如 `character_not_found`）。角色活跃状态机非法转换复用 `invalid_state_transition`（`precondition` 类别，V2 退出码 3），重激活快照仅对 dormant 角色有效也复用 `invalid_state_transition`。契约测试见 `contracts/cli/contract-tests/character_contract_test.rs`。

### 旁门细分错误码（旁门）

以下 1 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），退出码复用既有通用类别（`6`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `sideplot_not_found` | `not_found` | 指定的旁门不存在或不属于本卷。 | `novel sideplot get <不存在>`、`novel sideplot update <不存在>`、`novel sideplot status <不存在>`、`novel event create --related-sideplot <不存在>` | `6` |

> 旁门错误码为细分码，JSON 输出的 `code` 字段优先使用细分码（如 `sideplot_not_found`）。旁门状态机非法转换（同状态/回退/终态再转换）复用 `invalid_state_transition`（`precondition` 类别，V2 退出码 3）。契约测试见 `contracts/cli/contract-tests/sideplot_contract_test.rs`。

### 裁决细分错误码（verdict get/list）

以下 1 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），退出码复用既有通用类别（`6`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `verdict_not_found` | `not_found` | 指定章节对指定主线节点的裁决不存在。 | `novel verdict get <chapter> --node-id <不存在节点>` | `6` |

> 裁决错误码为细分码，JSON 输出的 `code` 字段优先使用细分码（如 `verdict_not_found`）。`novel verdict list --chapter-id <不存在章节>` 复用 `chapter_not_found`（`not_found` 类别，V2 退出码 6）。契约测试见 `contracts/cli/contract-tests/m8_read_import_view_test.rs`。

### 创作周期细分错误码（创作周期）

以下 2 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），退出码复用既有通用类别（`precondition` 派生 `3`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `cycle_gate_blocked` | `precondition_blocked` | 创作周期阶段推进门禁未满足（阶段前置条件/终检 FAIL）。 | `novel cycle advance --to <phase>` 门禁不满足 | `3` |
| `final_check_not_in_phase` | `precondition_blocked` | 终检仅可在封典（finalization）阶段执行。 | `novel cycle final-check` 于非封典阶段 | `3` |

> 创作周期阶段非法推进（跳步/回退/同阶段/终态再推进）复用 `invalid_state_transition`（`precondition` 类别，V2 退出码 3）。契约测试见 `contracts/cli/contract-tests/cycle_contract_test.rs`。

### 撞极检测细分错误码（verify boundary）

以下 1 个错误码已在实现层 `ErrorCode` enum 注册（含 `as_str()` 输出），退出码复用既有通用类别（`precondition` 派生 `3`），不新增退出码：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `boundary_collision` | `precondition_blocked` | 存在撞极：绑定当前正文 hash 的 hard 约束违反（`rule_checks` 中 `severity='hard'` 且 `passed=0`）。 | `novel verify boundary` 检出撞极 | `3` |

> `novel verify boundary` 的 hard 违规错误对象 `details` 承载完整撞极检测报告（结构同 `json-schemas/verify-boundary.schema.json`），与成功路径报告同构；未检四极边界（hard 约束无当前 hash 检查）仅列入报告、不阻断（退出码仍 0）。`novel verify convergence`（收束遥测）只读、永远退出码 0，不新增错误码。契约测试见 `contracts/cli/contract-tests/verify_boundary_convergence_test.rs`。

### 命令场景复用（归档与导出）

`novel export volume/chapter/full` 与 `novel verify integrity` 不新增错误码字符串，全部复用 §A 既有码：

| 命令 | 错误码 | 场景 |
|---|---|---|
| `novel export volume` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel export volume` | `volume_not_found` | 卷不存在（退出码 6） |
| `novel export volume` | `storage` | 内部错误（退出码 70） |
| `novel export chapter` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel export chapter` | `chapter_not_found` | 章节不存在（退出码 20） |
| `novel export chapter` | `file_not_found` | 正文文件缺失（退出码 11） |
| `novel export chapter` | `content_modified_externally` | 正文 hash 失配（退出码 21） |
| `novel export full` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel export full` | `storage` | 内部错误（退出码 70） |
| `novel verify integrity` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel verify integrity` | `content_modified_externally` | 正文 hash 失配（退出码 21） |
| `novel verify integrity` | `file_not_found` | 正文文件缺失（退出码 11） |
| `novel verify integrity` | `state_conflict` | 状态不一致：stale 裁决、归档卷内非 approved 章节（退出码 5） |
| `novel verify integrity` | `not_found` | 悬空引用（退出码 70） |
| `novel verify integrity` | `storage` | 内部错误（退出码 70） |
| `novel verify boundary` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel verify boundary` | `boundary_collision` | 存在撞极（退出码 3） |
| `novel verify boundary` | `storage` | 内部错误（退出码 70） |
| `novel verify convergence` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel verify convergence` | `storage` | 内部错误（退出码 70） |

> 导出与验证命令的 hard 阻断统一复用既有错误码集合，外部消费者据错误码区分"未初始化 / 不存在 / 外部修改 / 状态不一致 / 悬空引用"等场景。

### 细分错误码（可选）

部分通用错误码在特定命令可使用更具体的变体，便于外部消费者区分处理：

| 细分错误码 | 归属通用码 | 含义 | 示例命令 | 对应退出码 |
|---|---|---|---|---|
| `content_modified_externally` | `external_modification` | 正文文件已被外部修改（hash 失配）。与通用码 `external_modification`（退出码 `5`）不同——细分码映射退出码 `21`（内容已被外部修改），与 §A `external_modification` 的 `5` 显式区分，二者不可混述。 | `novel chapter get/update/status`、`novel export chapter`、`novel verify integrity`、`novel chapter context`、`novel verdict set-mainplot-landing` | `21` |
| `setting_not_found` | `not_found` | 指定的配置项不存在。 | `novel setting get <name>` | `6` |
| `constraint_not_found` | `not_found` | 指定的约束规则不存在。 | `novel constraint render --type ... --scope ... --name ...` | `6` |
| `constraint_already_exists` | `resource_conflict` | 同 `(type, scope, name)` 的约束已存在。 | `novel constraint define ...` | `4` |
| `world_not_initialized` | `precondition_blocked` | 世界未初始化（`.novel/` 不存在）。 | 所有需要世界存在的命令 | `3` |
| `content_hash_mismatch` | `state_conflict` | 输入 JSON 中的 `contentHash` 与章节当前正文 hash 不匹配。 | `novel constraint check --chapter <id> --input <file>` | `5` |
| `stale_rule_checks` | `state_conflict` | 检查结果已过期（正文已修改），`--verify-hash` 验证失败。 | `novel constraint check --chapter <id> --list --verify-hash` | `5` |
| `invalid_input` | `usage` | 输入 JSON 格式错误或缺少必填字段。 | `novel constraint check --chapter <id> --input <file>` | `2` |
| `invalid_content` | `usage` | 章节正文输入文件非 UTF-8 文本（编码或格式不可解析）。 | `novel chapter update <id> --content <非 UTF-8 文件>` | `2` |
| `context_budget_exceeded` | `precondition_blocked` | 上下文预算不足以装填必需 P0/P1_min 片段（可恢复——调高 `--budget` 或拆章）。 | `novel chapter context <id> --view <v> --budget <n>` | `3` |

> 细分错误码是实现层内部标识，JSON 输出的 `code` 字段应优先使用细分码（如 `setting_not_found`），以便外部消费者区分不同"不存在"场景。但外部消费者也必须能处理通用码（如 `not_found`）兜底。

### 命令场景复用（状态机与裁决）

`novel chapter status <id> <target-status>` 与 `novel verdict set-mainplot-landing <chapter-id> --node-id <id> --achieved <0|1>` 不新增错误码字符串，全部复用 §A 既有码：

| 命令 | 错误码 | 场景 |
|---|---|---|
| `novel chapter status` | `usage` | `<id>` 缺失或 `<target-status>` 非四态之一（退出码 2） |
| `novel chapter status` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel chapter status` | `precondition_blocked` | 非法路径、门禁未满足、终态不可转换（退出码 3） |
| `novel chapter status` | `chapter_not_found` | 章节不存在（退出码 20） |
| `novel chapter status` | `content_modified_externally` | 正文 hash mismatch（退出码 21） |
| `novel chapter status` | `storage` | 事务提交失败等（退出码 70） |
| `novel verdict set-mainplot-landing` | `usage` | `<chapter-id>`、`--node-id` 缺失或 `--achieved` 非 0/1（退出码 2） |
| `novel verdict set-mainplot-landing` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel verdict set-mainplot-landing` | `precondition_blocked` | 章节已 approved，裁决不可改（退出码 3） |
| `novel verdict set-mainplot-landing` | `chapter_not_found` | 章节不存在（退出码 20） |
| `novel verdict set-mainplot-landing` | `content_modified_externally` | 正文 hash mismatch（退出码 21） |
| `novel verdict set-mainplot-landing` | `storage` | 事务提交失败等（退出码 70） |

> 门禁阻断（非法路径、正文未写入、hard 违规、裁决未达成、stale）统一使用 `precondition_blocked`（退出码 3），门禁 details 在错误对象中一次性列出全部失败项。裁决/检查的 stale 与 hash 失配在状态推进门禁内归入 `precondition_blocked`（退出码 3），不单独使用 `content_hash_mismatch`/`stale_rule_checks`（后者用于 `novel constraint check` 命令自身）。

### 命令场景复用（Chapter Context Packet）

`novel chapter context <chapter-id> --view <v> --budget <n> [--json]` 不新增退出码数值，全部复用 §A 既有类别（预算超限复用 3，靠细分 `context_budget_exceeded` 区分场景）：

| 命令 | 错误码 | 场景 |
|---|---|---|
| `novel chapter context` | `usage` | `<chapter-id>` 缺失、`--view` 缺失或非三枚举之一、`--budget` 缺失或非正整数（退出码 2） |
| `novel chapter context` | `world_not_initialized` | 世界未初始化（退出码 3） |
| `novel chapter context` | `context_budget_exceeded` | 预算不足以装填必需 P0/P1_min，返回部分 packet + audit.failures（退出码 3，可恢复——调高预算或拆章） |
| `novel chapter context` | `chapter_not_found` | 章节不存在（退出码 20） |
| `novel chapter context` | `content_modified_externally` | 正文 hash 失配（退出码 21，先于 budget 检查） |
| `novel chapter context` | `storage` | 内部错误（退出码 70） |

> 预算超限是"可恢复前置阻断"：退出码复用 3，错误码用细分 `context_budget_exceeded`（属 `precondition_blocked` 通用码）。错误对象含 `budget`（limit/used）与 `failures`（超限层与估算 used），让外部消费者区分"硬前置阻断"与"预算不足可恢复"。

## §B 预留码

> 以下码登记语义意图与归属实现方向，**对应命令实现并通过测试前不生效**，外部消费者 MUST NOT 依赖其语义。预留码不是当前生效契约。

| 错误码 | 语义意图 | 归属实现方向 |
|---|---|---|
| （无预留码） | - | - |

> 预留码登记的是语义意图，不是承诺。对应命令实现时可调整意图后再升格。预留码不阻塞任何当前行为。

### 预留码升格路径

某预留码对应的命令实现并通过契约测试后，在归档时时把该码从 §B 移至 §A，标注为生效契约码，外部消费者方可依赖其语义。

> 升格时须同时在 `errors/mod.rs` 的 `ErrorCode` enum 增加对应变体、补充 golden example 与契约测试，方可视为生效。升格前 §B 标注的语义意图可在实现时调整。
