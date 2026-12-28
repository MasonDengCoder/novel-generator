# novel 创作技能套件

本目录是**外部 Agent 通过 `novel` CLI 实施小说创作的编排层**，按写验分离流水线拆分。规范与设计见 `docs/创作技能规范.md`；CLI 契约 SSOT 见 `contracts/cli/`。

| 技能 | 职责 |
|---|---|
| [`novel-pipeline`](novel-pipeline/SKILL.md) | 总编排与硬边界（入口） |
| [`novel-world`](novel-world/SKILL.md) | 初始化世界、设定与约束 |
| [`novel-structure`](novel-structure/SKILL.md) | 卷 / 主线 / 线索 / 卷目标 |
| [`novel-write`](novel-write/SKILL.md) | 章节写作（writer 角色） |
| [`novel-verify`](novel-verify/SKILL.md) | 章节验证与裁决（verifier 角色） |
| [`novel-repair`](novel-repair/SKILL.md) | 章节修复（repair 角色） |
| [`novel-emergence`](novel-emergence/SKILL.md) | 涌现生命周期 |
| [`novel-advance`](novel-advance/SKILL.md) | 状态推进、封卷归档与导出 |
