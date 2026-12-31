-- V012__events_sections.sql
-- 设定分层与滚动规划：事件（events）与小节（sections）两张表，支撑滚动规划窗口的
-- 「卷 → 事件 → 小节 → 章」层级。
--
-- 注意（CLAUDE.md §9）：SQLite schema、迁移文件名均为非稳定实现细节，不作为跨层契约。
-- 稳定的 CLI Contract 位于 contracts/cli/commands.md 与 json-schemas/*.schema.json。

-- 事件表：卷内承接卷目标或支线推进的情节单元。
-- 状态机：planned（已规划）→ active（进行中）→ resolved/deferred/converted/failed（卷末终态）；
-- 也允许 planned 直接收束到终态。deferred/converted 必须绑定后续去向（follow_up）。
CREATE TABLE IF NOT EXISTS events (
    id                   TEXT PRIMARY KEY,          -- 格式：ev-<seq>（全局三位序号）
    volume_id            INTEGER NOT NULL,          -- 引用 volumes(id)
    title                TEXT NOT NULL,
    cause                TEXT,                       -- 原因
    expected_outcome     TEXT,                       -- 预期结果
    mainplot_node_id     TEXT,                       -- 主线绑定（可选，引用 mainplot_nodes.id）
    is_mainplot_critical INTEGER NOT NULL DEFAULT 0 CHECK(is_mainplot_critical IN (0, 1)),
    related_sideplot     TEXT,                       -- 关联支线（M5 前为自由文本）
    status               TEXT NOT NULL DEFAULT 'planned'
                         CHECK(status IN ('planned', 'active', 'resolved', 'deferred', 'converted', 'failed')),
    follow_up            TEXT,                       -- 后续去向（deferred/converted 必填）
    resolved_at          TEXT,                       -- 收束时间（终态时间戳）
    created_at           TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at           TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (volume_id) REFERENCES volumes(id),
    FOREIGN KEY (mainplot_node_id) REFERENCES mainplot_nodes(id)
);

CREATE INDEX IF NOT EXISTS idx_events_volume ON events(volume_id);
CREATE INDEX IF NOT EXISTS idx_events_status ON events(volume_id, status);

-- 小节表：事件下的 context 分组单元，不单独做最终收束判定。
CREATE TABLE IF NOT EXISTS sections (
    id            TEXT PRIMARY KEY,                 -- 格式：sec-<seq>（全局三位序号）
    event_id      TEXT NOT NULL,                    -- 所属事件，引用 events(id)
    title         TEXT NOT NULL,
    map           TEXT,                             -- 地图/地点
    phase         TEXT,                             -- 阶段
    time          TEXT,                             -- 时间
    scene_intent  TEXT,                             -- 场景意图
    mainplot_beat TEXT,                             -- 可选主线节拍，引用 mainplot_nodes.id
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at    TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (event_id) REFERENCES events(id),
    FOREIGN KEY (mainplot_beat) REFERENCES mainplot_nodes(id)
);

CREATE INDEX IF NOT EXISTS idx_sections_event ON sections(event_id);
