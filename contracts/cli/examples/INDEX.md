<!-- 示例/fixture 索引：以文件系统清单 + CommandContract 注册表输出定义驱动，非手写登记。 -->
## 示例（golden / fixture 引用）

| 示例文件 | 关联命令路径 | schema 引用 |
|---|---|---|
| `chapter-context-budget-exceeded.error.golden.json` | `chapter context` | `chapter-context.schema.json` |
| `chapter-context-invalid-view.error.golden.json` | `chapter context` | `chapter-context.schema.json` |
| `chapter-context-writer.golden.json` | `chapter context` | `chapter-context.schema.json` |
| `chapter-create-ok.json` | `chapter create` | `chapter.schema.json` |
| `chapter-create-with-volume.golden.json` | `chapter create` | `chapter.schema.json` |
| `chapter-get-ok.json` | `chapter get` | `chapter.schema.json` |
| `chapter-list-ok.json` | `chapter list` | `chapter.schema.json` |
| `chapter-status-ok.golden.json` | `chapter status` | `chapter.schema.json` |
| `chapter-update-ok.golden.json` | `chapter update` | `chapter.schema.json` |
| `constraint-check-write-ok.golden.json` | `constraint check` | `constraint-check-write.schema.json` |
| `constraint-conflict.error.golden.json` | `constraint check` | `constraint-check-write.schema.json` |
| `constraint-list.output.golden.json` | `constraint list` | `constraint-list.schema.json` |
| `constraint-not-found.error.golden.json` | `constraint check` | `constraint-check-write.schema.json` |
| `constraint-render-invalid-view.error.golden.json` | `constraint render` | `constraint-render.schema.json` |
| `constraint-render-view-chapter.golden.json` | `constraint render` | `constraint-render.schema.json` |
| `constraint-render.output.golden.json` | `constraint render` | `constraint-render.schema.json` |
| `emergence-lifecycle.txt` | `emergence archive` | `emergence.schema.json` |
| `export-chapter.golden.json` | `export chapter` | `export-chapter.schema.json` |
| `export-full.golden.json` | `export full` | `export-full.schema.json` |
| `export-volume.golden.json` | `export volume` | `export-volume.schema.json` |
| `info.golden.json` | `info` | `info.schema.json` |
| `init-conflict.error.golden.json` | `init` | `info.schema.json` |
| `mainplot-node-create-ok.txt` | `mainplot node create` | `mainplot-node.schema.json` |
| `setting-get.output.golden.json` | `setting get` | `setting-get.schema.json` |
| `setting-list.output.golden.json` | `setting list` | `setting-list.schema.json` |
| `setting-not-found.error.golden.json` | `setting get` | `setting-get.schema.json` |
| `setting-render-full.golden.json` | `setting render` | `setting-render.schema.json` |
| `setting-render-invalid-view.error.golden.json` | `setting render` | `setting-render.schema.json` |
| `setting-render-llm.golden.json` | `setting render` | `setting-render.schema.json` |
| `thread-bind-ok.txt` | `thread bind` | — |
| `verdict-set-ok.json` | `verdict set-mainplot-landing` | `verdict.schema.json` |
| `verify-integrity-hash-mismatch.golden.json` | `verify integrity` | `verify-integrity.schema.json` |
| `verify-integrity-ok.golden.json` | `verify integrity` | `verify-integrity.schema.json` |

## fixture 脚本

| fixture 脚本 | 说明（依赖） |
|---|---|
| `assets` | 见 fixtures/README.md |
| `setup-approved-chapter.sh` | 见 fixtures/README.md |
| `setup-chapter-at-review.sh` | 见 fixtures/README.md |
| `setup-chapter-drafting.sh` | 见 fixtures/README.md |
| `setup-chapter-hard-violation.sh` | 见 fixtures/README.md |
| `setup-chapter-missing-content.sh` | 见 fixtures/README.md |
| `setup-chapter-no-verdict.sh` | 见 fixtures/README.md |
| `setup-chapter-ready-for-review.sh` | 见 fixtures/README.md |
| `setup-chapter-review-hard-violation.sh` | 见 fixtures/README.md |
| `setup-chapter-review-modified.sh` | 见 fixtures/README.md |
| `setup-chapter-review-verdict-unachieved.sh` | 见 fixtures/README.md |
| `setup-chapter-stale.sh` | 见 fixtures/README.md |
| `setup-chapter-with-modified-content.sh` | 见 fixtures/README.md |
| `setup-constraint-three-tier.sh` | 见 fixtures/README.md |
| `setup-constraints.sh` | 见 fixtures/README.md |
| `setup-emergence-states.sh` | 见 fixtures/README.md |
| `setup-emergence-world.sh` | 见 fixtures/README.md |
| `setup-empty-dir.sh` | 见 fixtures/README.md |
| `setup-initialized-empty.sh` | 见 fixtures/README.md |
| `setup-initialized-world.sh` | 见 fixtures/README.md |
| `setup-mainplot-world.sh` | 见 fixtures/README.md |
| `setup-minimal-world-with-content.sh` | 见 fixtures/README.md |
| `setup-minimal-world-with-volume-and-node.sh` | 见 fixtures/README.md |
| `setup-minimal-world-with-volume.sh` | 见 fixtures/README.md |
| `setup-minimal-world.sh` | 见 fixtures/README.md |
| `setup-rule-checks.sh` | 见 fixtures/README.md |
| `setup-sealed-volume.sh` | 见 fixtures/README.md |
| `setup-settings.sh` | 见 fixtures/README.md |
| `setup-thread-world.sh` | 见 fixtures/README.md |
| `setup-volume-achieved-goal.sh` | 见 fixtures/README.md |
| `setup-volume-archived.sh` | 见 fixtures/README.md |
| `setup-volume-executed-emergence.sh` | 见 fixtures/README.md |
| `setup-volume-optional-goal.sh` | 见 fixtures/README.md |
| `setup-volume-pending-emergence.sh` | 见 fixtures/README.md |
| `setup-volume-seal-blocked.sh` | 见 fixtures/README.md |
| `setup-volume-unachieved-goal.sh` | 见 fixtures/README.md |
| `setup-volume-unapproved-chapters.sh` | 见 fixtures/README.md |
