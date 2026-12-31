// phase_log_repository 模块：四相日志 CRUD。

use crate::errors::CliError;
use rusqlite::Connection;

/// 四相日志条目。
#[derive(Debug, Clone)]
pub struct PhaseLog {
    pub id: String,
    pub chapter_id: String,
    pub phase: String,
    pub dimension: String,
    pub note: Option<String>,
    pub created_at: String,
}

/// 四相日志四维度合法值（设定吸收/主线推进/涌现响应/节奏控制）。
pub const DIMENSIONS: &[&str] = &["setting", "mainplot", "emergence", "pacing"];

/// 新增一条四相日志。
pub fn add(
    conn: &Connection,
    chapter_id: &str,
    phase: &str,
    dimension: &str,
    note: &str,
) -> Result<PhaseLog, CliError> {
    // 生成全局自增 id：ph-<seq>。
    let max_seq: Option<i64> = conn
        .query_row(
            "SELECT MAX(CAST(SUBSTR(id, 4) AS INTEGER)) FROM phase_logs",
            [],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询四相日志最大序号失败：{}", e)))?;
    let seq = max_seq.unwrap_or(0) + 1;
    let id = format!("ph-{}", seq);

    let now = time::OffsetDateTime::now_utc();
    let timestamp = now
        .format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))?;

    let note_opt = if note.is_empty() {
        None
    } else {
        Some(note.to_string())
    };

    conn.execute(
        "INSERT INTO phase_logs (id, chapter_id, phase, dimension, note, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![id, chapter_id, phase, dimension, note_opt, timestamp],
    )
    .map_err(|e| CliError::storage(format!("写入四相日志失败：{}", e)))?;

    Ok(PhaseLog {
        id,
        chapter_id: chapter_id.to_string(),
        phase: phase.to_string(),
        dimension: dimension.to_string(),
        note: note_opt,
        created_at: timestamp,
    })
}

/// 列出章节的四相日志（按创建时间升序）。
pub fn list(conn: &Connection, chapter_id: &str) -> Result<Vec<PhaseLog>, CliError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, chapter_id, phase, dimension, note, created_at \
             FROM phase_logs WHERE chapter_id = ?1 ORDER BY created_at ASC",
        )
        .map_err(|e| CliError::storage(format!("准备查询四相日志失败：{}", e)))?;

    let rows = stmt
        .query_map([chapter_id], |r| {
            Ok(PhaseLog {
                id: r.get(0)?,
                chapter_id: r.get(1)?,
                phase: r.get(2)?,
                dimension: r.get(3)?,
                note: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(|e| CliError::storage(format!("查询四相日志失败：{}", e)))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| CliError::storage(format!("解析四相日志失败：{}", e)))?);
    }
    Ok(result)
}

/// 四相日志是否存在（用于 review 门禁：至少一条）。
pub fn exists(conn: &Connection, chapter_id: &str) -> Result<bool, CliError> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM phase_logs WHERE chapter_id = ?1",
            [chapter_id],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询四相日志是否存在失败：{}", e)))?;
    Ok(count > 0)
}
