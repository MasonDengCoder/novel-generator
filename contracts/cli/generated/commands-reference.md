# novel CLI 命令参考（自动生成）

> 本文件由 `contract-gen markdown` 自动生成，来源：命令契约注册表 + clap 语法树 + ErrorCatalog。
> 请勿手工编辑；权威语义契约以 `contracts/cli/commands.md` 为准。
> schemaVersion: contract-manifest/v1 · 命令总数：46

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
- [export](#export)
- [verify](#verify)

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

评分涌现：为 pending 状态的涌现打分并推进到 rated。

**参数**

| 参数 | 必填 | 说明 |
|---|---|---|
| `<EMERGENCE_ID>` | 是 | 涌现 ID |
| `--rating <0-10>` | 是 | 评分（0-10） |
| `--reason <TEXT>` | 是 | 评分理由 |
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

**可能错误**：`usage`（invalid_input，exit 2） · `world_not_initialized`（precondition，exit 3） · `emergence_not_found`（not_found，exit 6） · `invalid_state_transition`（precondition，exit 3） · `storage`（internal，exit 70）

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

