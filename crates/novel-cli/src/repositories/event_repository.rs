// event_repository 模块：封装事件 CRUD 与状态转换。
//
// 职责（CLAUDE.md §6）：封装 SQL 查询，不做业务判断。

use crate::domain::{Event, EventStatus};
use crate::errors::CliError;
use rusqlite::{Connection, params};

fn now_timestamp() -> Result<String, CliError> {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))
}

const SELECT_COLUMNS: &str = "id, volume_id, title, cause, expected_outcome, mainplot_node_id, \
     is_mainplot_critical, related_sideplot, status, follow_up, resolved_at, created_at, updated_at";

fn map_row(row: &rusqlite::Row) -> rusqlite::Result<Event> {
    let status_str: String = row.get(8)?;
    let status = EventStatus::from_str(&status_str).unwrap_or(EventStatus::Planned);
    Ok(Event {
        id: row.get(0)?,
        volume_id: row.get(1)?,
        title: row.get(2)?,
        cause: row.get(3)?,
        expected_outcome: row.get(4)?,
        mainplot_node_id: row.get(5)?,
        is_mainplot_critical: row.get::<_, i64>(6)? != 0,
        related_sideplot: row.get(7)?,
        status,
        follow_up: row.get(9)?,
        resolved_at: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
    })
}

/// 创建事件。
#[allow(clippy::too_many_arguments)]
pub fn create(
    conn: &Connection,
    volume_id: i64,
    title: &str,
    cause: Option<&str>,
    expected_outcome: Option<&str>,
    mainplot_node_id: Option<&str>,
    is_mainplot_critical: bool,
    related_sideplot: Option<&str>,
) -> Result<Event, CliError> {
    let timestamp = now_timestamp()?;

    // 全局自增序号：ev-<seq>（三位零填充）。
    let max_seq: Option<i64> = conn
        .query_row(
            "SELECT MAX(CAST(SUBSTR(id, 4) AS INTEGER)) FROM events",
            [],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询事件最大序号失败：{}", e)))?;
    let seq = max_seq.unwrap_or(0) + 1;
    let id = format!("ev-{:03}", seq);

    conn.execute(
        "INSERT INTO events (id, volume_id, title, cause, expected_outcome, mainplot_node_id, \
         is_mainplot_critical, related_sideplot, status, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'planned', ?9, ?9)",
        params![
            id,
            volume_id,
            title,
            cause,
            expected_outcome,
            mainplot_node_id,
            is_mainplot_critical as i64,
            related_sideplot,
            timestamp,
        ],
    )
    .map_err(|e| CliError::storage(format!("创建事件失败：{}", e)))?;

    get(conn, &id)
}

/// 根据 ID 获取事件。
pub fn get(conn: &Connection, event_id: &str) -> Result<Event, CliError> {
    let query = format!("SELECT {} FROM events WHERE id = ?1", SELECT_COLUMNS);
    conn.query_row(&query, params![event_id], map_row)
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                CliError::event_not_found(format!("事件 '{}' 不存在", event_id))
            }
            _ => CliError::storage(format!("查询事件失败：{}", e)),
        })
}

/// 列出卷内事件（可选状态过滤，按创建时间升序）。
pub fn list(
    conn: &Connection,
    volume_id: i64,
    status_filter: Option<EventStatus>,
) -> Result<Vec<Event>, CliError> {
    let (query, params): (String, Vec<Box<dyn rusqlite::ToSql>>) = if let Some(status) = status_filter {
        (
            format!(
                "SELECT {} FROM events WHERE volume_id = ?1 AND status = ?2 ORDER BY created_at ASC",
                SELECT_COLUMNS
            ),
            vec![Box::new(volume_id), Box::new(status.as_str().to_string())],
        )
    } else {
        (
            format!(
                "SELECT {} FROM events WHERE volume_id = ?1 ORDER BY created_at ASC",
                SELECT_COLUMNS
            ),
            vec![Box::new(volume_id)],
        )
    };

    let mut stmt = conn
        .prepare(&query)
        .map_err(|e| CliError::storage(format!("准备查询事件列表失败：{}", e)))?;
    let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows = stmt
        .query_map(params_refs.as_slice(), map_row)
        .map_err(|e| CliError::storage(format!("查询事件列表失败：{}", e)))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| CliError::storage(format!("解析事件失败：{}", e)))?);
    }
    Ok(result)
}

/// 更新事件的可变字段（整体替换，由 service 层完成「未提供则保留原值」的合并）。
#[allow(clippy::too_many_arguments)]
pub fn update_fields(
    conn: &Connection,
    event_id: &str,
    title: &str,
    cause: Option<&str>,
    expected_outcome: Option<&str>,
    mainplot_node_id: Option<&str>,
    is_mainplot_critical: bool,
    related_sideplot: Option<&str>,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = conn
        .execute(
            "UPDATE events SET title = ?1, cause = ?2, expected_outcome = ?3, mainplot_node_id = ?4, \
             is_mainplot_critical = ?5, related_sideplot = ?6, updated_at = ?7 WHERE id = ?8",
            params![
                title,
                cause,
                expected_outcome,
                mainplot_node_id,
                is_mainplot_critical as i64,
                related_sideplot,
                timestamp,
                event_id,
            ],
        )
        .map_err(|e| CliError::storage(format!("更新事件失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::event_not_found(format!(
            "事件 '{}' 不存在",
            event_id
        )));
    }
    Ok(())
}

/// 推进事件状态，终态写入 resolved_at；deferred/converted 由 service 层保证已绑 follow_up。
pub fn transition(
    conn: &Connection,
    event_id: &str,
    status: EventStatus,
    follow_up: Option<&str>,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let resolved_at = if status.is_terminal() {
        Some(timestamp.clone())
    } else {
        None
    };

    let rows_affected = conn
        .execute(
            "UPDATE events SET status = ?1, follow_up = ?2, resolved_at = ?3, updated_at = ?4 WHERE id = ?5",
            params![status.as_str(), follow_up, resolved_at, timestamp, event_id],
        )
        .map_err(|e| CliError::storage(format!("推进事件状态失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::event_not_found(format!(
            "事件 '{}' 不存在",
            event_id
        )));
    }
    Ok(())
}
