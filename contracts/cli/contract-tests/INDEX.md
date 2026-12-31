<!-- 契约测试索引：文件系统清单 + Cargo.toml [[test]] 注册，标注生成源手写/生成 与覆盖命令域。 -->
## 手写契约测试（contract-tests/*.rs）

| 测试文件 | 生成源 | Cargo [[test]] 注册 |
|---|---|---|
| `chapter_context_commands.rs` | 手写 | ✓ |
| `character_contract_test.rs` | 手写 | ✓ |
| `constraint_commands.rs` | 手写 | ✓ |
| `contract_constraint_check.rs` | 手写 | ✓ |
| `cycle_contract_test.rs` | 手写 | ✓ |
| `e2e.rs` | 手写 | ✓ |
| `emergence_contract_test.rs` | 手写 | ✓ |
| `event_contract_test.rs` | 手写 | ✓ |
| `export_commands.rs` | 手写 | ✓ |
| `mainplot_contract_test.rs` | 手写 | ✓ |
| `phase_log_contract_test.rs` | 手写 | ✓ |
| `residue_contract_test.rs` | 手写 | ✓ |
| `section_contract_test.rs` | 手写 | ✓ |
| `setting_commands.rs` | 手写 | ✓ |
| `sideplot_contract_test.rs` | 手写 | ✓ |
| `state_transition.rs` | 手写 | ✓ |
| `thread_contract_test.rs` | 手写 | ✓ |
| `verdict.rs` | 手写 | ✓ |
| `m8_read_import_view_test.rs` | 手写 | ✓ |
| `verify_boundary_convergence_test.rs` | 手写 | ✓ |
| `verify_commands.rs` | 手写 | ✓ |
| `volume_commands.rs` | 手写 | ✓ |

## 生成式契约测试（generated/*.gen.rs）

| 测试文件 | 生成源 | Cargo [[test]] 注册 |
|---|---|---|
| `chapter-context.gen.rs` | 生成 | ✓ |
| `chapter-lifecycle.gen.rs` | 生成 | ✓ |
| `chapter-state-machine.gen.rs` | 生成 | ✓ |
| `constraint-commands.gen.rs` | 生成 | ✓ |
| `content-integrity.gen.rs` | 生成 | ✓ |
| `emergence-management.gen.rs` | 生成 | ✓ |
| `mainplot-node-management.gen.rs` | 生成 | ✓ |
| `project-lifecycle.gen.rs` | 生成 | ✓ |
| `rule-checking.gen.rs` | 生成 | ✓ |
| `setting-commands.gen.rs` | 生成 | ✓ |
| `state-transition-guards.gen.rs` | 生成 | ✓ |
| `thread-management.gen.rs` | 生成 | ✓ |
| `verdict-management.gen.rs` | 生成 | ✓ |
| `volume-goals.gen.rs` | 生成 | ✓ |
| `volume-lifecycle.gen.rs` | 生成 | ✓ |
| `volume-sealing.gen.rs` | 生成 | ✓ |
