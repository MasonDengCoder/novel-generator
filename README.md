# Novel Generator

`novel-generator` 是面向小说创作项目的生成器工程，提供 `novel` CLI——管理世界状态、章节正文、规则检查、裁决和状态机，是权威状态的唯一入口。

本仓库不存放具体小说的正文、世界数据库或运行报告。这些产物始终位于用户自己的目标小说项目中。

## 构建 CLI

```bash
cargo build -p novel-cli
```

开发构建产物位于 `target/debug/novel`，可放入 `PATH` 使用。

## 状态与边界

```text
外部 Agent/消费者
  │  仅通过子进程调用 novel --json
  ▼
novel CLI
  │
  ▼
SQLite + 章节正文文件
```

- `.novel/` 由 CLI 管理，外部 Agent、Skill 和脚本不得直接读取或修改其数据库与正文文件。
- CLI 非零退出、错误信封、版本不兼容或状态门禁失败都会停止后续推进。

CLI 命令语法、JSON 输出、错误协议、退出码、受控 view/scope 和版本策略以 [CLI Contract](contracts/cli/README.md) 为准。稳定架构见 [repository/architecture.md](repository/architecture.md)。

## 创作技能（Skills）

`skills/` 提供外部 Agent 通过 `novel` CLI 实施小说创作的编排层技能（写验分离流水线：初始化/结构/写作/验证/修复/涌现/收束）。技能规范见 [docs/创作技能规范.md](docs/创作技能规范.md)，技能清单见 [skills/README.md](skills/README.md)。

## 开发验证

```bash
cargo test -p novel-cli
```

## 契约文档生成

`contracts/cli/generated/` 下的机器契约清单（`contract-manifest.json`）与命令参考（`commands-reference.md`）由 dev-only 生成器派生，供 AI/外部消费者机器消费。用法与重新生成流程见 [contracts/cli/README.md](contracts/cli/README.md)「契约产物自动生成」。

```bash
cargo run -p novel-cli --bin contract-gen -- json
```

项目长期执行约束见 [AGENTS.md](AGENTS.md)。
