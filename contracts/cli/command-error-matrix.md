<!-- 命令错误矩阵：命令路径 × 可返回错误 ID × 错误类别 × 退出码。 -->
<!-- 错误 ID 唯一源：CommandContract 注册表 errors 字段；类别/退出码唯一源：ErrorCatalog::ENTRIES 派生。 -->
| 命令路径 | 可返回错误 ID | 错误类别 | 退出码 |
|---|---|---|---|
| `init` | `usage` | invalid_input | `2` |
| `init` | `resource_conflict` | conflict | `4` |
| `init` | `storage` | internal | `70` |
| `info` | `usage` | invalid_input | `2` |
| `info` | `world_not_initialized` | precondition | `3` |
| `info` | `storage` | internal | `70` |
| `setting set` | `usage` | invalid_input | `2` |
| `setting set` | `world_not_initialized` | precondition | `3` |
| `setting set` | `storage` | internal | `70` |
| `setting get` | `usage` | invalid_input | `2` |
| `setting get` | `world_not_initialized` | precondition | `3` |
| `setting get` | `setting_not_found` | not_found | `6` |
| `setting get` | `storage` | internal | `70` |
| `setting list` | `world_not_initialized` | precondition | `3` |
| `setting list` | `storage` | internal | `70` |
| `setting render` | `usage` | invalid_input | `2` |
| `setting render` | `world_not_initialized` | precondition | `3` |
| `setting render` | `storage` | internal | `70` |
| `constraint define` | `usage` | invalid_input | `2` |
| `constraint define` | `world_not_initialized` | precondition | `3` |
| `constraint define` | `constraint_already_exists` | conflict | `4` |
| `constraint define` | `storage` | internal | `70` |
| `constraint render` | `usage` | invalid_input | `2` |
| `constraint render` | `world_not_initialized` | precondition | `3` |
| `constraint render` | `constraint_not_found` | not_found | `6` |
| `constraint render` | `volume_not_found` | not_found | `6` |
| `constraint render` | `chapter_not_found` | not_found | `6` |
| `constraint render` | `storage` | internal | `70` |
| `constraint list` | `usage` | invalid_input | `2` |
| `constraint list` | `world_not_initialized` | precondition | `3` |
| `constraint list` | `storage` | internal | `70` |
| `constraint check` | `usage` | invalid_input | `2` |
| `constraint check` | `world_not_initialized` | precondition | `3` |
| `constraint check` | `chapter_not_found` | not_found | `6` |
| `constraint check` | `content_hash_mismatch` | integrity | `5` |
| `constraint check` | `stale_rule_checks` | integrity | `5` |
| `constraint check` | `invalid_input` | invalid_input | `2` |
| `constraint check` | `storage` | internal | `70` |
| `chapter create` | `usage` | invalid_input | `2` |
| `chapter create` | `world_not_initialized` | precondition | `3` |
| `chapter create` | `volume_not_found` | not_found | `6` |
| `chapter create` | `volume_already_sealed` | precondition | `3` |
| `chapter create` | `volume_already_archived` | precondition | `3` |
| `chapter create` | `storage` | internal | `70` |
| `chapter update` | `usage` | invalid_input | `2` |
| `chapter update` | `world_not_initialized` | precondition | `3` |
| `chapter update` | `chapter_not_found` | not_found | `6` |
| `chapter update` | `file_not_found` | not_found | `6` |
| `chapter update` | `content_modified_externally` | integrity | `5` |
| `chapter update` | `storage` | internal | `70` |
| `chapter get` | `usage` | invalid_input | `2` |
| `chapter get` | `world_not_initialized` | precondition | `3` |
| `chapter get` | `chapter_not_found` | not_found | `6` |
| `chapter get` | `file_not_found` | not_found | `6` |
| `chapter get` | `content_modified_externally` | integrity | `5` |
| `chapter get` | `storage` | internal | `70` |
| `chapter list` | `world_not_initialized` | precondition | `3` |
| `chapter list` | `content_modified_externally` | integrity | `5` |
| `chapter list` | `storage` | internal | `70` |
| `chapter reimport` | `usage` | invalid_input | `2` |
| `chapter reimport` | `world_not_initialized` | precondition | `3` |
| `chapter reimport` | `chapter_not_found` | not_found | `6` |
| `chapter reimport` | `file_not_found` | not_found | `6` |
| `chapter reimport` | `storage` | internal | `70` |
| `chapter status` | `usage` | invalid_input | `2` |
| `chapter status` | `world_not_initialized` | precondition | `3` |
| `chapter status` | `chapter_not_found` | not_found | `6` |
| `chapter status` | `content_modified_externally` | integrity | `5` |
| `chapter status` | `precondition_blocked` | precondition | `3` |
| `chapter status` | `invalid_state_transition` | precondition | `3` |
| `chapter status` | `storage` | internal | `70` |
| `chapter context` | `usage` | invalid_input | `2` |
| `chapter context` | `world_not_initialized` | precondition | `3` |
| `chapter context` | `chapter_not_found` | not_found | `6` |
| `chapter context` | `content_modified_externally` | integrity | `5` |
| `chapter context` | `context_budget_exceeded` | precondition | `3` |
| `chapter context` | `file_not_found` | not_found | `6` |
| `chapter context` | `storage` | internal | `70` |
| `verdict set-mainplot-landing` | `usage` | invalid_input | `2` |
| `verdict set-mainplot-landing` | `world_not_initialized` | precondition | `3` |
| `verdict set-mainplot-landing` | `chapter_not_found` | not_found | `6` |
| `verdict set-mainplot-landing` | `content_modified_externally` | integrity | `5` |
| `verdict set-mainplot-landing` | `precondition_blocked` | precondition | `3` |
| `verdict set-mainplot-landing` | `storage` | internal | `70` |
| `volume create` | `usage` | invalid_input | `2` |
| `volume create` | `world_not_initialized` | precondition | `3` |
| `volume create` | `resource_conflict` | conflict | `4` |
| `volume create` | `storage` | internal | `70` |
| `volume info` | `usage` | invalid_input | `2` |
| `volume info` | `world_not_initialized` | precondition | `3` |
| `volume info` | `volume_not_found` | not_found | `6` |
| `volume info` | `storage` | internal | `70` |
| `volume list` | `world_not_initialized` | precondition | `3` |
| `volume list` | `storage` | internal | `70` |
| `volume seal` | `usage` | invalid_input | `2` |
| `volume seal` | `world_not_initialized` | precondition | `3` |
| `volume seal` | `volume_not_found` | not_found | `6` |
| `volume seal` | `chapters_not_approved` | precondition | `3` |
| `volume seal` | `volume_already_sealed` | precondition | `3` |
| `volume seal` | `storage` | internal | `70` |
| `volume archive` | `usage` | invalid_input | `2` |
| `volume archive` | `world_not_initialized` | precondition | `3` |
| `volume archive` | `volume_not_found` | not_found | `6` |
| `volume archive` | `volume_not_sealed` | precondition | `3` |
| `volume archive` | `volume_already_archived` | precondition | `3` |
| `volume archive` | `storage` | internal | `70` |
| `volume goal set` | `usage` | invalid_input | `2` |
| `volume goal set` | `world_not_initialized` | precondition | `3` |
| `volume goal set` | `volume_not_found` | not_found | `6` |
| `volume goal set` | `volume_already_archived` | precondition | `3` |
| `volume goal set` | `storage` | internal | `70` |
| `volume goal get` | `usage` | invalid_input | `2` |
| `volume goal get` | `world_not_initialized` | precondition | `3` |
| `volume goal get` | `volume_not_found` | not_found | `6` |
| `volume goal get` | `storage` | internal | `70` |
| `volume goal remove` | `usage` | invalid_input | `2` |
| `volume goal remove` | `world_not_initialized` | precondition | `3` |
| `volume goal remove` | `volume_not_found` | not_found | `6` |
| `volume goal remove` | `volume_already_sealed` | precondition | `3` |
| `volume goal remove` | `volume_already_archived` | precondition | `3` |
| `volume goal remove` | `storage` | internal | `70` |
| `mainplot node create` | `usage` | invalid_input | `2` |
| `mainplot node create` | `world_not_initialized` | precondition | `3` |
| `mainplot node create` | `volume_not_found` | not_found | `6` |
| `mainplot node create` | `chapter_not_found` | not_found | `6` |
| `mainplot node create` | `storage` | internal | `70` |
| `mainplot node list` | `usage` | invalid_input | `2` |
| `mainplot node list` | `world_not_initialized` | precondition | `3` |
| `mainplot node list` | `volume_not_found` | not_found | `6` |
| `mainplot node list` | `storage` | internal | `70` |
| `mainplot node get` | `usage` | invalid_input | `2` |
| `mainplot node get` | `world_not_initialized` | precondition | `3` |
| `mainplot node get` | `mainplot_node_not_found` | not_found | `6` |
| `mainplot node get` | `storage` | internal | `70` |
| `mainplot node update` | `usage` | invalid_input | `2` |
| `mainplot node update` | `world_not_initialized` | precondition | `3` |
| `mainplot node update` | `mainplot_node_not_found` | not_found | `6` |
| `mainplot node update` | `storage` | internal | `70` |
| `thread create` | `usage` | invalid_input | `2` |
| `thread create` | `world_not_initialized` | precondition | `3` |
| `thread create` | `volume_not_found` | not_found | `6` |
| `thread create` | `thread_name_conflict` | conflict | `4` |
| `thread create` | `storage` | internal | `70` |
| `thread bind` | `usage` | invalid_input | `2` |
| `thread bind` | `world_not_initialized` | precondition | `3` |
| `thread bind` | `thread_not_found` | not_found | `6` |
| `thread bind` | `chapter_not_found` | not_found | `6` |
| `thread bind` | `binding_already_exists` | conflict | `4` |
| `thread bind` | `storage` | internal | `70` |
| `thread list` | `usage` | invalid_input | `2` |
| `thread list` | `world_not_initialized` | precondition | `3` |
| `thread list` | `volume_not_found` | not_found | `6` |
| `thread list` | `storage` | internal | `70` |
| `thread query` | `usage` | invalid_input | `2` |
| `thread query` | `world_not_initialized` | precondition | `3` |
| `thread query` | `chapter_not_found` | not_found | `6` |
| `thread query` | `storage` | internal | `70` |
| `thread update` | `usage` | invalid_input | `2` |
| `thread update` | `world_not_initialized` | precondition | `3` |
| `thread update` | `thread_not_found` | not_found | `6` |
| `thread update` | `storage` | internal | `70` |
| `emergence create` | `usage` | invalid_input | `2` |
| `emergence create` | `world_not_initialized` | precondition | `3` |
| `emergence create` | `volume_not_found` | not_found | `6` |
| `emergence create` | `chapter_not_found` | not_found | `6` |
| `emergence create` | `storage` | internal | `70` |
| `emergence rate` | `usage` | invalid_input | `2` |
| `emergence rate` | `world_not_initialized` | precondition | `3` |
| `emergence rate` | `emergence_not_found` | not_found | `6` |
| `emergence rate` | `invalid_state_transition` | precondition | `3` |
| `emergence rate` | `storage` | internal | `70` |
| `emergence decide` | `usage` | invalid_input | `2` |
| `emergence decide` | `world_not_initialized` | precondition | `3` |
| `emergence decide` | `emergence_not_found` | not_found | `6` |
| `emergence decide` | `invalid_state_transition` | precondition | `3` |
| `emergence decide` | `storage` | internal | `70` |
| `emergence execute` | `usage` | invalid_input | `2` |
| `emergence execute` | `world_not_initialized` | precondition | `3` |
| `emergence execute` | `emergence_not_found` | not_found | `6` |
| `emergence execute` | `chapter_not_found` | not_found | `6` |
| `emergence execute` | `invalid_state_transition` | precondition | `3` |
| `emergence execute` | `storage` | internal | `70` |
| `emergence archive` | `usage` | invalid_input | `2` |
| `emergence archive` | `world_not_initialized` | precondition | `3` |
| `emergence archive` | `emergence_not_found` | not_found | `6` |
| `emergence archive` | `invalid_state_transition` | precondition | `3` |
| `emergence archive` | `emergence_archived` | precondition | `3` |
| `emergence archive` | `storage` | internal | `70` |
| `emergence list` | `usage` | invalid_input | `2` |
| `emergence list` | `world_not_initialized` | precondition | `3` |
| `emergence list` | `volume_not_found` | not_found | `6` |
| `emergence list` | `storage` | internal | `70` |
| `emergence get` | `usage` | invalid_input | `2` |
| `emergence get` | `world_not_initialized` | precondition | `3` |
| `emergence get` | `emergence_not_found` | not_found | `6` |
| `emergence get` | `storage` | internal | `70` |
| `export volume` | `usage` | invalid_input | `2` |
| `export volume` | `world_not_initialized` | precondition | `3` |
| `export volume` | `volume_not_found` | not_found | `6` |
| `export volume` | `storage` | internal | `70` |
| `export chapter` | `usage` | invalid_input | `2` |
| `export chapter` | `world_not_initialized` | precondition | `3` |
| `export chapter` | `chapter_not_found` | not_found | `6` |
| `export chapter` | `file_not_found` | not_found | `6` |
| `export chapter` | `content_modified_externally` | integrity | `5` |
| `export chapter` | `storage` | internal | `70` |
| `export full` | `usage` | invalid_input | `2` |
| `export full` | `world_not_initialized` | precondition | `3` |
| `export full` | `storage` | internal | `70` |
| `verify integrity` | `usage` | invalid_input | `2` |
| `verify integrity` | `world_not_initialized` | precondition | `3` |
| `verify integrity` | `content_modified_externally` | integrity | `5` |
| `verify integrity` | `file_not_found` | not_found | `6` |
| `verify integrity` | `state_conflict` | integrity | `5` |
| `verify integrity` | `not_found` | not_found | `6` |
| `verify integrity` | `storage` | internal | `70` |
