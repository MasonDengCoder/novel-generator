-- V011__residues_phase_logs.sql
-- 残余（residue）与四相日志（phase-log）两张表。
--
-- 残余：章节创作过程中产生的长残余文本，与正文分离存储在 .novel/content/residues/<chapter-id>.md，
-- 采用「文件 + SQLite 元数据索引」混合策略（同 chapters 的 hash 检测模式）。
-- 四相日志：章节的四个语义维度（设定吸收/主线推进/涌现响应/节奏控制）的阶段记录。
--
-- 注意（CLAUDE.md §9）：SQLite schema、迁移文件名均为非稳定实现细节，不作为跨层契约。

CREATE TABLE IF NOT EXISTS residues (
    chapter_id   TEXT PRIMARY KEY REFERENCES chapters(id),
    content_hash TEXT NOT NULL,
    word_count   INTEGER NOT NULL DEFAULT 0,
    is_empty     INTEGER NOT NULL DEFAULT 0 CHECK(is_empty IN (0, 1)),
    created_at   TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS phase_logs (
    id         TEXT PRIMARY KEY,      -- 格式：ph-<seq>（全局自增序号）
    chapter_id TEXT NOT NULL REFERENCES chapters(id),
    phase      TEXT NOT NULL,         -- 阶段名（可配置，默认 birth/dwell/decay/death）
    dimension  TEXT NOT NULL CHECK(dimension IN ('setting', 'mainplot', 'emergence', 'pacing')),
    note       TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_phase_logs_chapter ON phase_logs(chapter_id);
