# CLI Commands Contract

> 本文件记录已实现命令的语法、参数与语义。新增命令时按同模板增量补入。
> **SSOT 边界**：退出码的权威定义见 `exit-codes.md`（各命令退出码表为概要，冲突以 SSOT 为准）；结构化错误对象 `code` 值的权威定义见 `error-codes.md`；章节/涌现/卷状态机的合法转换、门禁与终态约束见 `state-machine.md`。本文件行为语义中引用的 `code` 值与状态转换描述均为概要，若与对应 SSOT 冲突以 SSOT 为准。

## `novel init`

创建新世界：在目标目录下创建 `.novel/` 目录结构与 SQLite 数据库，写入项目级元数据与 `schemaVersion`。

```
novel init <name> [--path <dir>] [--json]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<name>` | 是 | 项目/世界名称，不得为空且不含路径分隔符 |
| `--path <dir>` | 否 | 世界落点目录，默认当前工作目录 |
| `--json` | 否 | 输出稳定结构化 JSON |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 创建新世界：在目标目录下创建 .novel/ 目录结构与 SQLite 数据库，写入项目级元数据与 schemaVersion。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/info.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `resource_conflict` | conflict | `4` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 未提供 `--path` 时在当前工作目录创建 `.novel/`。
- 提供 `--path <dir>` 时在 `<dir>/.novel/` 下创建。`<dir>` 必须存在，否则退出码 2。
- 若 `<dir>/.novel/` 已存在，拒绝创建，不覆盖任何文件，退出码 4。
- 创建结构：`.novel/novel.db`、`.novel/content/chapters/`、`.novel/content/residues/`、`.novel/content/reports/`、`.novel/tmp/`、`.novel/locks/`。
- `.novel/` 不得落在 novel-generator 仓库根目录下；目标路径为仓库根时给出警告。

## `novel info`

输出当前世界基本信息与数据概况。

```
novel info [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 输出当前世界基本信息与数据概况。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/info.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 在已初始化的世界目录执行，输出项目名称、数据库路径、创建时间、`schemaVersion` 与各实体计数。
- `--json` 输出顶层对象至少含：`schemaVersion`、`projectName`、`dbPath`、`createdAt`、`counts`。
- 无 `--json` 输出人读键值格式。
- `--path <dir>` 必须存在，否则退出码 2。
- 当前目录（或 `--path`）无 `.novel/` 时退出码 3（前置条件阻断）。

## `novel setting set`

设置项目配置项：在 SQLite `settings` 表中插入或更新键值对配置。

```
novel setting set <name> <value> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<name>` | 是 | 配置项名称 |
| `<value>` | 是 | 配置项值 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 设置项目配置项：在 SQLite settings 表中插入或更新键值对配置（UPSERT 语义）。
- 输出形态：静默成功（无输出）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 采用 UPSERT 语义：若 `<name>` 已存在则覆盖更新，否则插入新行。
- 不保留历史版本，当前值即权威值。
- 世界未初始化时返回退出码 3。
- 成功后无输出（静默成功），退出码 0。

## `novel setting get`

查询指定配置项的值。

```
novel setting get <name> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<name>` | 是 | 配置项名称 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 查询指定配置项的值。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/setting-get.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `setting_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 人读格式输出：`<name>: <value>`
- JSON 格式输出顶层对象至少含：`schemaVersion`、`name`、`value`、`createdAt`。
- 配置项不存在时返回退出码 6，错误对象 `code: "setting_not_found"`。
- 世界未初始化时返回退出码 3。

## `novel setting list`

列出所有已定义的配置项。

```
novel setting list [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列出所有已定义的配置项。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/setting-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 人读格式输出表格，列：`Name`、`Value`、`Created At`。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`settings`（数组，每个元素含 `name`、`value`、`createdAt`）。
- 无配置项时人读输出 `No settings defined.`，JSON 输出 `settings: []`，退出码 0。
- 世界未初始化时返回退出码 3。

## `novel setting render`

按受控 view 渲染设定注入视图。只读操作：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。受控 `--view` 名引用 `contracts/cli/views-scopes.md` §A 组 1 冻结枚举。

```
novel setting render --view <view> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--view <view>` | 是 | 受控视图名：intro\|four-poles\|world\|style\|summary\|full\|llm |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 按受控 view 渲染设定注入视图。只读操作，受控 --view 名引用 views-scopes.md §A 组 1 冻结枚举。
- 输入约束 `view`：受控视图名 ∈ {intro,four-poles,world,style,summary,full,llm}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/setting-render.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。
- 按 view 名组合 settings 子集输出。`llm` 为预算内固定组合视图（intro∪four-poles∪world∪style 的并集，外部消费者默认写前入口所需最小设定子集），**不引入 `--budget` 参数**（预算化属 Chapter Context Packet）。
- JSON 格式输出顶层对象含：`schemaVersion`、`view`、`settings`（数组，每个元素含 `name`、`value`、`createdAt`、`sourceRefs`）。
- `sourceRefs` 每个元素为 `setting:<name>` 格式（按复合键字符串引用形态，见 `entity-ids-sourcerefs.md` §A），不含 rowid 或内部路径。
- 无匹配 settings 时输出 `settings: []`，退出码 0。
- 无 `--json` 输出人读格式，含 view 名与 settings 表格。
- `--view` 值非七枚举之一时返回退出码 2。
- 缺 `--view` 时返回退出码 2。
- 世界未初始化时返回退出码 3。

## `novel setting import`

从 JSON 文件批量导入配置项（UPSERT 语义，同名覆盖）。

```
novel setting import --input <file> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--input <file>` | 是 | 输入 JSON 文件路径，结构 `{"settings":[{"name":"...","value":"..."}]}` |
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 从 JSON 文件批量导入配置项（UPSERT 语义，同名覆盖）。
- 输入约束 `input`：JSON 文件路径，结构 `{"settings":[{"name":"...","value":"..."}]}`
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/setting-import.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `invalid_input` | invalid_input | `2` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 每个配置项含 `name`/`value`，`name` 非空；同名覆盖 value（UPSERT）。
- 整批在单一事务内提交：任一项写失败整体回滚，不留下半写入状态。
- 输入文件不可读、JSON 非法、形状错误或 `name` 为空时返回退出码 2（`invalid_input`）。
- JSON 格式输出顶层对象含：`schemaVersion`、`imported`（数组，每个元素含 `name`/`value`/`createdAt`）、`total`。
- 世界未初始化时返回退出码 3。

## `novel constraint define`

定义创作约束规则：在 SQLite `constraints` 表中插入新约束。

```
novel constraint define --type <type> --scope <scope> --name <name> --content <content> --severity <severity> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--type <type>` | 是 | 约束类型（plot, character, world, style, custom） |
| `--scope <scope>` | 是 | 作用域（如 world, volume:v1, chapter:c1） |
| `--name <name>` | 是 | 约束名称 |
| `--content <content>` | 是 | 约束内容（纯文本） |
| `--severity <severity>` | 是 | 严重等级（info/warning/hard） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 定义创作约束规则：在 SQLite constraints 表中插入新约束。
- 输入约束 `severity`：严重等级 ∈ {info,warning,hard}
- 输出形态：静默成功（无输出）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `constraint_already_exists` | conflict | `4` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 主键为 `(constraint_type, scope, name)` 复合键，允许不同 scope 下存在同名约束。
- 同 `(type, scope, name)` 约束已存在时返回退出码 4，错误对象 `code: "constraint_already_exists"`。
- `--severity` 值非法时返回退出码 2。
- 约束内容存储为纯文本，CLI 不验证格式，规则有效性由规则检查负责。
- 成功后无输出（静默成功），退出码 0。

## `novel constraint render`

查询约束规则。支持两种**参数互斥**形态，由参数组合路由：出现 `--view` 走受控批量形态，出现 `--type`/`--name` 走单条精确形态，两者同时出现返回退出码 2。两形态均只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。

### 形态一：单条精确查询

```
novel constraint render [--type <type>] [--scope <scope>] [--name <name>] [--view <view>] [--chapter-id <chapter-id>] [--volume-id <volume-id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--type <type>` | 否 | 约束类型（单条精确查询形态） |
| `--scope <scope>` | 否 | 作用域：单条形态为自由字符串（如 world/volume:v1/chapter:c1）；受控形态为 world\|volume\|chapter 枚举（与 --view 同现时为受控形态） |
| `--name <name>` | 否 | 约束名称（单条精确查询形态） |
| `--view <view>` | 否 | 受控视图名（受控批量形态）：llm\|human。出现 --view 即走受控形态分支，与 --type/--name 互斥 |
| `--chapter-id <chapter-id>` | 否 | 章节 ID（受控形态 --scope chapter 必填；--scope volume 可用于取章节所属卷） |
| `--volume-id <volume-id>` | 否 | 卷 ID 整数（受控形态 --scope volume 定位卷） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 查询约束规则。支持单条精确查询与受控批量两种参数互斥形态，均只读。
- 输入约束 `view/scope`：受控形态 view ∈ {llm,human}、scope ∈ {world,volume,chapter}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/constraint-render.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `constraint_not_found` | not_found | `6` |
| `volume_not_found` | not_found | `6` |
| `chapter_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel constraint list`

列出所有或指定 scope/severity 的约束规则。

```
novel constraint list [--scope <scope>] [--severity <severity>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--scope <scope>` | 否 | 按 scope 前缀过滤（如 volume: 匹配所有卷级约束） |
| `--severity <severity>` | 否 | 按 severity 过滤（info/warning/hard） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列出所有或指定 scope/severity 的约束规则。
- 输入约束 `severity`：严重等级 ∈ {info,warning,hard}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/constraint-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 人读格式输出表格，列：`Type`、`Scope`、`Name`、`Severity`、`Created At`（不含 `Content`）。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`constraints`（数组，每个元素含 `constraintType`、`scope`、`name`、`severity`、`createdAt`，不含 `content`）。
- `--scope <prefix>` 支持前缀过滤（如 `--scope volume:` 列出所有 `volume:*` 约束）。
- 无约束或过滤结果为空时人读输出 `No constraints found.`，JSON 输出 `constraints: []`，退出码 0。
- `--severity` 值非法时返回退出码 2。
- 世界未初始化时返回退出码 3。

## `novel constraint check`

规则检查结果管理：批量写入检查结果或查询指定章节的检查结果。

### 批量写入检查结果

```
novel constraint check --chapter <chapter> [--input <file>] [--list] [--verify-hash] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--chapter <chapter>` | 是 | 章节 ID |
| `--input <file>` | 否 | 输入 JSON 文件（批量写入检查结果） |
| `--list` | 否 | 查询检查结果 |
| `--verify-hash` | 否 | 强制验证检查结果的 content_hash 与当前章节一致 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 规则检查结果管理：批量写入检查结果或查询指定章节的检查结果（含 stale 检测）。
- 输入约束 `severity`：检查结果 severity ∈ {info,warning,hard}
- 输出形态：静默成功（无输出）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/constraint-check-write.schema.json`）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/constraint-check-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `content_hash_mismatch` | integrity | `5` |
| `stale_rule_checks` | integrity | `5` |
| `invalid_input` | invalid_input | `2` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 输入 JSON 格式：顶层对象包含 `contentHash`（字符串）和 `checks`（数组）。
- `checks` 数组每个元素包含：`constraintType`、`constraintScope`、`constraintName`、`severity`（取值 `info`/`warning`/`hard`）、`passed`（布尔值）、`description`（可选）、`location`（可选）。
- CLI 验证 `contentHash` 与章节当前正文 hash 一致；不一致时返回退出码 5，错误对象 `code: "content_hash_mismatch"`。
- `checks` 是该章节针对当前正文 hash 的完整有效检查集。CLI 在校验整个输入成功后，以单一事务删除该章节旧检查集并写入新检查集；成功重检后，`--list` 与状态门禁只消费新检查集。
- 正文更新后、成功重检前，旧检查仍为 stale，`--list --verify-hash` 保持硬阻断。替换事务任一步失败时整体回滚，不得删除或部分覆盖提交前的检查集。
- 章节不存在时返回退出码 20，错误对象 `code: "chapter_not_found"`。
- JSON 格式错误或缺少必填字段时返回退出码 2，错误对象 `code: "invalid_input"`。
- 任一检查结果 `severity` 取值非 `info`/`warning`/`hard` 时返回退出码 2，错误对象 `code: "invalid_input"`。
- 成功时人读格式静默（无输出），JSON 格式输出 `{schemaVersion, success: true, message}`（见 `json-schemas/constraint-check-write.schema.json`）。

## `novel constraint import`

从 JSON 文件批量导入约束（幂等：复合主键冲突跳过并计入 skipped）。

```
novel constraint import --input <file> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--input <file>` | 是 | 输入 JSON 文件路径，结构 `{"constraints":[{"constraintType":"...","scope":"...","name":"...","content":"...","severity":"..."}]}` |
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 从 JSON 文件批量导入约束（幂等：复合主键冲突跳过并计入 skipped）。
- 输入约束 `severity`：严重等级 ∈ {info,warning,hard}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/constraint-import.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `invalid_input` | invalid_input | `2` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 每个约束含 `constraintType`（plot/character/world/style/custom）、`scope`、`name`、`content`、`severity`（info/warning/hard），三项 name/scope/content 均非空。
- 幂等语义：复合主键 `(constraint_type, scope, name)` 已存在时跳过该条（计入 `skipped`），不中断整批导入。
- 整批在单一事务内提交：存储错误时整体回滚；冲突跳过非致命。
- 输入文件不可读、JSON 非法、枚举（`constraintType`/`severity`）非法或 name/scope/content 为空时返回退出码 2（`invalid_input`）。
- JSON 格式输出顶层对象含：`schemaVersion`、`imported`（新增约束键数组，形如 `type:scope:name`）、`skipped`（跳过键数组）、`importedCount`、`skippedCount`。
- 世界未初始化时返回退出码 3。

## `novel chapter create`

创建新章节：在 SQLite `chapters` 表中插入记录，生成唯一 chapter-id。可选 `--volume` 将章节归属到指定卷。

```
novel chapter create <title> [--json] [--volume <volume_id>] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<title>` | 是 | 章节标题 |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--volume <volume_id>` | 否 | 归属卷 ID（可选）；传入时校验卷存在且状态为 active |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 创建新章节：在 SQLite chapters 表中插入记录，生成唯一 chapter-id。可选 --volume 将章节归属到指定卷。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/chapter.schema.json`）
- 状态机/guard 引用：`volume-freeze-guard`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 生成递增 chapter-id（格式 `chapter-NNN`，NNN 为三位数序号）。
- 在 SQLite `chapters` 表插入记录：`id`、`title`、`content_path`、`content_hash`（空内容的 hash）、`word_count`（0）、`volume_id`（传入 `--volume` 时为该卷 ID，否则留空）、`created_at`、`updated_at`。
- `content_path` 设为 `.novel/content/chapters/<id>.md`，但不立即创建文件（由 `novel chapter update` 写入）。
- 人读格式输出章节 ID 和标题。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`id`、`title`、`createdAt`。传入 `--volume` 且成功时追加 `volumeId` 字段（字符串化整数）；不传时不出现该字段。
- 标题为空时返回退出码 2。
- 世界未初始化时返回退出码 3。
- `--volume` 指向的卷不存在时返回退出码 6（`volume_not_found`）；卷非 `active` 状态（sealing/sealed）返回退出码 3（`volume_already_sealed`），archived 返回退出码 3（`volume_already_archived`）；`--volume` 非整数返回退出码 2。

## `novel chapter update`

写入章节正文：读取输入文件，计算 hash 和字数，原子写入正文文件并更新 SQLite 元数据。

```
novel chapter update <id> --content <file> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<id>` | 是 | 章节 ID（如 chapter-001） |
| `--content <file>` | 是 | 正文文件路径 |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 写入章节正文：读取输入文件，计算 hash 和字数，原子写入正文文件并更新 SQLite 元数据。
- 输出形态：静默成功（无输出）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/chapter.schema.json`）
- 状态机/guard 引用：`chapter-approval-freeze`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `file_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 检查章节存在、未归档（卷 archived 时拒绝）、未 approved（终态冻结，approved 后不得修改正文，见 `state-machine.md`）。
- 读取输入文件内容，验证 UTF-8 编码。
- 写入临时文件 `.novel/tmp/<uuid>.md`。
- 计算正文 SHA-256 hash 和 word_count（去除 Markdown 标记，中文按字符计数）。
- 在 SQLite transaction 中更新 `chapters` 表：`content_hash`、`word_count`、`updated_at`。
- 原子替换正式正文文件 `.novel/content/chapters/<id>.md`。
- 提交 SQLite transaction 并清理临时文件。
- 不带 `--json` 时成功后无输出（静默成功）；带 `--json` 时只在受控写入完整成功后输出单一 JSON 对象，字段为 `schemaVersion`、`id`、`contentHash`、`wordCount`、`updatedAt`。
- `--json` 失败输出遵循 `json-output.md` 的默认 V2 错误信封，错误 ID 与退出码类别以 `error-codes.md`、`exit-codes.md` 为 SSOT。
- 章节不存在、输入文件不存在、输入文件非 UTF-8、正文被外部修改、章节为 `approved` 或卷已冻结时均拒绝写入，不输出成功回执；具体门禁见 `state-machine.md`。

## `novel chapter get`

读取章节元数据和正文内容。

```
novel chapter get <id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<id>` | 是 | 章节 ID（如 chapter-001） |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 读取章节元数据和正文内容，重新计算正文 hash 与存储值对比检测外部修改。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/chapter.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `file_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 从 SQLite 读取章节元数据。
- 从 `.novel/content/chapters/<id>.md` 读取正文内容。
- 重新计算正文 hash，与 SQLite 存储的 hash 对比。
- 若 hash 不一致，返回退出码 21，提示正文已被外部修改。
- 若正文文件缺失，返回退出码 11。
- 人读格式输出多行文本：标题、字数、创建时间、更新时间、正文内容。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`id`、`title`、`content`、`wordCount`、`createdAt`、`updatedAt`。
- 章节不存在时返回退出码 20。

## `novel chapter list`

列出所有章节的元数据摘要。

```
novel chapter list [--json] [--verify-hash] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出稳定结构化 JSON |
| `--verify-hash` | 否 | 验证章节正文 hash 一致性 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列出所有章节的元数据摘要。--verify-hash 时逐个读取正文文件并计算 hash 检测外部修改。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/chapter.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `world_not_initialized` | precondition | `3` |
| `content_modified_externally` | integrity | `5` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 从 SQLite 读取所有章节元数据，按 `created_at` 升序排序。
- 默认不验证 hash（快速列出）。
- `--verify-hash` 时逐个读取正文文件并计算 hash，检测外部修改。
- 若启用 `--verify-hash` 且发现任一章节 hash 不一致，返回退出码 21，JSON 输出中标记 `hashVerified: false` 和 `hashMismatch: true`。
- 人读格式输出表格，列：`ID`、`Title`、`Word Count`、`Created At`、`Updated At`。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`chapters`（数组，每个元素含 `id`、`title`、`wordCount`、`createdAt`、`updatedAt`）。
- 启用 `--verify-hash` 时，JSON 每个章节元素增加 `hashVerified`（布尔）和 `hashMismatch`（布尔，仅在不一致时为 true）字段。
- 无章节时人读输出 `No chapters found.`，JSON 输出 `chapters: []`，退出码 0。

## `novel chapter reimport`

重新导入外部修改的正文：读取当前正文文件，重新计算 hash 和 word_count，更新 SQLite 元数据。

```
novel chapter reimport <id> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<id>` | 是 | 章节 ID（如 chapter-001） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 重新导入外部修改的正文：读取当前正文文件，重新计算 hash 和 word_count，更新 SQLite 元数据。
- 输出形态：静默成功（无输出）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `file_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 读取 `.novel/content/chapters/<id>.md` 当前内容（包含外部修改）。
- 重新计算 SHA-256 hash 和 word_count。
- 在 SQLite transaction 中更新 `chapters` 表：`content_hash`、`word_count`、`updated_at`。
- 成功后无输出（静默成功），退出码 0。
- 章节不存在时返回退出码 20。
- 正文文件缺失时返回退出码 11。

## `novel chapter status`

推进章节状态至目标状态，在状态机不允许该转换时硬阻断。

```
novel chapter status <id> <target-status> [--path <dir>] [--json]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<id>` | 是 | 章节 ID（如 chapter-001） |
| `<target-status>` | 是 | 目标状态（outline/drafting/review/approved） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |
| `--json` | 否 | 输出稳定结构化 JSON |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 推进章节状态至目标状态，在状态机不允许该转换时硬阻断。
- 输入约束 `target-status`：目标状态 ∈ {outline,drafting,review,approved}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/chapter.schema.json`）
- 状态机/guard 引用：`state-machine.md#chapter-status`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `precondition_blocked` | precondition | `3` |
| `invalid_state_transition` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 合法前向转换：`outline → drafting`、`drafting → review`、`review → approved`。
- 合法回退转换：`review → drafting`、`review → outline`（跳过门禁，仍检测外部修改）。
- `approved` 为终态，不可转换为任何其他状态。
- 进入 `review` 需满足全部前置门禁（正文已写入、无 hard 违规、裁决 achieved=1 且绑定当前 hash、无 stale、残余已写入或显式为空、四相日志已写入、正文未被外部修改），见 `state-machine.md`。
- 进入 `approved` 需当前为 `review` 且 review 门禁仍满足、正文未被外部修改。
- 合法值但非法路径在 guard 层拒绝，错误对象给出当前状态与允许的目标状态。
- 在 SQLite 事务中更新 `chapters.status` 与 `updated_at`，门禁失败时不修改状态。
- 人读格式输出推进结果（如 `✓ 章节状态已更新：drafting → review`）。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`id`、`status`、`updatedAt`。
- 世界未初始化时返回退出码 3。章节不存在时返回退出码 20。正文被外部修改时返回退出码 21。门禁/路径阻断时返回退出码 3。

## `novel chapter context`

渲染 CLI canonical Chapter Context Packet：聚合章节写作前/验证前/修复前所需的 P0/P1 上下文片段（hard 约束、裁决、检查结果、章节状态/hash、线索绑定、关联主线节点、卷目标、上章残余正文），按 `--budget` 装填压缩省略，输出含 fragments/audit/overflow 的稳定结构。只读操作：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机、不调用 LLM。受控 `--view` 名引用 `contracts/cli/views-scopes.md` §A 组 4 冻结枚举。

```
novel chapter context <id> --view <view> --budget <n> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<id>` | 是 | 章节 ID（如 chapter-001） |
| `--view <view>` | 是 | 受控视图名：writer\|verifier\|repair（views-scopes.md §A 组 4） |
| `--budget <n>` | 是 | 上下文预算（正整数，token 估算） |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 渲染 CLI canonical Chapter Context Packet：聚合 P0/P1 上下文片段，按 --budget 装填压缩省略。只读，不调用 LLM。
- 输入约束 `view`：受控视图名 ∈ {writer,verifier,repair}（views-scopes.md §A 组 4）
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/chapter-context.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `context_budget_exceeded` | precondition | `3` |
| `file_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机、不调用 LLM、不生成正文或 Chapter Task List。
- 装填 P0（Authority/Gate，不可压缩）：hard 约束（章级三层叠加的 severity=hard 子集）、章节裁决（achieved 状态）、规则检查结果（含 stale 标记，content_hash 与当前正文 hash 比对）、章节状态与 content_hash。
- 装填 P1（Chapter Contract 最小集 + 关键绑定，不可压缩）：本章线索绑定、关联主线节点（target_chapters 含本章的节点）、卷目标、上章残余正文尾部片段（同卷按 created_at 上一章正文尾部）。
- 无数据支撑的层（章契约 must/may_deviate、角色快照、支线局面等无实体表）输出 `overflow.omitted` 记录（`reason: "no_data_backing_table"`），不报错，退出码 0。
- `--budget` 装填压缩省略机制：先装 P0，再装 P1_min，每次累加 used；每次压缩（full→summary）记 `audit.compressed`，每次省略记 `overflow.omitted`。P0 或 P1_min 超限返回结构化失败（部分 packet + `audit.failures` + 非零退出码，见退出码 3 + `context_budget_exceeded`）。
- token 估算用字符近似（无 tokenizer 依赖）。
- 三 view 差异化在 service 层按 view 过滤 fragment 集合：`writer` 偏章契约/残余/线索，`verifier` 偏 hard/裁决/检查，`repair` 偏失败项/可修复空间。renderer 不感知 view 差异。
- 装填正文残余时重算 SHA-256 与 `chapters.content_hash` 对比；失配返回退出码 21（`content_modified_externally`），与 `chapter get`/`export chapter` 一致的外部修改检测语义。hash 失配先于 budget 检查。
- JSON 格式输出顶层对象含：`schemaVersion`、`chapterId`、`view`、`budget`（含 `limit` 与 `used` 整数）、`fragments`（数组，每个元素含 `id`、`type`、`priority`、`sourceRefs`、`content`）、`audit`（含 `compressed` 与 `failures` 数组）、`overflow`（含 `omitted` 数组）（见 `json-schemas/chapter-context.schema.json`）。
- 每个 fragment 的 `sourceRefs` 复用既有按复合键字符串引用形态（见 `entity-ids-sourcerefs.md` §A）：constraint `constraint:<type>:<scope>:<name>`、verdict `verdict:<chapter-id>:<node-id>`、chapter `chapter:<chapter-id>`、thread `thread:<thread-id>`、mainplot `mainplot:<node-id>`、volume_goal `volume_goal:<volume-id>:<goal-id>`。不含 rowid 或内部路径。
- 无 `--json` 输出人读多行文本（view/budget 摘要 + fragment 列表 + audit/overflow 摘要），不含 ANSI/旁白。
- `<chapter-id>` 指向的章节不存在时返回退出码 20，错误对象 `code: "chapter_not_found"`。
- `--view` 值非三枚举之一时返回退出码 2。
- 缺 `--view` 或 `--budget` 时返回退出码 2。
- `--budget` 非正整数时返回退出码 2。
- 世界未初始化时返回退出码 3。

## `novel residue write`

写入残余正文或显式标记残余为空。残余与正文分离存储（`.novel/content/residues/<chapter-id>.md` 文件 + SQLite 元数据索引，hash 检测外部修改）。

```
novel residue write <chapter-id> (--content <file> | --empty) [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter-id>` | 是 | 章节 ID（如 chapter-001） |
| `--content <file>` | 二选一 | 残余正文文件路径（UTF-8） |
| `--empty` | 二选一 | 显式标记残余为空 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 写入残余正文或显式标记为空。`--content` 与 `--empty` 互斥，且必须提供其一，否则退出码 2。
- 章节不存在 → 退出码 6；章节 `approved` 或所属卷 `archived` → 退出码 3（`precondition_blocked`）。
- `--content`：校验 UTF-8 → 算 SHA-256 hash 与字数 → 原子写入 `.novel/content/residues/<id>.md` → UPSERT 索引（is_empty=0）。
- `--empty`：移除旧文件，UPSERT 索引（is_empty=1，空内容 hash）。
- JSON 输出：`schemaVersion`、`chapterId`、`contentHash`、`wordCount`、`isEmpty`、`updatedAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `file_not_found` | not_found | `6` |
| `precondition_blocked` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel residue get`

读取章节残余（含正文，hash 检测）。

```
novel residue get <chapter-id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter-id>` | 是 | 章节 ID（如 chapter-001） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 读取残余元数据 + 正文内容，重算 hash 比对检测外部修改。
- 无残余记录 → 退出码 6，错误对象 `code: "residue_not_found"`。
- `is_empty=1` 时正文为空串（不读文件）。
- JSON 输出：`schemaVersion`、`chapterId`、`contentHash`、`wordCount`、`isEmpty`、`content`、`createdAt`、`updatedAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `residue_not_found` | not_found | `6` |
| `file_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel phase-log add`

新增一条四相日志。

```
novel phase-log add <chapter-id> --phase <text> --dimension <dim> --note <text> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter-id>` | 是 | 章节 ID（如 chapter-001） |
| `--phase <text>` | 是 | 阶段名（默认约定 birth/dwell/decay/death，可自定义） |
| `--dimension <dim>` | 是 | 四相维度：setting\|mainplot\|emergence\|pacing |
| `--note <text>` | 是 | 备注 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 新增一条四相日志（id 格式 `ph-<seq>`，全局自增序号）。
- 四相维度：setting=设定吸收、mainplot=主线推进、emergence=涌现响应、pacing=节奏控制。
- 章节不存在 → 退出码 6；所属卷 `archived` → 退出码 3；维度非法 → 退出码 2（`usage`）。
- JSON 输出：`schemaVersion`、`id`、`chapterId`、`phase`、`dimension`、`note`、`createdAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `precondition_blocked` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel phase-log list`

列出章节的四相日志。

```
novel phase-log list <chapter-id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter-id>` | 是 | 章节 ID（如 chapter-001） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 列出章节的四相日志（按 created_at 升序）。
- 章节不存在 → 退出码 6。
- JSON 输出：`schemaVersion`、`chapterId`、`phases`（数组，元素含 `id`、`chapterId`、`phase`、`dimension`、`note`、`createdAt`）。
- 无日志时 `phases: []`，退出码 0。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel event create`

创建事件。

```
novel event create <volume-id> --title <text> [--cause <text>] [--expected-outcome <text>] [--mainplot-node <id>] [--is-mainplot-critical] [--related-sideplot <sideplot-id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume-id>` | 是 | 卷 ID |
| `--title <text>` | 是 | 事件标题 |
| `--cause <text>` | 否 | 事件原因 |
| `--expected-outcome <text>` | 否 | 预期结果 |
| `--mainplot-node <id>` | 否 | 主线绑定（主线节点 ID） |
| `--is-mainplot-critical` | 否 | 是否主线关键事件（出现即 true） |
| `--related-sideplot <sideplot-id>` | 否 | 关联旁门（旁门 ID，须属于本卷） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 创建事件（id 格式 `ev-<seq>`，全局三位序号），初始状态 `planned`。
- 卷不存在 → 退出码 6；卷非 active（sealing/sealed/archived）→ 退出码 3。
- 主线节点不存在 → 退出码 6。
- JSON 输出：`schemaVersion`、`id`、`volumeId`、`title`、`cause`、`expectedOutcome`、`mainplotNodeId`、`isMainplotCritical`、`relatedSideplot`、`status`、`followUp`、`resolvedAt`、`createdAt`、`updatedAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `mainplot_node_not_found` | not_found | `6` |
| `sideplot_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel event get`

获取单个事件详情。

```
novel event get <event-id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<event-id>` | 是 | 事件 ID（如 ev-001） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 事件不存在 → 退出码 6（`event_not_found`）。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `event_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel event list`

列出卷内事件。

```
novel event list <volume-id> [--status <status>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume-id>` | 是 | 卷 ID |
| `--status <status>` | 否 | 状态过滤：planned\|active\|resolved\|deferred\|converted\|failed |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 列出卷内事件（按创建时间升序）。
- 卷不存在 → 退出码 6；状态非法 → 退出码 2。
- JSON 输出：`schemaVersion`、`events`（数组，元素同 `event`）。
- 无事件时 `events: []`，退出码 0。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel event update`

更新事件字段（部分更新，未提供的字段保留原值）。

```
novel event update <event-id> [--title <text>] [--cause <text>] [--expected-outcome <text>] [--mainplot-node <id>] [--is-mainplot-critical <0|1>] [--related-sideplot <sideplot-id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<event-id>` | 是 | 事件 ID（如 ev-001） |
| `--title <text>` | 否 | 事件标题 |
| `--cause <text>` | 否 | 事件原因 |
| `--expected-outcome <text>` | 否 | 预期结果 |
| `--mainplot-node <id>` | 否 | 主线绑定（主线节点 ID） |
| `--is-mainplot-critical <0\|1>` | 否 | 是否主线关键：0=否，1=是 |
| `--related-sideplot <sideplot-id>` | 否 | 关联旁门（旁门 ID，须属于本卷） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 至少提供一个字段，否则退出码 2。
- 事件不存在 → 退出码 6；终态事件不可更新 → 退出码 3；所属卷 archived → 退出码 3；主线节点不存在 → 退出码 6。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `event_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `mainplot_node_not_found` | not_found | `6` |
| `sideplot_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel event status`

推进事件状态。

```
novel event status <event-id> --to <status> [--follow-up <text>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<event-id>` | 是 | 事件 ID（如 ev-001） |
| `--to <status>` | 是 | 目标状态：active\|resolved\|deferred\|converted\|failed |
| `--follow-up <text>` | 条件 | 后续去向（`--to deferred/converted` 时必填，其余状态禁止） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 状态机：`planned → active → resolved/deferred/converted/failed`，也允许 `planned` 直接收束到终态。
- 非法转换 → 退出码 3（`invalid_state_transition`）。
- `deferred`/`converted` 缺 `--follow-up` → 退出码 3（`event_follow_up_required`）；其余状态提供 `--follow-up` → 退出码 2。
- 终态写入 `resolvedAt`；所属卷 archived → 退出码 3。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `event_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `event_follow_up_required` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel section create`

创建小节。

```
novel section create --event <event-id> --title <text> [--map <text>] [--phase <text>] [--time <text>] [--scene-intent <text>] [--mainplot-beat <id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--event <event-id>` | 是 | 所属事件 ID（如 ev-001） |
| `--title <text>` | 是 | 小节标题 |
| `--map <text>` | 否 | 地图/地点 |
| `--phase <text>` | 否 | 阶段 |
| `--time <text>` | 否 | 时间 |
| `--scene-intent <text>` | 否 | 场景意图 |
| `--mainplot-beat <id>` | 否 | 可选主线节拍（主线节点 ID） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 创建小节（id 格式 `sec-<seq>`，全局三位序号），小节是 context 分组单元，不单独做最终收束判定。
- 事件不存在 → 退出码 6；事件所属卷非 active → 退出码 3；主线节拍不存在 → 退出码 6。
- JSON 输出：`schemaVersion`、`id`、`eventId`、`title`、`map`、`phase`、`time`、`sceneIntent`、`mainplotBeat`、`createdAt`、`updatedAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `event_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `mainplot_node_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel section get`

获取单个小节详情。

```
novel section get <section-id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<section-id>` | 是 | 小节 ID（如 sec-001） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 小节不存在 → 退出码 6（`section_not_found`）。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `section_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel section list`

列出小节（全部或按事件过滤）。

```
novel section list [--event <event-id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--event <event-id>` | 否 | 按事件过滤 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 列出小节（按创建时间升序）；指定 `--event` 时仅列出该事件下的小节。
- 事件不存在 → 退出码 6。
- JSON 输出：`schemaVersion`、`sections`（数组，元素同 `section`）。
- 无小节时 `sections: []`，退出码 0。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `event_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel character create`

创建角色。

```
novel character create <volume-id> --name <text> [--identity <text>] [--arc <text>] [--active-status <active|dormant>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume-id>` | 是 | 所属卷 ID |
| `--name <text>` | 是 | 角色姓名 |
| `--identity <text>` | 否 | 身份/定位（默认空） |
| `--arc <text>` | 否 | 角色弧光（默认空） |
| `--active-status <status>` | 否 | 活跃状态：active、dormant（默认 active） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 创建角色（id 格式 `ch-<seq>`，全局三位序号），角色是跨卷持久实体，记录身份/弧光/活跃状态/快照。
- 卷不存在 → 退出码 6；卷非 active → 退出码 3；活跃状态非法 → 退出码 2。
- JSON 输出：`schemaVersion`、`id`、`volumeId`、`name`、`identity`、`arc`、`activeStatus`、`snapshotKind`、`snapshotContent`、`snapshotSourceRefs`、`snapshotUpdatedAt`、`reactivationSnapshot`、`reactivationSnapshotAt`、`createdAt`、`updatedAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel character get`

获取单个角色详情。

```
novel character get <character-id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<character-id>` | 是 | 角色 ID（如 ch-001） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 角色不存在 → 退出码 6（`character_not_found`）。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `character_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel character list`

列出角色（可选按卷与活跃状态过滤）。

```
novel character list [--volume <volume-id>] [--active-status <active|dormant>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--volume <volume-id>` | 否 | 按卷过滤 |
| `--active-status <status>` | 否 | 活跃状态过滤：active、dormant |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 列出角色（按创建时间升序）；指定 `--volume`/`--active-status` 时按条件过滤。
- 卷不存在 → 退出码 6。
- JSON 输出：`schemaVersion`、`characters`（数组，元素同 `character`）。
- 无角色时 `characters: []`，退出码 0。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel character update`

更新角色字段（部分更新）。

```
novel character update <character-id> [--name <text>] [--identity <text>] [--arc <text>] [--volume <volume-id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<character-id>` | 是 | 角色 ID（如 ch-001） |
| `--name <text>` | 否 | 角色姓名 |
| `--identity <text>` | 否 | 身份/定位 |
| `--arc <text>` | 否 | 角色弧光 |
| `--volume <volume-id>` | 否 | 迁入目标卷 ID（须 active） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 部分更新：未提供的字段保留原值；至少提供一个字段，否则退出码 2。
- 所属卷已归档 → 退出码 3；迁入目标卷不存在 → 退出码 6、非 active → 退出码 3。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `character_not_found` | not_found | `6` |
| `volume_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel character status`

推进角色活跃状态。

```
novel character status <character-id> --to <active|dormant> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<character-id>` | 是 | 角色 ID（如 ch-001） |
| `--to <status>` | 是 | 目标活跃状态：active、dormant |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 活跃状态机 `active ↔ dormant` 双向转换；同状态转换 → 退出码 3（`invalid_state_transition`）。
- 转换到 `active`（重激活）时清空重激活快照（已过期）；所属卷已归档 → 退出码 3。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `character_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel character snapshot`

登记角色快照（或 dormant 角色的重激活快照）。

```
novel character snapshot <character-id> --kind <derived|inferred> --content <text> [--source-refs <text>] [--reactivation] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<character-id>` | 是 | 角色 ID（如 ch-001） |
| `--kind <kind>` | 是 | 快照来源标记：derived、inferred |
| `--content <text>` | 是 | 快照内容（心理/关系/资源/局面） |
| `--source-refs <text>` | 否 | 快照 sourceRefs |
| `--reactivation` | 否 | 登记为 dormant 角色的重激活快照 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 登记当前快照：必须标记 derived/inferred、保留 sourceRefs，并记录 `snapshotUpdatedAt` 支持过期检测。
- `--reactivation` 登记 dormant 角色的重激活快照；角色非 dormant → 退出码 3（`invalid_state_transition`）。
- 所属卷已归档 → 退出码 3。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `character_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel sideplot create`

创建旁门（支线/伏笔/爽点/读者承诺）。

```
novel sideplot create <volume-id> --kind <subplot|foreshadowing|payoff|promise> --title <text> [--summary <text>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume-id>` | 是 | 卷 ID |
| `--kind <kind>` | 是 | 旁门种类：subplot（支线）、foreshadowing（伏笔）、payoff（爽点）、promise（读者承诺） |
| `--title <text>` | 是 | 旁门标题 |
| `--summary <text>` | 否 | 摘要/内容 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 创建旁门（id 格式 `sp-<vol>-<seq>`，卷内三位序号），初始状态 `open`；kind 创建后不可变。
- 卷不存在 → 退出码 6；卷非 active（sealing/sealed/archived）→ 退出码 3。
- JSON 输出：`schemaVersion`、`id`、`volumeId`、`kind`、`title`、`summary`、`status`、`createdAt`、`updatedAt`。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel sideplot get`

获取单个旁门详情。

```
novel sideplot get <sideplot-id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<sideplot-id>` | 是 | 旁门 ID（如 sp-1-001） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 旁门不存在 → 退出码 6（`sideplot_not_found`）。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `sideplot_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel sideplot list`

列出卷内旁门。

```
novel sideplot list <volume-id> [--kind <kind>] [--status <status>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume-id>` | 是 | 卷 ID |
| `--kind <kind>` | 否 | 种类过滤：subplot\|foreshadowing\|payoff\|promise |
| `--status <status>` | 否 | 状态过滤：open\|planted\|advanced\|payoff\|closed |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 列出卷内旁门（按创建时间升序）。
- 卷不存在 → 退出码 6；种类/状态非法 → 退出码 2。
- JSON 输出：`schemaVersion`、`sideplots`（数组，元素同 `sideplot`）。
- 无旁门时 `sideplots: []`，退出码 0。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel sideplot update`

更新旁门字段（部分更新，未提供的字段保留原值；kind 不可变）。

```
novel sideplot update <sideplot-id> [--title <text>] [--summary <text>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<sideplot-id>` | 是 | 旁门 ID（如 sp-1-001） |
| `--title <text>` | 否 | 旁门标题 |
| `--summary <text>` | 否 | 摘要/内容 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 至少提供一个字段，否则退出码 2。
- 旁门不存在 → 退出码 6；终态旁门（payoff/closed）不可更新 → 退出码 3；所属卷 archived → 退出码 3。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `sideplot_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel sideplot status`

推进旁门状态。

```
novel sideplot status <sideplot-id> --to <planted|advanced|payoff|closed> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<sideplot-id>` | 是 | 旁门 ID（如 sp-1-001） |
| `--to <status>` | 是 | 目标状态：planted、advanced、payoff、closed |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 状态机：`open → planted → advanced → payoff|closed`；允许跳过中间态直接收束；`payoff`/`closed` 为终态，不可再转换。
- 同状态转换、非法转换 → 退出码 3（`invalid_state_transition`）。
- 旁门不存在 → 退出码 6；所属卷 archived → 退出码 3。

### 退出码

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `sideplot_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

## `novel cycle status`

查看当前创作周期阶段。

```
novel cycle status [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 查看当前创作周期阶段（genesis/weaving/operation/finalization/complete）。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/cycle-status.schema.json`）
- 状态机/guard 引用：`state-machine.md#cycle-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- `--json` 输出对象含：`schemaVersion`、`phase`、`updatedAt`。
- 阶段初始值为 `genesis`（由世界初始化自动写入，无独立 create 命令）。

## `novel cycle advance`

推进创作周期到下一阶段（严格单步 + 阶段门禁）。

```
novel cycle advance --to <weaving|operation|finalization|complete> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--to <phase>` | 是 | 目标阶段：weaving、operation、finalization、complete |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 阶段推进：`genesis → weaving → operation → finalization → complete`（严格单步，不可跳步/回退/同阶段）。
- 阶段门禁（见 `state-machine.md#cycle-state`）：
  - 开天→编织：设定已登记 + 最小强制限定规则集已登记。
  - 编织→运行：主线、分卷、章节占位已生成。
  - 运行→封典：所有卷已归档。
  - 封典→完成：终检返回 PASS（自动执行 4 项终检）。
- 门禁未满足 → 退出码 3（`cycle_gate_blocked`）；跳步/回退/同阶段 → 退出码 3（`invalid_state_transition`）。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/cycle-status.schema.json`）
- 状态机/guard 引用：`state-machine.md#cycle-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `invalid_state_transition` | precondition | `3` |
| `cycle_gate_blocked` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 门禁通过后更新 `phase` 与 `updated_at`。
- `--json` 输出对象含：`schemaVersion`、`phase`、`updatedAt`。

## `novel cycle final-check`

执行封典终检（仅封典阶段可用）。

```
novel cycle final-check [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 终检 4 项：所有卷已归档、所有涌现已归档、所有旁门已收束、所有必达卷目标已达成。
- 仅封典（finalization）阶段可执行；其他阶段 → 退出码 3（`final_check_not_in_phase`）。
- 终检只读，不修改状态；`passed` 为 false 时退出码仍为 0（由消费者检查 `passed` 字段；`cycle advance --to complete` 会硬阻断 FAIL）。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/cycle-final-check.schema.json`）
- 状态机/guard 引用：`state-machine.md#cycle-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `final_check_not_in_phase` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- `--json` 输出对象含：`schemaVersion`、`phase`、`passed`、`checks[]`（每项含 `checkType`、`passed`、`message`、`details`）。

## `novel verdict set-mainplot-landing`

记录章节对主线节点的落地裁决，绑定写入时刻的正文 hash。

```
novel verdict set-mainplot-landing <chapter-id> --node-id <id> --achieved <0|1> [--path <dir>] [--json]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter-id>` | 是 | 章节 ID（如 chapter-001） |
| `--node-id <id>` | 是 | 主线节点 ID |
| `--achieved <0\|1>` | 是 | 0=未达成，1=已达成 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |
| `--json` | 否 | 输出稳定结构化 JSON |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 记录章节对主线节点的落地裁决，绑定写入时刻的正文 hash。
- 输入约束 `achieved`：取值 ∈ {0,1}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/verdict.schema.json`）
- 状态机/guard 引用：`chapter-approval-freeze`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `precondition_blocked` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 裁决写入时绑定写入时刻的 `chapters.content_hash`（版本锚点）。
- 同一 `(chapterId, verdictType, nodeId)` 新裁决覆盖旧裁决（UPSERT 语义），`contentHash` 反映当前正文版本。
- 章节状态为 `approved` 时拒绝写入（退出码 3，approved 后不得修改裁决）。
- 正文被外部修改时拒绝写入（退出码 21）。
- 在 SQLite 事务中 UPSERT 裁决，提交失败回滚（退出码 70）。
- 人读格式输出推进结果（如 `✓ 裁决已记录：chapter-001 / mainplot-001 / achieved=1`）。
- JSON 格式输出顶层对象至少含：`schemaVersion`、`chapterId`、`nodeId`、`achieved`、`contentHash`、`createdAt`。
- 裁决数据结构与语义见 `verdicts.md`。

## `novel verdict get`

查询单个主线落地裁决（按章节 ID + 主线节点 ID 复合定位键精确查询）。

```
novel verdict get <chapter-id> --node-id <id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter-id>` | 是 | 章节 ID（如 chapter-001） |
| `--node-id <id>` | 是 | 主线节点 ID |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 查询单个主线落地裁决（按章节 ID + 主线节点 ID 复合定位键精确查询）。
- 输入约束 `chapter-id/node-id`：复合定位键（chapter_id, verdict_type='mainplot-landing', node_id）
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/verdict-get.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `verdict_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。
- 按复合定位键 `(chapter_id, verdict_type='mainplot-landing', node_id)` 精确查询；不存在返回退出码 6（`verdict_not_found`）。
- JSON 格式输出顶层对象含：`schemaVersion`、`id`、`chapterId`、`verdictType`、`nodeId`、`achieved`、`contentHash`、`createdAt`。
- 世界未初始化时返回退出码 3。

## `novel verdict list`

列出裁决：全量或按章节过滤（提供 --chapter-id 时校验章节存在）。

```
novel verdict list [--chapter-id <id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--chapter-id <id>` | 否 | 按章节过滤（缺省列出全部裁决） |
| `--json` | 否 | 输出稳定结构化 JSON |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 列出裁决：全量或按章节过滤（提供 --chapter-id 时校验章节存在）。
- 输入约束 `chapter-id`：可选章节 ID；缺省列出全部裁决
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/verdict-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。
- 缺省列出全部裁决（按 `createdAt` 升序）；提供 `--chapter-id` 时校验章节存在（不存在返回退出码 6 `chapter_not_found`）并列出该章节裁决。
- JSON 格式输出顶层对象含：`schemaVersion`、`verdicts`（数组，每项含 `id`/`chapterId`/`verdictType`/`nodeId`/`achieved`/`contentHash`/`createdAt`）、`total`。
- 世界未初始化时返回退出码 3。

## `novel volume create`

创建新卷：在 SQLite `volumes` 表中插入新记录，状态为 `active`。

```
novel volume create <name> [--description <text>] [--order <n>] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<name>` | 是 | 卷名称 |
| `--description <text>` | 否 | 卷描述 |
| `--order <n>` | 否 | 卷序号（用于排序） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 创建新卷：在 SQLite volumes 表中插入新记录，状态为 active。
- 输出形态：人读输出（无稳定 JSON schema）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `resource_conflict` | conflict | `4` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 创建新卷，初始状态为 `active`。
- 卷名必须唯一，重复时返回退出码 4。
- 卷序号用于排序，不作为唯一性约束。
- 成功后输出卷 ID：`✓ 创建卷成功：ID = <id>`。

## `novel volume info`

查询单个卷的详细信息。

```
novel volume info <volume_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 查询单个卷的详细信息。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/volume-info.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定卷的完整信息。
- `--json` 输出对象包含：`schemaVersion`、`volumeId`、`name`、`description`、`order`、`status`、`createdAt`、`updatedAt`、`sealedAt`、`archivedAt`。
- 无 `--json` 输出人读键值格式。
- 卷不存在时返回退出码 6。

## `novel volume list`

列举所有卷，按 `volume_order` 升序排序。

```
novel volume list [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列举所有卷，按 volume_order 升序排序。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/volume-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询所有卷并按 `volume_order` 升序排序。
- `--json` 输出对象包含：`schemaVersion`、`volumes` 数组。
- 无 `--json` 输出人读表格（ID、名称、序号、状态、创建时间）。
- 无卷时返回空列表，退出码仍为 0。

## `novel volume seal`

执行封卷前置条件检查，通过后将卷状态推进到 `sealing`。

```
novel volume seal <volume_id> [--dry-run] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--dry-run` | 否 | 干运行：只检查前置条件，不修改卷状态 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 执行封卷前置条件检查，通过后将卷状态推进到 sealing。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/volume-seal-check.schema.json`）
- 状态机/guard 引用：`state-machine.md#volume-seal`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `chapters_not_approved` | precondition | `3` |
| `volume_already_sealed` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 执行封卷前置条件检查：
  1. 卷内所有章节状态必须为 `approved`。
  2. 卷内所有涌现记录必须已处置（预留逻辑，涌现表不存在时输出警告并通过）。
  3. 卷的所有必达目标必须已达成（预留逻辑，主线节点表不存在时输出警告并通过）。
- `--dry-run` 模式只检查不修改状态。
- 所有检查通过且非 `--dry-run` 时，更新卷状态到 `sealing`，记录 `sealed_at` 时间戳。
- `sealing` 为封卷中间态（已通过全部前置检查但尚未冻结），需执行 `novel volume archive <id>` 完成卷末监测报告生成并归档。
- 任一检查失败时返回退出码 3，并输出具体阻断原因。
- 卷状态为 `sealed` 或 `archived` 时拒绝重复封卷。

## `novel volume archive`

将 `sealing` 或 `sealed` 状态的卷归档到 `archived`。

```
novel volume archive <volume_id> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 将 sealing 或 sealed 状态的卷归档到 archived。
- 输出形态：人读输出（无稳定 JSON schema）
- 状态机/guard 引用：`state-machine.md#volume-archive`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_not_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 检查卷状态必须为 `sealing` 或 `sealed`。
- `sealing` 态时：先生成卷末监测报告（写入 `.novel/content/reports/volume-<id>.md`）并推进到 `sealed`，再推进到 `archived`，记录 `archived_at` 时间戳。报告生成与状态推进在同一事务内完成。
- `sealed` 态时：直接推进到 `archived`，记录 `archived_at` 时间戳。
- 卷状态非 `sealing`/`sealed` 时返回退出码 3。
- 成功后输出：`✓ 归档卷成功：ID = <id>`。

## `novel volume goal set`

为卷绑定主线节点目标。

```
novel volume goal set <volume_id> <node_id> [--description <text>] [--optional] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `<node_id>` | 是 | 主线节点 ID |
| `--description <text>` | 否 | 目标描述 |
| `--optional` | 否 | 标记为可选目标（默认为必达） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 为卷绑定主线节点目标。默认创建必达目标，--optional 标记为可选。
- 输出形态：人读输出（无稳定 JSON schema）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 为卷绑定一个主线节点目标。
- 默认创建必达目标（`is_mandatory = true`），使用 `--optional` 标记为可选。
- 卷状态为 `archived` 时拒绝设置目标。
- 成功后输出：`✓ 设置卷目标成功：目标 ID = <id>`。

## `novel volume goal get`

查询卷的所有目标。

```
novel volume goal get <volume_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 查询卷的所有目标。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/volume-goals.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定卷的所有目标，按 ID 升序排序。
- `--json` 输出对象包含：`schemaVersion`、`volumeId`、`goals` 数组（每个目标含 `id`、`mainplotNodeId`、`description`、`isMandatory`、`createdAt`）。
- 无 `--json` 输出人读表格（ID、主线节点 ID、必达、描述、创建时间）。
- 无目标时返回空列表，退出码仍为 0。

## `novel volume goal remove`

删除卷目标。

```
novel volume goal remove <volume_id> <goal_id> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `<goal_id>` | 是 | 目标 ID |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 删除卷目标。
- 输出形态：人读输出（无稳定 JSON schema）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `volume_already_sealed` | precondition | `3` |
| `volume_already_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 删除指定卷的指定目标。
- 卷状态为 `sealed` 或 `archived` 时拒绝删除目标。
- 目标不存在时返回退出码 6。
- 成功后输出：`✓ 删除卷目标成功：目标 ID = <id>`。

## `novel mainplot node create`

创建主线节点：在指定卷内创建一个主线情节锚点。

```
novel mainplot node create <volume_id> --title <text> [--description <text>] [--target-chapters <ids>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--title <text>` | 是 | 主线节点标题 |
| `--description <text>` | 否 | 主线节点描述 |
| `--target-chapters <ids>` | 否 | 目标章节 ID 列表，逗号分隔（如：ch-001,ch-002） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 创建主线节点：在指定卷内创建一个主线情节锚点。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/mainplot-node.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `chapter_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 自动生成节点 ID（格式：`mp-<volume_id>-<seq>`），序号自动递增。
- `target-chapters` 如提供，验证每个章节 ID 存在，否则返回退出码 6。
- 新建节点 `achieved` 默认为 0（未达成）。
- `--json` 输出对象包含：`schemaVersion`、`id`、`volumeId`、`sequenceNumber`、`title`、`description`、`targetChapters`、`achieved`、`createdAt`、`updatedAt`。

## `novel mainplot node list`

列出卷内所有主线节点。

```
novel mainplot node list <volume_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列出卷内所有主线节点。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/mainplot-node-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定卷的所有主线节点，按 `sequence_number` 升序排序。
- `--json` 输出对象包含：`schemaVersion`、`volumeId`、`nodes` 数组。
- 无节点时返回空列表，退出码仍为 0。

## `novel mainplot node get`

获取单个主线节点详情。

```
novel mainplot node get <node_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<node_id>` | 是 | 主线节点 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 获取单个主线节点详情。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/mainplot-node.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `mainplot_node_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定主线节点的完整信息。
- `--json` 输出对象包含：`schemaVersion`、`id`、`volumeId`、`sequenceNumber`、`title`、`description`、`targetChapters`、`achieved`、`createdAt`、`updatedAt`。
- 节点不存在时返回退出码 43。

## `novel mainplot node update`

更新主线节点的达成状态。

```
novel mainplot node update <node_id> --achieved <0|1> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<node_id>` | 是 | 主线节点 ID |
| `--achieved <0\|1>` | 是 | 达成状态：0=未达成，1=已达成 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 更新主线节点的达成状态。
- 输入约束 `achieved`：取值 ∈ {0,1}
- 输出形态：人读输出（无稳定 JSON schema）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `mainplot_node_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 更新指定主线节点的 `achieved` 字段。
- 允许状态回退（从 1 改回 0）。
- 更新成功后自动更新 `updated_at` 时间戳。
- 成功后输出：`✓ 主线节点状态已更新`。

## `novel thread create`

创建线索：在指定卷内创建一个跨章节情节线。

```
novel thread create <volume_id> --name <name> [--description <text>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--name <name>` | 是 | 线索名称 |
| `--description <text>` | 否 | 线索描述 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 创建线索：在指定卷内创建一个跨章节情节线。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/thread.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `thread_name_conflict` | conflict | `4` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 自动生成线索 ID（格式：`th-<volume_id>-<seq>`），序号自动递增。
- 线索名称在同一卷内必须唯一，重复时返回退出码 42。
- 新建线索 `status` 默认为 `active`。
- `--json` 输出对象包含：`schemaVersion`、`id`、`volumeId`、`name`、`description`、`status`、`createdAt`、`updatedAt`。

## `novel thread bind`

绑定线索到章节：建立线索与章节的关联关系。

```
novel thread bind <thread_id> --chapter <chapter_id> [--type <type>] [--note <text>] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<thread_id>` | 是 | 线索 ID |
| `--chapter <chapter_id>` | 是 | 章节 ID |
| `--type <type>` | 否 | 绑定类型：mention、develop、resolve（默认：mention） |
| `--note <text>` | 否 | 绑定备注 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 绑定线索到章节：建立线索与章节的关联关系。
- 输入约束 `type`：绑定类型 ∈ {mention,develop,resolve}（默认 mention）
- 输出形态：人读输出（无稳定 JSON schema）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `thread_not_found` | not_found | `6` |
| `chapter_not_found` | not_found | `6` |
| `binding_already_exists` | conflict | `4` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 在线索与章节之间建立绑定关系。
- 同一线索与章节的组合只能绑定一次，重复绑定返回退出码 46。
- 绑定类型必须为 `mention`、`develop`、`resolve` 之一，非法值返回退出码 2。
- 成功后输出：`✓ 线索已绑定到章节`。

## `novel thread list`

列出卷内所有线索。

```
novel thread list <volume_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列出卷内所有线索。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/thread-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定卷的所有线索，按创建时间升序排序。
- `--json` 输出对象包含：`schemaVersion`、`volumeId`、`threads` 数组。
- 无线索时返回空列表，退出码仍为 0。

## `novel thread query`

查询章节的所有线索绑定。

```
novel thread query --chapter <chapter_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--chapter <chapter_id>` | 是 | 章节 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 查询章节的所有线索绑定。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/thread-binding-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定章节关联的所有线索及其绑定信息。
- `--json` 输出对象包含：`schemaVersion`、`chapterId`、`bindings` 数组（每个绑定含 `threadId`、`threadName`、`bindingType`、`note`、`createdAt`）。
- 无绑定时返回空列表，退出码仍为 0。

## `novel thread update`

更新线索状态。

```
novel thread update <thread_id> --status <status> [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<thread_id>` | 是 | 线索 ID |
| `--status <status>` | 是 | 线索状态：active、paused、resolved |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 更新线索状态。
- 输入约束 `status`：线索状态 ∈ {active,paused,resolved}
- 输出形态：人读输出（无稳定 JSON schema）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `thread_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 更新指定线索的状态。
- 状态转换无严格限制，可自由切换。
- 更新成功后自动更新 `updated_at` 时间戳。
- 成功后输出：`✓ 线索状态已更新`。

## `novel emergence create`

创建涌现：记录卷内出现的非规划内容机会。

```
novel emergence create <volume_id> --title <text> --description <text> [--chapter <chapter_id>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--title <text>` | 是 | 涌现标题 |
| `--description <text>` | 是 | 涌现描述 |
| `--chapter <chapter_id>` | 否 | 发现涌现的章节 ID（可选） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 创建涌现：记录卷内出现的非规划内容机会。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `chapter_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 自动生成涌现 ID（格式：`em-<volume_id>-<seq>`），序号自动递增。
- 新建涌现 `status` 默认为 `pending`，`discovered_at` 设为当前时间。
- 如提供 `--chapter`，验证章节存在，否则返回退出码 6。
- `--json` 输出对象包含：`schemaVersion`、`id`、`volumeId`、`chapterId`、`title`、`description`、`status`、`discoveredAt`、`createdAt`、`updatedAt`。

## `novel emergence rate`

评分涌现：为 pending 状态的涌现按四维度打分。

```
novel emergence rate <emergence_id> --impact <0-10> --coherence <0-10> --cost <0-10> --urgency <0-10> [--rating <0-10>] [--reason <text>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<emergence_id>` | 是 | 涌现 ID |
| `--impact <0-10>` | 是 | 影响范围评分（0-10） |
| `--coherence <0-10>` | 是 | 一致性评分（0-10） |
| `--cost <0-10>` | 是 | 吸收成本评分（0-10） |
| `--urgency <0-10>` | 是 | 处置紧迫度评分（0-10） |
| `--rating <0-10>` | 否 | 综合评分（0-10）；缺省取四维度均值（四舍五入） |
| `--reason <text>` | 否 | 评分理由（可选） |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 评分涌现：为 pending 状态的涌现按四维度打分并推进到 rated。
- 输入约束 `impact/coherence/cost/urgency`：四维度评分各 ∈ {0..=10}，均必填。
- 输入约束 `rating`：综合评分 ∈ {0..=10}，可选；缺省 = round((impact+coherence+cost+urgency)/4)。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence.schema.json`）
- 状态机/guard 引用：`state-machine.md#emergence-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `emergence_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 将涌现从 `pending` 状态转换为 `rated` 状态。
- 当前状态非 `pending` 时返回退出码 41（非法状态转换）。
- 四维度（impact/coherence/cost/urgency）与综合 rating 均必须为 0-10 之间的整数，任一越界或缺失必填维度返回退出码 2。
- `--rating` 缺省时取四维度均值（四舍五入）写入 `rating`。
- 更新 `rating`、`rating_reason`、`rated_at`、`impact`、`coherence`、`cost`、`urgency`、`updated_at` 字段。
- 无 `--json` 时输出人读成功消息：`✓ 涌现已评分`。
- `--json` 输出对象含：`schemaVersion`、`id`、`volumeId`、`chapterId`、`title`、`description`、`status`（值为 `"rated"`）、`rating`、`ratingReason`、`impact`、`coherence`、`cost`、`urgency`、`ratedAt` 及全部时间戳，字段集合见 `contracts/cli/json-schemas/emergence.schema.json`。

## `novel emergence decide`

决策涌现：对已评分的涌现做出接受/延期/拒绝决策。

```
novel emergence decide <emergence_id> --decision <accept|defer|reject> --reason <text> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<emergence_id>` | 是 | 涌现 ID |
| `--decision <accept\|defer\|reject>` | 是 | 决策：accept、defer、reject |
| `--reason <text>` | 是 | 决策理由 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 决策涌现：对已评分的涌现做出接受/延期/拒绝决策并推进到 decided。
- 输入约束 `decision`：决策 ∈ {accept,defer,reject}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence.schema.json`）
- 状态机/guard 引用：`state-machine.md#emergence-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `emergence_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `emergence_rating_incomplete` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 将涌现从 `rated` 状态转换为 `decided` 状态。
- 当前状态非 `rated` 时返回退出码 41（非法状态转换）。
- 决策前要求评分四维度齐全（impact/coherence/cost/urgency 均非空）；任一缺失返回退出码 3，错误对象 `code: "emergence_rating_incomplete"`。
- 决策必须为 `accept`、`defer`、`reject` 之一，非法值返回退出码 2。
- 更新 `decision`、`decision_reason`、`decided_at`、`updated_at` 字段。
- 无 `--json` 时输出人读成功消息：`✓ 涌现已决策`。
- `--json` 输出对象含：`schemaVersion`、`id`、`volumeId`、`title`、`description`、`status`（值为 `"decided"`）、`rating`、`ratingReason`、`decision`、`decisionReason`、`decidedAt` 及全部时间戳，字段集合见 `contracts/cli/json-schemas/emergence.schema.json`。

## `novel emergence execute`

执行涌现：将已决策为 accept 的涌现标记为已执行。

```
novel emergence execute <emergence_id> --target <chapter_id> [--note <text>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<emergence_id>` | 是 | 涌现 ID |
| `--target <chapter_id>` | 是 | 执行目标章节 ID |
| `--note <text>` | 否 | 执行备注 |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 执行涌现：将已决策为 accept 的涌现标记为已执行并推进到 executed。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence.schema.json`）
- 状态机/guard 引用：`state-machine.md#emergence-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `emergence_not_found` | not_found | `6` |
| `chapter_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 将涌现从 `decided` 状态转换为 `executed` 状态。
- 当前状态非 `decided` 或决策非 `accept` 时返回退出码 41（非法状态转换）。
- 如 `target` 为章节 ID 格式，验证章节存在，否则返回退出码 6。
- 更新 `execution_target`、`execution_note`、`executed_at`、`updated_at` 字段。
- 无 `--json` 时输出人读成功消息：`✓ 涌现已执行`。
- `--json` 输出对象含：`schemaVersion`、`id`、`volumeId`、`title`、`description`、`status`（值为 `"executed"`）、`decision`、`decisionReason`、`executionTarget`、`executionNote`、`executedAt` 及全部时间戳，字段集合见 `contracts/cli/json-schemas/emergence.schema.json`。

## `novel emergence archive`

归档涌现：将已执行的涌现标记为已归档，冻结其记录。

```
novel emergence archive <emergence_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<emergence_id>` | 是 | 涌现 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 归档涌现：将已执行的涌现标记为已归档，冻结其记录。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence.schema.json`）
- 状态机/guard 引用：`state-machine.md#emergence-state`

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `emergence_not_found` | not_found | `6` |
| `invalid_state_transition` | precondition | `3` |
| `emergence_archived` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 将涌现从 `executed` 状态转换为 `archived` 状态。
- 当前状态非 `executed` 时返回退出码 41（非法状态转换）。
- 归档后的涌现不可再修改（rate/decide/execute/archive 均返回退出码 47）。
- 更新 `archived_at`、`updated_at` 字段。
- 无 `--json` 时输出人读成功消息：`✓ 涌现已归档`。
- `--json` 输出对象含：`schemaVersion`、`id`、`volumeId`、`title`、`description`、`status`（值为 `"archived"`）、`decision`、`decisionReason`、`executionTarget`、`executionNote`、`archivedAt` 及全部时间戳，字段集合见 `contracts/cli/json-schemas/emergence.schema.json`。

## `novel emergence list`

列出卷内所有涌现。

```
novel emergence list <volume_id> [--status <status>] [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--status <status>` | 否 | 状态过滤：pending、rated、decided、executed、archived |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 列出卷内所有涌现。
- 输入约束 `status`：状态过滤 ∈ {pending,rated,decided,executed,archived}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence-list.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定卷的所有涌现，按发现时间倒序排序（最新的在前）。
- 如提供 `--status`，仅返回匹配状态的涌现。
- `--json` 输出对象包含：`schemaVersion`、`volumeId`、`emergences` 数组。
- 无涌现时返回空列表，退出码仍为 0。

## `novel emergence get`

获取单个涌现详情。

```
novel emergence get <emergence_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<emergence_id>` | 是 | 涌现 ID |
| `--json` | 否 | 输出 JSON 格式 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 获取单个涌现详情。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/emergence.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `emergence_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 查询指定涌现的完整信息（包括所有状态机字段）。
- `--json` 输出对象包含：`schemaVersion`、`id`、`volumeId`、`chapterId`、`title`、`description`、`status`、`rating`、`ratingReason`、`decision`、`decisionReason`、`executionTarget`、`executionNote`、所有时间戳。
- 涌现不存在时返回退出码 45。

## `novel export volume`

导出单个卷的世界状态快照：组合卷信息与卷内下属实体（章节、涌现、主线节点、线索绑定、裁决、规则检查结果），正文以字段嵌入，面向机器消费。

```
novel export volume <volume_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<volume_id>` | 是 | 卷 ID |
| `--json` | 否 | 输出 JSON 格式（export 默认即为 JSON，此开关用于契约兼容性） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 导出单个卷的世界状态快照：组合卷信息与卷内下属实体，正文以字段嵌入，面向机器消费。
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/export-volume.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 导出为只读操作：不修改 SQLite、不改正文文件、不更新 `updated_at`，不推进状态机。恒输出稳定结构化 JSON 对象（面向机器消费，无 `--json` 标志）。
- 输出顶层对象含：`schemaVersion`、`scope`（值为 `"volume"`）、`exportedAt`、`volume`（卷元数据）、`chapters`（数组，每个章节含 `contentHash` 与以字段嵌入的 `content`）、`emergences`（数组）、`mainplotNodes`（数组）、`threadBindings`（数组）、`verdicts`（数组）、`ruleChecks`（数组）。
- 卷状态为 `archived` 时直接导出；卷状态非 `archived`（`active`/`sealing`/`sealed`）时仍可导出，但在输出中含 `warnings` 数组提示"卷未归档，导出为非冻结快照"。
- 卷不存在时返回退出码 6，错误对象 `code: "volume_not_found"`。
- 世界未初始化时返回退出码 3。

## `novel export chapter`

导出单个章节的快照：章节元数据 + 正文（以字段嵌入）+ 裁决 + 规则检查结果。

```
novel export chapter <chapter_id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<chapter_id>` | 是 | 章节 ID |
| `--json` | 否 | 输出 JSON 格式（export 默认即为 JSON，此开关用于契约兼容性） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 导出单个章节的快照：章节元数据 + 正文 + 裁决 + 规则检查结果。
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/export-chapter.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `chapter_not_found` | not_found | `6` |
| `file_not_found` | not_found | `6` |
| `content_modified_externally` | integrity | `5` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 导出为只读操作：不修改 SQLite、不改正文文件、不更新 `updated_at`。恒输出稳定结构化 JSON 对象（面向机器消费，无 `--json` 标志）。
- 输出顶层对象含：`schemaVersion`、`scope`（值为 `"chapter"`）、`exportedAt`、`chapter`（元数据 + `content` + `contentHash`）、`verdicts`（数组）、`ruleChecks`（数组）。
- 导出时重算正文 SHA-256 与存储的 `content_hash` 对比；失配时返回退出码 21，错误对象 `code: "content_modified_externally"`（与 `novel chapter get` 一致的外部修改检测语义）。
- 章节不存在时返回退出码 20，错误对象 `code: "chapter_not_found"`。
- 正文文件缺失时返回退出码 11，错误对象 `code: "file_not_found"`。
- 世界未初始化时返回退出码 3。

## `novel export full`

导出整个世界的全量快照：遍历所有卷及其下属实体，逐实体校验 hash，输出单一 JSON 对象。

```
novel export full [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 格式（export 默认即为 JSON，此开关用于契约兼容性） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 导出整个世界的全量快照：遍历所有卷及其下属实体，逐实体校验 hash，输出单一 JSON 对象。
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/export-full.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 导出为只读操作：不修改 SQLite、不改正文文件、不更新 `updated_at`。恒输出稳定结构化 JSON 对象（面向机器消费，无 `--json` 标志）。
- 输出顶层对象含：`schemaVersion`、`scope`（值为 `"full"`）、`exportedAt`、`volumes`（数组，每个卷结构同 `novel export volume` 的卷导出体）。
- 遍历所有卷及其下属实体，逐章节重算正文 hash 与存储 `content_hash` 对比；失配的实体列入 `warnings`/`details` 数组（含 `chapterId`、`storedHash`、`actualHash`）。
- 全量导出仍返回退出码 0（hash 失配作为 `warnings` 列出而非阻断），以便外部系统获取完整快照后另行处理；若需 hard 阻断式校验，使用 `novel verify integrity`。
- 空世界（无卷）导出 `volumes: []`，退出码 0。
- 世界未初始化时返回退出码 3。

## `novel verify integrity`

对世界状态做完整性验证：正文 hash 校验、引用完整性、状态一致性，输出可机读分层报告，hard 违规非零退出。

```
novel verify integrity [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 分层报告（默认即 JSON） |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |


<!-- 行为语义主干源：CommandContract 注册表（summary/inputs/outputs/guard）；退出码表源：注册表 errors × ErrorCatalog 派生。 -->
### 行为语义

- 对世界状态做完整性验证：正文 hash 校验、引用完整性、状态一致性，输出可机读分层报告，hard 违规非零退出。
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/verify-integrity.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `content_modified_externally` | integrity | `5` |
| `file_not_found` | not_found | `6` |
| `state_conflict` | integrity | `5` |
| `not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |


- 验证为只读操作：不执行任何 INSERT/UPDATE/DELETE，不修改正文文件，不更新 `updated_at`，不推进状态机。
- 全部通过（退出码 0）时 `--json` 输出顶层对象含：`schemaVersion`、`verifiedAt`、`hashIntegrity`（含 `passed` 布尔、`mismatches` 数组、`missingFiles` 数组）、`referenceIntegrity`（含 `passed` 布尔、`danglingReferences` 数组）、`stateConsistency`（含 `passed` 布尔、`inconsistencies` 数组）。
- **hash 校验分项**：重算所有章节正文 SHA-256，对比 `content_hash`；失配入 `mismatches`（含 `chapterId`、`storedHash`、`actualHash`），缺失入 `missingFiles`（含 `chapterId`、`expectedPath`）。
- **引用完整性分项**：校验 chapter→volume、emergence→chapter/volume、thread_binding→chapter/thread、verdict→chapter/mainplot_node 引用有效；悬空入 `danglingReferences`（含 `entityType`、`entityId`、`referencedEntityType`、`referencedId`）。
- **状态一致性分项**：approved 章节裁决未 stale、archived 卷内章节均 approved、archived 涌现终态、裁决/检查绑定 hash 与当前一致；不一致入 `inconsistencies`（含 `type`、相关实体 ID 与状态/hash）。
- 任一 hard 违规即非零退出：取最严重的一项作为进程退出码（hash 失配 21、正文缺失 11、引用悬空 70、状态不一致 5），全部失败项在对应数组列出。
- **hard 违规的输出形态**（`--json`）：不输出验证报告 JSON，而是输出结构化错误对象（经 `render_error` 统一渲染，不在 command 层 `std::process::exit` 直出）；错误对象 `code` 为该失败项对应错误码（`content_modified_externally` / `file_not_found` / `state_conflict` / `not_found`，取值见 `error-codes.md`），`exitCode` 与进程退出码一致，`details` 承载完整验证报告失败详情（结构同成功路径报告，见 `json-schemas/verify-integrity.schema.json`），让外部消费者经错误对象获取失败项而非依赖裸退出码。退出码语义与优先级不变（引用 `exit-codes.md`/`error-codes.md`，不重抄取值表）。
- 全部通过返回退出码 0。
- 世界未初始化时返回退出码 3，错误对象 `code: "world_not_initialized"`。
- 无 `--json` 时输出人读摘要（成功路径）或人读错误到 stderr（hard 违规路径），列出每项检查的通过/失败状态与失败项数量。

## `novel verify boundary`

撞极检测：扫描绑定当前正文 hash 的 hard 约束违反（撞极）与未检四极边界；撞极存在时非零退出。

```
novel verify boundary [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 撞极检测：扫描绑定当前正文 hash 的 hard 约束违反（撞极）与未检四极边界；撞极存在时非零退出。
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/verify-boundary.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `boundary_collision` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 检测为只读操作：不执行任何 INSERT/UPDATE/DELETE，不修改正文文件，不更新 `updated_at`，不推进状态机。
- **撞极（collision）**：存在绑定章节当前正文 hash 的 `severity='hard'` 且 `passed=0` 规则检查结果（与「进入 review 门禁」第 2 项「无 hard 违规」同源）。每条撞极含 `chapterId` + 约束引用（`constraintType`/`constraintScope`/`constraintName`）+ 可选 `description`/`location`。
- **未检四极边界（uncheckedBoundaries）**：`severity='hard'` 约束尚无任何章节针对当前 hash 的检查结果。仅列入报告、不阻断（`passed` 仍为 `true`）。
- 撞极存在时 hard 违规（退出码 3，错误码 `boundary_collision`）：`--json` 输出结构化错误对象，`details` 承载完整报告（与成功路径报告同构，见 `json-schemas/verify-boundary.schema.json`）。
- 无撞极返回退出码 0（`--json` 输出报告对象，含 `passed`/`collisions`/`uncheckedBoundaries`）。
- 世界未初始化时返回退出码 3，错误码 `world_not_initialized`。

## `novel verify convergence`

收束遥测：统计各卷朝主线目标收敛的进度（主线节点、必达目标、章节、线索、事件、旁门、涌现终态计数与收敛比），只读遥测，永远退出码 0。

```
novel verify convergence [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 收束遥测：统计各卷朝主线目标收敛的进度（主线节点、必达目标、章节、线索、事件、旁门、涌现终态计数与收敛比），只读遥测，永远退出码 0。
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/verify-convergence.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 遥测为只读操作：不执行任何 INSERT/UPDATE/DELETE，不修改正文文件，不更新 `updated_at`，不推进状态机。
- 逐卷输出：`volumeId`/`name`/`status` + 七个终态进度对象（`mainplot`/`mandatoryGoals`/`chapters`/`threads`/`events`/`sideplots`/`emergences`，各含 `achieved`/`total`）+ `convergenceRatio`（主线收敛比 = `mainplot.achieved/mainplot.total`，`total=0` 时 `0.0`）。
- 永远退出码 0（空世界亦返回 `volumes: []`）；强制收束门禁仍在 `volume seal` 与 `cycle final-check`。
- 世界未初始化时返回退出码 3，错误码 `world_not_initialized`。

## `novel view summary`

世界级实体计数与状态分布汇总（只读遥测，永远退出码 0）。

```
novel view summary [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 世界级实体计数与状态分布汇总（只读遥测，永远退出码 0）。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/view-summary.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机；永远退出码 0（空世界亦输出全零计数）。
- 顶层 `counts` 含 15 类实体计数（volume/chapter/thread/event/section/character/sideplot/emergence/mainplotNode/verdict/constraint/setting/residue/phaseLog/ruleCheck）。
- 顶层 `statuses` 含六类状态分布（chapter/volume/thread/event/emergence/sideplot，各为「状态名 → 计数」对象）。
- 世界未初始化时返回退出码 3。

## `novel view entity`

解析单个实体并返回其图节点与邻域关系（只读；实体不存在返回对应 not_found）。

```
novel view entity <entity-type> <id> [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `<entity-type>` | 是 | 实体类型：volume\|chapter\|thread\|event\|section\|character\|sideplot\|emergence\|mainplot-node |
| `<id>` | 是 | 实体 ID（如 chapter-001、th-1-001、卷整数 ID） |
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 解析单个实体并返回其图节点与邻域关系（只读；实体不存在返回对应 not_found）。
- 输入约束 `entity-type`：实体类型 ∈ {volume,chapter,thread,event,section,character,sideplot,emergence,mainplot-node}
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/view-entity.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `volume_not_found` | not_found | `6` |
| `chapter_not_found` | not_found | `6` |
| `thread_not_found` | not_found | `6` |
| `event_not_found` | not_found | `6` |
| `section_not_found` | not_found | `6` |
| `character_not_found` | not_found | `6` |
| `sideplot_not_found` | not_found | `6` |
| `emergence_not_found` | not_found | `6` |
| `mainplot_node_not_found` | not_found | `6` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。
- `node` 为统一图节点形态（`id`/`entityType`/`label`/`status`）；`relationships` 为该实体作为源或目标的所有有向边（`source`/`target`/`relation`）。
- 实体不存在返回对应类型 `*_not_found`（退出码 6）；实体类型非受控枚举返回退出码 2。
- 世界未初始化时返回退出码 3。

## `novel view graph`

全量实体关系图：节点（9 类叙事实体）+ 有向边（归属、线索绑定、裁决落地、主线绑定等），只读。

```
novel view graph [--json] [--path <dir>]
```

### 参数与选项

| 参数/选项 | 必填 | 说明 |
|---|---|---|
| `--json` | 否 | 输出 JSON 报告 |
| `--path <dir>` | 否 | 世界所在目录，默认当前工作目录 |

### 行为语义

- 全量实体关系图：节点（9 类叙事实体）+ 有向边（归属、线索绑定、裁决落地、主线绑定等），只读。
- 输出形态：人读输出（无稳定 JSON schema）
- 输出形态：稳定 JSON 输出（`contracts/cli/json-schemas/view-graph.schema.json`）

### 退出码

> 权威来源：退出码与错误语义的 SSOT 见 `exit-codes.md` / `error-codes.md` / `ErrorCatalog`。本表为注册表驱动生成的可追踪概要，若与 SSOT 冲突以 SSOT 为准。

| 错误 ID | 错误类别 | 退出码 |
|---|---|---|
| `usage` | invalid_input | `2` |
| `world_not_initialized` | precondition | `3` |
| `storage` | internal | `70` |
| `-`（成功） | 成功 | `0` |

- 只读：不修改 SQLite、不改正文文件、不更新 `updated_at`、不推进状态机。
- 节点覆盖 9 类叙事实体（volume/chapter/thread/event/section/character/sideplot/emergence/mainplot-node），每节点含 `id`（卷 id 为整数转字符串）/`entityType`/`label`/`status`（无状态字段的实体为 null）。
- 边为有向关系，relation 取值：`belongs_to`（实体 → 卷 / 小节 → 事件）、`bound_to`（线索 → 章节）、`discovered_in`（涌现 → 章节）、`binds_mainplot`（事件 → 主线节点）、`hits_beat`（小节 → 主线节点）、`lands_on`（章节 → 主线节点，按裁决去重）。
- settings/constraints/verdicts 等自由 KV 或复合键元数据实体不入图（其 sourceRefs 见 `entity-ids-sourcerefs.md`）。
- 世界未初始化时返回退出码 3。
