# novel CLI 命令参考（自动生成）

> 本文件由 `contract-gen markdown` 自动生成，来源：命令契约注册表 + clap 语法树 + ErrorCatalog。
> 请勿手工编辑；权威语义契约以 `contracts/cli/commands.md` 为准。
> schemaVersion: contract-manifest/v1 · 命令总数：81

## 命令索引

- [init](#init)
- [info](#info)
- [setting](#setting)
- [constraint](#constraint)
- [chapter](#chapter)
- [verdict](#verdict)
- [volume](#volume)
- [mainplot](#mainplot)
- [thread](#thread)
- [emergence](#emergence)
- [residue](#residue)
- [phase-log](#phase-log)
- [event](#event)
- [section](#section)
- [character](#character)
- [sideplot](#sideplot)
- [cycle](#cycle)
- [export](#export)
- [verify](#verify)
- [view](#view)

---

## init

### `novel init <NAME> [OPTIONS]`

创建新世界：在目标目录下创建 .novel/ 目录结构与 SQLite 数据库，写入项目级元数据与 schemaVersion。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<NAME>` | 是 | 项目/世界名称，不得为空且不含路径分隔符 |
| `--path <DIR>` | 否 | 世界落点目录，默认当前工作目录 |
| `--json` | 否 | 输出稳定结构化 JSON |

**输出**：`human_readable` · `json_schema`: `info`

**可能错误**：`usage`（invalid_input，exit 2） · `resource_conflict`（conflict，exit 4） · `storage`（internal，exit 70）

**守卫**：（无）

---

## info

### `novel info [OPTIONS]`

输出当前世界基本信息与数据概况。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `info`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

---

## setting

### `novel setting set <name> <value> [OPTIONS]`

设置项目配置项：在 SQLite settings 表中插入或更新键值对配置（UPSERT 语义）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<name>` | 是 | 配置项名称 |
| `<value>` | 是 | 配置项值 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`silent_success`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel setting get <name> [OPTIONS]`

查询指定配置项的值。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<name>` | 是 | 配置项名称 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `setting-get`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `setting_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel setting list [OPTIONS]`

列出所有已定义的配置项。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `setting-list`

**可能错误**：`world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel setting render [OPTIONS]`

按受控 view 渲染设定注入视图。只读操作，受控 --view 名引用 views-scopes.md §A 组 1 冻结枚举。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--view <view>` | 是 | 受控视图名：intro|four-poles|world|style|summary|full|llm |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `setting-render`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel setting import [OPTIONS]`

从 JSON 文件批量导入配置项（UPSERT 语义，同名覆盖）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--input <FILE>` | 是 | 输入 JSON 文件路径（{"settings":[{"name":"...","value":"..."}]}） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `setting-import`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `invalid_input`（invalid_input，exit 2） · `storage`（internal，exit 70）

**守卫**：（无）

---

## constraint

### `novel constraint define [OPTIONS]`

定义创作约束规则：在 SQLite constraints 表中插入新约束。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--type <type>` | 是 | 约束类型（plot, character, world, style, custom） |
| `--scope <scope>` | 是 | 作用域（如 world, volume:v1, chapter:c1） |
| `--name <name>` | 是 | 约束名称 |
| `--content <content>` | 是 | 约束内容（纯文本） |
| `--severity <severity>` | 是 | 严重等级（info/warning/hard） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`silent_success`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `constraint_already_exists`（conflict，exit 4） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel constraint render [OPTIONS]`

查询约束规则。支持单条精确查询与受控批量两种参数互斥形态，均只读。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--type <type>` | 否 | 约束类型（单条精确查询形态） |
| `--scope <scope>` | 否 | 作用域：单条形态为自由字符串（如 world/volume:v1/chapter:c1）；受控形态为 world|volume|chapter 枚举（与 --view 同现时为受控形态） |
| `--name <name>` | 否 | 约束名称（单条精确查询形态） |
| `--view <view>` | 否 | 受控视图名（受控批量形态）：llm|human。出现 --view 即走受控形态分支，与 --type/--name 互斥 |
| `--chapter-id <chapter-id>` | 否 | 章节 ID（受控形态 --scope chapter 必填；--scope volume 可用于取章节所属卷） |
| `--volume-id <volume-id>` | 否 | 卷 ID 整数（受控形态 --scope volume 定位卷） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `constraint-render`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `constraint_not_found`（not_found，exit 6） · `volume_not_found`（not_found，exit 6） · `chapter_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel constraint list [OPTIONS]`

列出所有或指定 scope/severity 的约束规则。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--scope <scope>` | 否 | 按 scope 前缀过滤（如 volume: 匹配所有卷级约束） |
| `--severity <severity>` | 否 | 按 severity 过滤（info/warning/hard） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `constraint-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel constraint check [OPTIONS]`

规则检查结果管理：批量写入检查结果或查询指定章节的检查结果（含 stale 检测）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--chapter <chapter>` | 是 | 章节 ID |
| `--input <FILE>` | 否 | 输入 JSON 文件（批量写入检查结果） |
| `--list` | 否 | 查询检查结果 |
| `--verify-hash` | 否 | 强制验证检查结果的 content_hash 与当前章节一致 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`silent_success` · `json_schema`: `constraint-check-write` · `json_schema`: `constraint-check-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `content_hash_mismatch`（integrity，exit 5） · `stale_rule_checks`（integrity，exit 5） · `invalid_input`（invalid_input，exit 2） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel constraint import [OPTIONS]`

从 JSON 文件批量导入约束（幂等：复合主键冲突跳过并计入 skipped）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--input <FILE>` | 是 | 输入 JSON 文件路径（{"constraints":[{"constraintType":"...","scope":"...","name":"...","content":"...","severity":"..."}]}） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `constraint-import`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `invalid_input`（invalid_input，exit 2） · `storage`（internal，exit 70）

**守卫**：（无）

---

## chapter

### `novel chapter create <TITLE> [OPTIONS]`

创建新章节：在 SQLite chapters 表中插入记录，生成唯一 chapter-id。可选 --volume 将章节归属到指定卷。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<TITLE>` | 是 | 章节标题 |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--volume <VOLUME_ID>` | 否 | 归属卷 ID（可选）；传入时校验卷存在且状态为 active |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `chapter`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：volume-freeze-guard

### `novel chapter update <ID> [OPTIONS]`

写入章节正文：读取输入文件，计算 hash 和字数，原子写入正文文件并更新 SQLite 元数据。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<ID>` | 是 | 章节 ID（如 chapter-001） |
| `--content <FILE>` | 是 | 正文文件路径 |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`silent_success` · `json_schema`: `chapter`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `file_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `storage`（internal，exit 70）

**守卫**：chapter-approval-freeze

### `novel chapter get <ID> [OPTIONS]`

读取章节元数据和正文内容，重新计算正文 hash 与存储值对比检测外部修改。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<ID>` | 是 | 章节 ID（如 chapter-001） |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `chapter`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `file_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel chapter list [OPTIONS]`

列出所有章节的元数据摘要。--verify-hash 时逐个读取正文文件并计算 hash 检测外部修改。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出稳定结构化 JSON |
| `--verify-hash` | 否 | 验证章节正文 hash 一致性 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `chapter`

**可能错误**：`world_not_initialized`（precondition，exit 3） · `content_modified_externally`（integrity，exit 5） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel chapter reimport <ID> [OPTIONS]`

重新导入外部修改的正文：读取当前正文文件，重新计算 hash 和 word_count，更新 SQLite 元数据。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<ID>` | 是 | 章节 ID（如 chapter-001） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`silent_success`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `file_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel chapter status <ID> <TARGET-STATUS> [OPTIONS]`

推进章节状态至目标状态，在状态机不允许该转换时硬阻断。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<ID>` | 是 | 章节 ID（如 chapter-001） |
| `<TARGET-STATUS>` | 是 | 目标状态（outline/drafting/review/approved） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |
| `--json` | 否 | 输出稳定结构化 JSON |

**输出**：`human_readable` · `json_schema`: `chapter`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `precondition_blocked`（precondition，exit 3） · `invalid_state_transition`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#chapter-status

### `novel chapter context <ID> [OPTIONS]`

渲染 CLI canonical Chapter Context Packet：聚合 P0/P1 上下文片段，按 --budget 装填压缩省略。只读，不调用 LLM。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<ID>` | 是 | 章节 ID（如 chapter-001） |
| `--view <VIEW>` | 是 | 受控视图名：writer|verifier|repair（views-scopes.md §A 组 4） |
| `--budget <N>` | 是 | 上下文预算（正整数，token 估算） |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `chapter-context`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `context_budget_exceeded`（precondition，exit 3） · `file_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## verdict

### `novel verdict set-mainplot-landing <CHAPTER-ID> [OPTIONS]`

记录章节对主线节点的落地裁决，绑定写入时刻的正文 hash。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER-ID>` | 是 | 章节 ID（如 chapter-001） |
| `--node-id <ID>` | 是 | 主线节点 ID |
| `--achieved <0|1>` | 是 | 0=未达成，1=已达成 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |
| `--json` | 否 | 输出稳定结构化 JSON |

**输出**：`human_readable` · `json_schema`: `verdict`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `precondition_blocked`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：chapter-approval-freeze

### `novel verdict get <CHAPTER-ID> [OPTIONS]`

查询单个主线落地裁决（按章节 ID + 主线节点 ID 复合定位键精确查询）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER-ID>` | 是 | 章节 ID（如 chapter-001） |
| `--node-id <ID>` | 是 | 主线节点 ID |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `verdict-get`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `verdict_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel verdict list [OPTIONS]`

列出裁决：全量或按章节过滤（提供 --chapter-id 时校验章节存在）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--chapter-id <CHAPTER-ID>` | 否 | 按章节过滤（缺省列出全部裁决） |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `verdict-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## volume

### `novel volume create <NAME> [OPTIONS]`

创建新卷：在 SQLite volumes 表中插入新记录，状态为 active。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<NAME>` | 是 | 卷名称 |
| `--description <TEXT>` | 否 | 卷描述 |
| `--order <N>` | 否 | 卷序号（用于排序） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `resource_conflict`（conflict，exit 4） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel volume info <VOLUME_ID> [OPTIONS]`

查询单个卷的详细信息。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `volume-info`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel volume list [OPTIONS]`

列举所有卷，按 volume_order 升序排序。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `volume-list`

**可能错误**：`world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel volume seal <VOLUME_ID> [OPTIONS]`

执行封卷前置条件检查，通过后将卷状态推进到 sealing。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--dry-run` | 否 | 干运行：只检查前置条件，不修改卷状态 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `volume-seal-check`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `chapters_not_approved`（precondition，exit 3） · `volume_already_sealed`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#volume-seal

### `novel volume archive <VOLUME_ID> [OPTIONS]`

将 sealing 或 sealed 状态的卷归档到 archived。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_not_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#volume-archive

### `novel volume goal set <VOLUME_ID> <NODE_ID> [OPTIONS]`

为卷绑定主线节点目标。默认创建必达目标，--optional 标记为可选。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `<NODE_ID>` | 是 | 主线节点 ID |
| `--description <TEXT>` | 否 | 目标描述 |
| `--optional` | 否 | 标记为可选目标（默认为必达） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel volume goal get <VOLUME_ID> [OPTIONS]`

查询卷的所有目标。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `volume-goals`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel volume goal remove <VOLUME_ID> <GOAL_ID> [OPTIONS]`

删除卷目标。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `<GOAL_ID>` | 是 | 目标 ID |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

---

## mainplot

### `novel mainplot node create <VOLUME_ID> [OPTIONS]`

创建主线节点：在指定卷内创建一个主线情节锚点。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--title <TEXT>` | 是 | 主线节点标题 |
| `--description <TEXT>` | 否 | 主线节点描述 |
| `--target-chapters <IDS>` | 否 | 目标章节 ID 列表，逗号分隔（如：ch-001,ch-002） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `mainplot-node`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `chapter_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel mainplot node list <VOLUME_ID> [OPTIONS]`

列出卷内所有主线节点。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `mainplot-node-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel mainplot node get <NODE_ID> [OPTIONS]`

获取单个主线节点详情。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<NODE_ID>` | 是 | 主线节点 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `mainplot-node`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `mainplot_node_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel mainplot node update <NODE_ID> [OPTIONS]`

更新主线节点的达成状态。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<NODE_ID>` | 是 | 主线节点 ID |
| `--achieved <0|1>` | 是 | 达成状态：0=未达成，1=已达成 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `mainplot_node_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## thread

### `novel thread create <VOLUME_ID> [OPTIONS]`

创建线索：在指定卷内创建一个跨章节情节线。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--name <NAME>` | 是 | 线索名称 |
| `--description <TEXT>` | 否 | 线索描述 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `thread`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `thread_name_conflict`（conflict，exit 4） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel thread bind <THREAD_ID> [OPTIONS]`

绑定线索到章节：建立线索与章节的关联关系。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<THREAD_ID>` | 是 | 线索 ID |
| `--chapter <CHAPTER_ID>` | 是 | 章节 ID |
| `--type <TYPE>` | 否 | 绑定类型：mention、develop、resolve（默认：mention） |
| `--note <TEXT>` | 否 | 绑定备注 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `thread_not_found`（not_found，exit 6） · `chapter_not_found`（not_found，exit 6） · `binding_already_exists`（conflict，exit 4） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel thread list <VOLUME_ID> [OPTIONS]`

列出卷内所有线索。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `thread-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel thread query [OPTIONS]`

查询章节的所有线索绑定。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--chapter <CHAPTER_ID>` | 是 | 章节 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `thread-binding-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel thread update <THREAD_ID> [OPTIONS]`

更新线索状态。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<THREAD_ID>` | 是 | 线索 ID |
| `--status <STATUS>` | 是 | 线索状态：active、paused、resolved |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `thread_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## emergence

### `novel emergence create <VOLUME_ID> [OPTIONS]`

创建涌现：记录卷内出现的非规划内容机会。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--title <TEXT>` | 是 | 涌现标题 |
| `--description <TEXT>` | 是 | 涌现描述 |
| `--chapter <CHAPTER_ID>` | 否 | 发现涌现的章节 ID（可选） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `chapter_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel emergence rate <EMERGENCE_ID> [OPTIONS]`

评分涌现：为 pending 状态的涌现按四维度评分并推进到 rated。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EMERGENCE_ID>` | 是 | 涌现 ID |
| `--impact <0-10>` | 是 | 影响范围评分（0-10，必填） |
| `--coherence <0-10>` | 是 | 一致性评分（0-10，必填） |
| `--cost <0-10>` | 是 | 吸收成本评分（0-10，必填） |
| `--urgency <0-10>` | 是 | 处置紧迫度评分（0-10，必填） |
| `--rating <0-10>` | 否 | 综合评分（0-10，可选；缺省取四维度均值） |
| `--reason <TEXT>` | 否 | 评分理由（可选） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `emergence_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#emergence-state

### `novel emergence decide <EMERGENCE_ID> [OPTIONS]`

决策涌现：对已评分的涌现做出接受/延期/拒绝决策并推进到 decided。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EMERGENCE_ID>` | 是 | 涌现 ID |
| `--decision <accept|defer|reject>` | 是 | 决策：accept、defer、reject |
| `--reason <TEXT>` | 是 | 决策理由 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `emergence_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `emergence_rating_incomplete`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#emergence-state

### `novel emergence execute <EMERGENCE_ID> [OPTIONS]`

执行涌现：将已决策为 accept 的涌现标记为已执行并推进到 executed。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EMERGENCE_ID>` | 是 | 涌现 ID |
| `--target <CHAPTER_ID>` | 是 | 执行目标章节 ID |
| `--note <TEXT>` | 否 | 执行备注 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `emergence_not_found`（not_found，exit 6） · `chapter_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#emergence-state

### `novel emergence archive <EMERGENCE_ID> [OPTIONS]`

归档涌现：将已执行的涌现标记为已归档，冻结其记录。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EMERGENCE_ID>` | 是 | 涌现 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `emergence_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `emergence_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#emergence-state

### `novel emergence list <VOLUME_ID> [OPTIONS]`

列出卷内所有涌现。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--status <STATUS>` | 否 | 状态过滤：pending、rated、decided、executed、archived |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel emergence get <EMERGENCE_ID> [OPTIONS]`

获取单个涌现详情。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EMERGENCE_ID>` | 是 | 涌现 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `emergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `emergence_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## residue

### `novel residue write <CHAPTER_ID> [OPTIONS]`

写入残余正文或显式标记为空。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER_ID>` | 是 | 章节 ID |
| `--content <FILE>` | 否 | 残余正文文件路径（与 --empty 互斥） |
| `--empty` | 否 | 显式标记残余为空（与 --content 互斥） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `residue-write`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `file_not_found`（not_found，exit 6） · `precondition_blocked`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel residue get <CHAPTER_ID> [OPTIONS]`

读取章节残余。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER_ID>` | 是 | 章节 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `residue`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `residue_not_found`（not_found，exit 6） · `file_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `storage`（internal，exit 70）

**守卫**：（无）

---

## phase-log

### `novel phase-log add <CHAPTER_ID> [OPTIONS]`

新增一条四相日志。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER_ID>` | 是 | 章节 ID |
| `--phase <TEXT>` | 是 | 阶段名（如 birth/dwell/decay/death，可自定义） |
| `--dimension <DIM>` | 是 | 四相维度：setting|mainplot|emergence|pacing |
| `--note <TEXT>` | 是 | 备注 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `phase-log`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `precondition_blocked`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel phase-log list <CHAPTER_ID> [OPTIONS]`

列出章节的四相日志。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER_ID>` | 是 | 章节 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `phase-log-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## event

### `novel event create <VOLUME_ID> [OPTIONS]`

创建事件：在指定卷内创建承接卷目标或支线推进的情节单元。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--title <TEXT>` | 是 | 事件标题 |
| `--cause <TEXT>` | 否 | 事件原因 |
| `--expected-outcome <TEXT>` | 否 | 预期结果 |
| `--mainplot-node <NODE_ID>` | 否 | 主线绑定（主线节点 ID） |
| `--is-mainplot-critical` | 否 | 是否主线关键事件 |
| `--related-sideplot <SIDEPLOT_ID>` | 否 | 关联旁门（旁门 ID，须属于本卷） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `event`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `mainplot_node_not_found`（not_found，exit 6） · `sideplot_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel event get <EVENT_ID> [OPTIONS]`

获取单个事件详情。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EVENT_ID>` | 是 | 事件 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `event`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `event_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel event list <VOLUME_ID> [OPTIONS]`

列出卷内所有事件。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--status <STATUS>` | 否 | 状态过滤：planned、active、resolved、deferred、converted、failed |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `event-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel event update <EVENT_ID> [OPTIONS]`

更新事件的可变字段（未提供的字段保留原值）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EVENT_ID>` | 是 | 事件 ID |
| `--title <TEXT>` | 否 | 事件标题 |
| `--cause <TEXT>` | 否 | 事件原因 |
| `--expected-outcome <TEXT>` | 否 | 预期结果 |
| `--mainplot-node <NODE_ID>` | 否 | 主线绑定（主线节点 ID） |
| `--is-mainplot-critical <0|1>` | 否 | 是否主线关键：0=否，1=是 |
| `--related-sideplot <SIDEPLOT_ID>` | 否 | 关联旁门（旁门 ID，须属于本卷） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `event`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `event_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `mainplot_node_not_found`（not_found，exit 6） · `sideplot_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：state-machine.md#event-state

### `novel event status <EVENT_ID> [OPTIONS]`

推进事件状态：planned → active → resolved/deferred/converted/failed。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EVENT_ID>` | 是 | 事件 ID |
| `--to <STATUS>` | 是 | 目标状态：active、resolved、deferred、converted、failed |
| `--follow-up <TEXT>` | 否 | 后续去向（--to deferred/converted 时必填） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `event`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `event_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `event_follow_up_required`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#event-state

---

## section

### `novel section create [OPTIONS]`

创建小节：在指定事件下创建 context 分组单元。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--event <EVENT_ID>` | 是 | 所属事件 ID |
| `--title <TEXT>` | 是 | 小节标题 |
| `--map <TEXT>` | 否 | 地图/地点 |
| `--phase <TEXT>` | 否 | 阶段 |
| `--time <TEXT>` | 否 | 时间 |
| `--scene-intent <TEXT>` | 否 | 场景意图 |
| `--mainplot-beat <NODE_ID>` | 否 | 可选主线节拍（主线节点 ID） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `section`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `event_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `mainplot_node_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel section get <SECTION_ID> [OPTIONS]`

获取单个小节详情。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<SECTION_ID>` | 是 | 小节 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `section`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `section_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel section list [OPTIONS]`

列出小节（全部或按事件过滤）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--event <EVENT_ID>` | 否 | 按事件过滤 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `section-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `event_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

---

## character

### `novel character create <VOLUME_ID> [OPTIONS]`

创建角色：在指定卷内创建跨卷持久角色实体（姓名/身份/弧光/活跃状态）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--name <TEXT>` | 是 | 角色姓名 |
| `--identity <TEXT>` | 否 | 身份/定位 |
| `--arc <TEXT>` | 否 | 角色弧光 |
| `--active-status <STATUS>` | 否 | 活跃状态：active、dormant（默认 active） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `character`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel character get <CHARACTER_ID> [OPTIONS]`

获取单个角色详情（含当前快照与重激活快照）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHARACTER_ID>` | 是 | 角色 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `character`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `character_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel character list [OPTIONS]`

列出角色（可选按卷与活跃状态过滤）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--volume <VOLUME_ID>` | 否 | 按卷过滤 |
| `--active-status <STATUS>` | 否 | 活跃状态过滤：active、dormant |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `character-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel character update <CHARACTER_ID> [OPTIONS]`

更新角色的可变字段（未提供的字段保留原值），可迁入目标卷。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHARACTER_ID>` | 是 | 角色 ID |
| `--name <TEXT>` | 否 | 角色姓名 |
| `--identity <TEXT>` | 否 | 身份/定位 |
| `--arc <TEXT>` | 否 | 角色弧光 |
| `--volume <VOLUME_ID>` | 否 | 迁入目标卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `character`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `character_not_found`（not_found，exit 6） · `volume_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#character-state

### `novel character status <CHARACTER_ID> [OPTIONS]`

推进角色活跃状态：active ↔ dormant 双向转换。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHARACTER_ID>` | 是 | 角色 ID |
| `--to <STATUS>` | 是 | 目标活跃状态：active、dormant |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `character`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `character_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#character-state

### `novel character snapshot <CHARACTER_ID> [OPTIONS]`

登记角色当前快照（必须标记 derived/inferred 并保留 sourceRefs），或登记 dormant 角色的重激活快照（--reactivation）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHARACTER_ID>` | 是 | 角色 ID |
| `--kind <KIND>` | 是 | 快照来源标记：derived、inferred |
| `--content <TEXT>` | 是 | 快照内容（心理/关系/资源/局面） |
| `--source-refs <TEXT>` | 否 | 快照 sourceRefs |
| `--reactivation` | 否 | 登记为 dormant 角色的重激活快照 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `character`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `character_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#character-state

---

## sideplot

### `novel sideplot create <VOLUME_ID> [OPTIONS]`

创建旁门：在指定卷内创建旁门元素（kind ∈ subplot/foreshadowing/payoff/promise），初始状态 open。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--kind <KIND>` | 是 | 旁门种类：subplot、foreshadowing、payoff、promise |
| `--title <TEXT>` | 是 | 旁门标题 |
| `--summary <TEXT>` | 否 | 摘要/内容 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `sideplot`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `volume_already_sealed`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel sideplot get <SIDEPLOT_ID> [OPTIONS]`

获取单个旁门详情。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<SIDEPLOT_ID>` | 是 | 旁门 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `sideplot`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `sideplot_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel sideplot list <VOLUME_ID> [OPTIONS]`

列出卷内旁门（可选按种类与状态过滤）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--kind <KIND>` | 否 | 种类过滤：subplot、foreshadowing、payoff、promise |
| `--status <STATUS>` | 否 | 状态过滤：open、planted、advanced、payoff、closed |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `sideplot-list`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel sideplot update <SIDEPLOT_ID> [OPTIONS]`

更新旁门的可变字段（未提供的字段保留原值；kind 不可变）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<SIDEPLOT_ID>` | 是 | 旁门 ID |
| `--title <TEXT>` | 否 | 旁门标题 |
| `--summary <TEXT>` | 否 | 摘要/内容 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `sideplot`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `sideplot_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#sideplot-state

### `novel sideplot status <SIDEPLOT_ID> [OPTIONS]`

推进旁门状态：open → planted → advanced → payoff|closed。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<SIDEPLOT_ID>` | 是 | 旁门 ID |
| `--to <STATUS>` | 是 | 目标状态：planted、advanced、payoff、closed |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `sideplot`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `sideplot_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `volume_already_archived`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#sideplot-state

---

## cycle

### `novel cycle status [OPTIONS]`

查看当前创作周期阶段（genesis/weaving/operation/finalization/complete）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `cycle-status`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#cycle-state

### `novel cycle advance [OPTIONS]`

推进创作周期到下一阶段（严格单步，携带阶段门禁）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--to <PHASE>` | 是 | 目标阶段：weaving、operation、finalization、complete |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `cycle-status`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `invalid_state_transition`（precondition，exit 3） · `cycle_gate_blocked`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#cycle-state

### `novel cycle final-check [OPTIONS]`

执行封典终检（仅封典阶段可用，返回 4 项检查结果与 PASS/FAIL）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `cycle-final-check`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `final_check_not_in_phase`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#cycle-state

---

## export

### `novel export volume <VOLUME_ID> [OPTIONS]`

导出单个卷的世界状态快照：组合卷信息与卷内下属实体，正文以字段嵌入，面向机器消费。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<VOLUME_ID>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式（export 默认即为 JSON，此开关用于契约兼容性） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`json_schema`: `export-volume`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel export chapter <CHAPTER_ID> [OPTIONS]`

导出单个章节的快照：章节元数据 + 正文 + 裁决 + 规则检查结果。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<CHAPTER_ID>` | 是 | 章节 ID |
| `--json` | 否 | 输出 JSON 格式（export 默认即为 JSON，此开关用于契约兼容性） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`json_schema`: `export-chapter`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `chapter_not_found`（not_found，exit 6） · `file_not_found`（not_found，exit 6） · `content_modified_externally`（integrity，exit 5） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel export full [OPTIONS]`

导出整个世界的全量快照：遍历所有卷及其下属实体，逐实体校验 hash，输出单一 JSON 对象。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式（export 默认即为 JSON，此开关用于契约兼容性） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`json_schema`: `export-full`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

---

## verify

### `novel verify integrity [OPTIONS]`

对世界状态做完整性验证：正文 hash 校验、引用完整性、状态一致性，输出可机读分层报告，hard 违规非零退出。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 分层报告（默认即 JSON） |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`json_schema`: `verify-integrity`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `content_modified_externally`（integrity，exit 5） · `file_not_found`（not_found，exit 6） · `state_conflict`（integrity，exit 5） · `not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel verify boundary [OPTIONS]`

撞极检测：扫描绑定当前正文 hash 的 hard 约束违反（撞极）与未检四极边界，撞极存在时非零退出。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 报告 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`json_schema`: `verify-boundary`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `boundary_collision`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#boundary

### `novel verify convergence [OPTIONS]`

收束遥测：统计各卷朝主线目标收敛的进度（主线节点、必达目标、章节、线索、事件、旁门、涌现终态计数与收敛比），只读遥测，永远退出码 0。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 报告 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`json_schema`: `verify-convergence`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：state-machine.md#convergence

---

## view

### `novel view summary [OPTIONS]`

世界级实体计数与状态分布汇总（只读遥测，永远退出码 0）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `view-summary`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel view entity <ENTITY-TYPE> <ID> [OPTIONS]`

解析单个实体并返回其图节点与邻域关系（只读；实体不存在返回对应 not_found）。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<ENTITY-TYPE>` | 是 | 实体类型：volume|chapter|thread|event|section|character|sideplot|emergence|mainplot-node |
| `<ID>` | 是 | 实体 ID（如 chapter-001、th-1-001、卷整数 ID） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `view-entity`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `volume_not_found`（not_found，exit 6） · `chapter_not_found`（not_found，exit 6） · `thread_not_found`（not_found，exit 6） · `event_not_found`（not_found，exit 6） · `section_not_found`（not_found，exit 6） · `character_not_found`（not_found，exit 6） · `sideplot_not_found`（not_found，exit 6） · `emergence_not_found`（not_found，exit 6） · `mainplot_node_not_found`（not_found，exit 6） · `storage`（internal，exit 70）

**守卫**：（无）

### `novel view graph [OPTIONS]`

全量实体关系图：节点（9 类叙事实体）+ 有向边（归属、线索绑定、裁决落地、主线绑定等），只读。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <DIR>` | 否 | 世界所在目录，默认当前工作目录 |

**输出**：`human_readable` · `json_schema`: `view-graph`

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `storage`（internal，exit 70）

**守卫**：（无）

