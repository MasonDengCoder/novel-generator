// section_repository 模块：封装小节 CRUD。
//
// 职责（CLAUDE.md §6）：封装 SQL 查询，不做业务判断。

use crate::domain::Section;
use crate::errors::CliError;
use rusqlite::{Connection, params};

fn now_timestamp() -> Result<String, CliError> {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))
}

const SELECT_COLUMNS: &str =
    "id, event_id, title, map, phase, time, scene_intent, mainplot_beat, created_at, updated_at";

fn map_row(row: &rusqlite::Row) -> rusqlite::Result<Section> {
    Ok(Section {
        id: row.get(0)?,
        event_id: row.get(1)?,
        title: row.get(2)?,
        map: row.get(3)?,
        phase: row.get(4)?,
        time: row.get(5)?,
        scene_intent: row.get(6)?,
        mainplot_beat: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

/// 创建小节。
#[allow(clippy::too_many_arguments)]
pub fn create(
    conn: &Connection,
    event_id: &str,
    title: &str,
    map: Option<&str>,
    phase: Option<&str>,
    time: Option<&str>,
    scene_intent: Option<&str>,
    mainplot_beat: Option<&str>,
) -> Result<Section, CliError> {
    let timestamp = now_timestamp()?;

    // 全局自增序号：sec-<seq>（三位零填充）。
    let max_seq: Option<i64> = conn
        .query_row(
            "SELECT MAX(CAST(SUBSTR(id, 5) AS INTEGER)) FROM sections",
            [],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询小节最大序号失败：{}", e)))?;
    let seq = max_seq.unwrap_or(0) + 1;
    let id = format!("sec-{:03}", seq);

    conn.execute(
        "INSERT INTO sections (id, event_id, title, map, phase, time, scene_intent, mainplot_beat, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            id,
            event_id,
            title,
            map,
            phase,
            time,
            scene_intent,
            mainplot_beat,
            timestamp,
        ],
    )
    .map_err(|e| CliError::storage(format!("创建小节失败：{}", e)))?;

    get(conn, &id)
}

/// 根据 ID 获取小节。
pub fn get(conn: &Connection, section_id: &str) -> Result<Section, CliError> {
    let query = format!("SELECT {} FROM sections WHERE id = ?1", SELECT_COLUMNS);
    conn.query_row(&query, params![section_id], map_row)
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                CliError::section_not_found(format!("小节 '{}' 不存在", section_id))
            }
            _ => CliError::storage(format!("查询小节失败：{}", e)),
        })
}

/// 列出小节（全部或按事件过滤，按创建时间升序）。
pub fn list(conn: &Connection, event_id: Option<&str>) -> Result<Vec<Section>, CliError> {
    let (query, params): (String, Vec<Box<dyn rusqlite::ToSql>>) = if let Some(eid) = event_id {
        (
            format!(
                "SELECT {} FROM sections WHERE event_id = ?1 ORDER BY created_at ASC",
                SELECT_COLUMNS
            ),
            vec![Box::new(eid.to_string())],
        )
    } else {
        (
            format!("SELECT {} FROM sections ORDER BY created_at ASC", SELECT_COLUMNS),
            vec![],
        )
    };

    let mut stmt = conn
        .prepare(&query)
        .map_err(|e| CliError::storage(format!("准备查询小节列表失败：{}", e)))?;
    let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows = stmt
        .query_map(params_refs.as_slice(), map_row)
        .map_err(|e| CliError::storage(format!("查询小节列表失败：{}", e)))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| CliError::storage(format!("解析小节失败：{}", e)))?);
    }
    Ok(result)
}
