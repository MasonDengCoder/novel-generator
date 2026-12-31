-- V015__creation_cycle.sql
-- 创作周期：世界级生命周期状态机（开天 → 编织 → 运行 → 封典 → 完成）。
--
-- 单行表（id=1）记录当前创作周期阶段。阶段推进由 `novel cycle advance` 执行并携带门禁；
-- 终检由 `novel cycle final-check` 执行（仅封典阶段可用）。
--
-- 注意（CLAUDE.md §9）：SQLite schema、迁移文件名均为非稳定实现细节，不作为跨层契约。
-- 稳定的 CLI Contract 位于 contracts/cli/commands.md 与 json-schemas/*.schema.json。

CREATE TABLE IF NOT EXISTS creation_cycle (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    phase      TEXT NOT NULL CHECK (phase IN ('genesis', 'weaving', 'operation', 'finalization', 'complete')),
    updated_at TEXT NOT NULL
);

INSERT INTO creation_cycle (id, phase, updated_at)
VALUES (1, 'genesis', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'));
