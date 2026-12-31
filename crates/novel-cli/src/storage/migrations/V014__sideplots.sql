-- V014__sideplots.sql
-- 设定分层与滚动规划：旁门（sideplots）统一表，支撑「支线/伏笔/爽点/读者承诺」。
--
-- 注意（CLAUDE.md §9）：SQLite schema、迁移文件名均为非稳定实现细节，不作为跨层契约。
-- 稳定的 CLI Contract 位于 contracts/cli/commands.md 与 json-schemas/*.schema.json。

-- 旁门统一表：卷内小势元素（支线 subplot / 伏笔 foreshadowing / 爽点 payoff / 承诺 promise）。
-- 状态机：open → planted → advanced → payoff|closed（payoff/closed 为终态）；
-- 卷内旁门须在封卷前收束到终态（payoff/closed）。
CREATE TABLE IF NOT EXISTS sideplots (
    id              TEXT PRIMARY KEY,   -- 格式：sp-<vol>-<seq>（卷内三位序号）
    volume_id       INTEGER NOT NULL,   -- 所属卷，引用 volumes(id)
    sequence_number INTEGER NOT NULL,   -- 卷内序号（仅用于生成 id，不出现在 JSON 契约）
    kind            TEXT NOT NULL
                    CHECK(kind IN ('subplot', 'foreshadowing', 'payoff', 'promise')),
    title           TEXT NOT NULL,      -- 标题
    summary         TEXT NOT NULL DEFAULT '',  -- 摘要/内容
    status          TEXT NOT NULL DEFAULT 'open'
                    CHECK(status IN ('open', 'planted', 'advanced', 'payoff', 'closed')),
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (volume_id) REFERENCES volumes(id)
);

CREATE INDEX IF NOT EXISTS idx_sideplots_volume ON sideplots(volume_id);
CREATE INDEX IF NOT EXISTS idx_sideplots_status ON sideplots(volume_id, status);
