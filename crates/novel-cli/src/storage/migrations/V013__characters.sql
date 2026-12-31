-- V013__characters.sql
-- 设定分层与滚动规划：角色（characters）表，支撑「角色、弧光、活跃状态、重激活快照」。
--
-- 注意（CLAUDE.md §9）：SQLite schema、迁移文件名均为非稳定实现细节，不作为跨层契约。
-- 稳定的 CLI Contract 位于 contracts/cli/commands.md 与 json-schemas/*.schema.json。

-- 角色表：跨卷持久实体，记录身份、弧光、活跃状态与快照。
-- 活跃状态机：active（活跃）↔ dormant（沉眠），双向转换；
-- dormant 角色须在封卷前登记重激活快照（reactivation_snapshot）。
-- 当前快照（snapshot_*）由外部 Agent 推理后登记，必须标记 derived/inferred、
-- 保留 sourceRefs 并以 snapshot_updated_at 支持过期检测。
CREATE TABLE IF NOT EXISTS characters (
    id                       TEXT PRIMARY KEY,       -- 格式：ch-<seq>（全局三位序号）
    volume_id                INTEGER NOT NULL,       -- 当前所属卷，引用 volumes(id)
    name                     TEXT NOT NULL,          -- 姓名
    identity                 TEXT NOT NULL DEFAULT '',  -- 身份/定位
    arc                      TEXT NOT NULL DEFAULT '',  -- 角色弧光
    active_status            TEXT NOT NULL DEFAULT 'active'
                             CHECK(active_status IN ('active', 'dormant')),
    snapshot_kind            TEXT CHECK(snapshot_kind IN ('derived', 'inferred')), -- 当前快照来源标记
    snapshot_content         TEXT,                   -- 当前快照（心理/关系/资源/局面）
    snapshot_source_refs     TEXT,                   -- 当前快照 sourceRefs
    snapshot_updated_at      TEXT,                   -- 当前快照更新时间（过期检测）
    reactivation_snapshot    TEXT,                   -- dormant 角色的重激活快照
    reactivation_snapshot_at TEXT,                   -- 重激活快照登记时间
    created_at               TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at               TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (volume_id) REFERENCES volumes(id)
);

CREATE INDEX IF NOT EXISTS idx_characters_volume ON characters(volume_id);
CREATE INDEX IF NOT EXISTS idx_characters_status ON characters(volume_id, active_status);
