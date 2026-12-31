---
name: novel-verify
description: 当需要验证某一章是否满足创作约束、是否达成主线落地时使用——通过 novel CLI 独立执行规则检查（constraint check）与主线落地裁决（verdict），绑定写入时刻正文 content_hash，并可用 verify integrity/boundary/convergence 做世界级完整性校验、撞极检测与收束遥测
---

# novel-verify — 章节验证与裁决（verifier 角色）

## 概述

verifier 角色独立于 writer，负责：对章节正文执行确定性规则检查、写主线落地裁决，必要时做世界级完整性校验。

**核心原则：verifier 独立写裁决与检查结果，两者必须绑定被检查正文的 `content_hash`；正文 hash 变化即 stale，必须重检重裁。**

## 何时使用

- writer 写完/改完正文后，需要规则检查与主线落地裁决。
- 进入 `review`/`approved` 前，需要确认裁决 `achieved=1` 且无 hard 违规。
- 需要世界级完整性校验（hash/引用/状态一致性）、撞极检测或收束遥测。

## 先决条件

- 正文已由 `novel-write` 写入，拿到当前 `contentHash`。
- 遵守 `novel-pipeline` 的通用消费规则与硬边界。

## 命令速查

| 操作 | 命令 |
|---|---|
| 取验证上下文 | `novel chapter context <id> --view verifier --budget <n> [--json]` |
| 批量写检查结果 | `novel constraint check --chapter <id> --input <file> [--json]` |
| 查询检查结果 | `novel constraint check --chapter <id> --list [--verify-hash] [--json]` |
| 写主线落地裁决 | `novel verdict set-mainplot-landing <chapter-id> --node-id <id> --achieved <0\|1> [--json]` |
| 置主线节点达成标记 | `novel mainplot node update <node-id> --achieved <0\|1>` |
| 世界完整性校验 | `novel verify integrity [--json]` |
| 撞极检测 | `novel verify boundary [--json]` |
| 收束遥测 | `novel verify convergence [--json]` |

运行 `novel <cmd> --help` 查看完整参数。

## 工作流

1. **取验证上下文**：`novel chapter context <id> --view verifier --budget <n> --json`，读取 hard 约束、现有裁决与检查结果、章节当前 `contentHash`。
2. **规则检查**：逐条对照适用约束，产出检查结果 JSON 文件，再用 `novel constraint check --chapter <id> --input <file> --json` 写入。输入格式：
   ```json
   {
     "contentHash": "<当前正文 SHA-256>",
     "checks": [
       {
         "constraintType": "plot",
         "constraintScope": "volume:v1",
         "constraintName": "主线不可越界",
         "severity": "hard",
         "passed": true,
         "description": "可选",
         "location": "可选"
       }
     ]
   }
   ```
   `checks` 是该章针对当前 hash 的**完整有效检查集**；`contentHash` 必须与当前正文一致，否则退出码类别 `5`（`content_hash_mismatch`）。`severity=hard` 且 `passed=false` 会阻断进入 `review`。
3. **主线落地裁决**：`novel verdict set-mainplot-landing <chapter-id> --node-id <id> --achieved <0|1> --json`。裁决自动绑定当前 `content_hash`；同一节点重复写为 UPSERT 覆盖。
4. **置节点达成标记**：若落地节点需计入卷目标/封卷门禁（本项目 beat 节点均为必达目标），另跑 `novel mainplot node update <node-id> --achieved 1`。裁决与节点标记是两条独立写入：前者满足章节 `review` 门禁，后者满足卷目标达成/封卷门禁，两者都要写。
5. **完整性校验（可选/收束前）**：`novel verify integrity --json`，检查 hash/引用/状态一致性；任一 hard 违规非零退出，`details` 承载完整失败报告。
6. **撞极检测（可选）**：`novel verify boundary --json`，全库扫描绑定当前正文 hash 的 hard 约束违反；撞极存在时退出码 3（`boundary_collision`），`details` 承载撞极清单；未检四极边界仅列入报告。
7. **收束遥测（可选）**：`novel verify convergence --json`，只读输出逐卷主线收敛进度（永远退出码 0），供封卷/封典前评估收束程度。

## 硬规则

- **绑定当前 hash**：裁决与检查结果都必须针对 writer 最近一次 `chapter update` 返回的 `contentHash`。正文一旦重写，旧结果 stale，不得复用。
- **裁决是门禁**：进入 `review` 要求存在绑定当前 hash 且 `achieved=1` 的 `mainplot-landing` 裁决，且无 hard 违规、无 stale。由 CLI 判定，verifier 只负责把事实写入。
- **裁决与节点标记分离**：`verdict set-mainplot-landing` 不会翻转主线节点的 `achieved` 标记；beat 节点若为必达卷目标，须另跑 `mainplot node update --achieved 1`，否则节点长期 `achieved=0`，封卷时被「必达目标未达成」阻断。
- **检查集原子替换**：`constraint check --input` 以单一事务替换旧检查集；不要只写部分检查项。

## 常见错误

- 裁决 `achieved=1` 但正文随后被改、未重裁 → 旧裁决 stale，`chapter status review` 会阻断。
- `constraint check` 的 `contentHash` 填错 → `content_hash_mismatch`（退出码类别 `5`）。
- verifier 只写裁决、漏写规则检查结果 → 门禁因「无 hard 违规」无法满足或检查缺失被拒。
- 只写 `verdict set-mainplot-landing` 却漏了 `mainplot node update --achieved 1` → 裁决显示落地成功，但节点仍是 `achieved=0`，封卷门禁报「必达目标未达成」。
- 把 writer 的自评当作裁决 → 裁决必须由 verifier 独立经 CLI 写入。

## 参考

- 裁决数据结构与 stale 保护：`contracts/cli/verdicts.md`
- 进入 review/approved 的门禁：`contracts/cli/state-machine.md`
- 命令 SSOT：`contracts/cli/commands.md`
