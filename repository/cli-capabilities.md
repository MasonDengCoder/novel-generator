# CLI 能力导航

> 本文件是「哪些 CLI 能力已落地 + 它们的契约指针在哪」的导航地图。
> **只给指针，不复制契约取值**：退出码/错误码/schemaVersion/view-scope 的实际取值以 `contracts/cli/` 为 SSOT。

---

## cli-contract

- **状态**：已落地（四块 SSOT 已收口）
- **命令组**：受契约约束的全部命令稳定面（`init`/`info`、`setting`、`constraint`、`chapter`、`verdict`、`volume`、`mainplot`、`thread`、`emergence`、`export`、`verify`）
- **契约指针**：`contracts/cli/{commands,exit-codes,error-codes,json-output,entity-ids-sourcerefs,views-scopes,state-machine,verdicts}.md`（SSOT——参数/输出/退出码/错误码/schemaVersion/view-scope 取值以这些文件为准）
