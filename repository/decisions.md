# 决策理由累积

> 本文件沉淀设计决策理由——为什么这么定。
> **契约取值不在此复制**：退出码/错误码/schemaVersion/view-scope 的实际取值以 `contracts/cli/` 为 SSOT，本文件只给文件指针。

---

## 退出码契约治理

以下五条决策把散落在多处的退出码语义收口为单一事实来源。

### 退出码 SSOT 选址为 exit-codes.md，不新建文件

- **决定**：把 `contracts/cli/exit-codes.md` 升格为退出码语义唯一权威，不新建 `exit-code-policy.md` 之类文件
- **理由**：该文件已是契约文件、已有 golden 与契约测试背书，选它为零迁移成本；新建文件只会多一个可能漂移的落点
- **契约指针**：详见 `contracts/cli/exit-codes.md`（SSOT，生效码/预留码取值以该文件为准）

### exit-codes.md 采用 §A 生效 / §B 预留双层结构，非一次锁定全部码

- **决定**：`exit-codes.md` 分两节——§A 标注"有实现+测试背书"的生效契约码；§B 登记"对应命令实现并通过测试前不生效"的预留码
- **理由**：调和"规则要完整覆盖将来会用到的码"与"不锁未验证语义"——预留码登记意图以保规则完整，但区分"已固化"与"待固化"避免把推断语义当稳定契约
- **契约指针**：详见 `contracts/cli/exit-codes.md` §A / §B

### 文档改引用不重抄退出码表，错误对象示例对齐实现层

- **决定**：`docs/CLI架构设计.md` 与 `docs/CLI模块对齐清单.md` 删除自抄退出码表，替换为引用 SSOT；错误对象示例字段对齐 `errors/mod.rs` 的 `ErrorObject`
- **理由**：SSOT 纪律是"唯一处定义，其余只引用"——文档自抄表就会再次漂移
- **契约指针**：详见 `contracts/cli/exit-codes.md`（退出码语义）与 `contracts/cli/error-codes.md`（错误对象字段定义）

### CLI模块对齐清单.md §9.4 锁码 reserved 化

- **决定**：§9.4"并发锁获取失败映射到退出码 8"改为"映射到预留码 8（见 `contracts/cli/exit-codes.md` §B），对应命令实现前不生效"
- **理由**：8 是预留码，清单直接写"映射到 8"会让人误以为已生效；改为 reserved 引用与双层结构一致
- **契约指针**：详见 `contracts/cli/exit-codes.md` §B

### SSOT 原则固化进契约文档，不只是改文档

- **决定**：把"退出码类别契约"requirement 固化进 `contracts/cli/exit-codes.md`，明确 SSOT 落点、生效码语义、预留码不依赖规则、文档不得重复定义退出码表
- **理由**：只改散落文档治标，固化进 SSOT 治本
- **契约指针**：详见 `contracts/cli/exit-codes.md`（SSOT 落点）

## V2 错误协议默认化 + V1 弃用兼容治理

以下决策把 V2 错误协议（`ErrorCatalog` 类型化目录 + `V2ErrorEnvelope`）设为默认消费路径，并明确 V1 的兼容、弃用与移除准则。

### 缺省错误协议切到 V2，V1 转显式选择的弃用兼容路径

- **决定**：CLI 的默认错误协议为 V2——`ErrorProtocolVersion::default()` 翻转为 V2，`--json` 失败输出为 `V2ErrorEnvelope`（`errorId`/`category`/`exitCode`/`message`，可选 `details`），进程退出码与信封 `exitCode` 由 `ErrorCatalog` 类别派生。V1 `ErrorObject` 转为**弃用兼容路径**：仅在显式选择 V1 时输出，逐字保持 V1 回归基线。
- **理由**：V2 目录化（`ErrorCode::category()` 唯一类别绑定 + 固定类别退出码）让消费者按稳定类别而非 per-entity 码分支，根因消除"退出码手抄→漂移"；兼容期保留显式 V1 避免破坏既有 V1 消费者。
- **契约指针**：详见 `contracts/cli/exit-codes.md`/`error-codes.md`（V2 默认类别映射，SSOT）与 `crates/novel-cli/src/errors/catalog.rs`（`ErrorProtocolVersion`/`ErrorCatalog`，类型化权威源）。

### V1 移除三条件齐备准则

- **决定**：V1 物理移除必须由独立变更执行，且须满足（1）兼容期结束：全部已迁移命令消费者显式选 V2 或已完成迁移回归，仓库无未选 V2 路径的 V1 契约测试；（2）消费者迁移完成：不再依赖 V1 per-entity 退出码或 V1 字段；（3）独立移除变更归档前置：类目码收敛、VerifyIntegrity 目录纯派生落地，契约测试/golden 只锁 V2。三者齐备才可移除 V1。
- **理由**：过早删除会影响仍在按 V1 输出消费的稳定消费者；把移除条件固化为前置断言，避免治理收口与被"V1 还在"反向拖累。
- **契约指针**：兼容范围、弃用通知与移除准则以本文件为准。
