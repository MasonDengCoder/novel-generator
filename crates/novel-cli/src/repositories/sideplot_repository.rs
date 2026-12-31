// sideplot_repository 模块：封装旁门 CRUD 与状态转换。
//
// 职责（CLAUDE.md §6）：封装 SQL 查询，不做业务判断。

use crate::domain::{Sideplot, SideplotKind, SideplotStatus};
use crate::errors::CliError;
use rusqlite::{Connection, params};

fn now_timestamp() -> Result<String, CliError> {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))
}

const SELECT_COLUMNS: &str = "id, volume_id, kind, title, summary, status, created_at, updated_at";

fn map_row(row: &rusqlite::Row) -> rusqlite::Result<Sideplot> {
    let kind_str: String = row.get(2)?;
    let kind = SideplotKind::from_str(&kind_str).unwrap_or(SideplotKind::Subplot);
    let status_str: String = row.get(5)?;
    let status = SideplotStatus::from_str(&status_str).unwrap_or(SideplotStatus::Open);
    Ok(Sideplot {
        id: row.get(0)?,
        volume_id: row.get(1)?,
        kind,
        title: row.get(3)?,
        summary: row.get(4)?,
        status,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

/// 创建旁门。
pub fn create(
    conn: &Connection,
    volume_id: i64,
    kind: SideplotKind,
    title: &str,
    summary: &str,
) -> Result<Sideplot, CliError> {
    let timestamp = now_timestamp()?;

    // 卷内自增序号：sp-<vol>-<seq>（三位零填充）。
    let max_seq: Option<i64> = conn
        .query_row(
            "SELECT MAX(sequence_number) FROM sideplots WHERE volume_id = ?1",
            [volume_id],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询旁门最大序号失败：{}", e)))?;
    let seq = max_seq.unwrap_or(0) + 1;
    let id = format!("sp-{}-{:03}", volume_id, seq);

    conn.execute(
        "INSERT INTO sideplots (id, volume_id, sequence_number, kind, title, summary, status, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'open', ?7, ?7)",
        params![id, volume_id, seq, kind.as_str(), title, summary, timestamp],
    )
    .map_err(|e| CliError::storage(format!("创建旁门失败：{}", e)))?;

    get(conn, &id)
}

/// 根据 ID 获取旁门。
pub fn get(conn: &Connection, sideplot_id: &str) -> Result<Sideplot, CliError> {
    let query = format!("SELECT {} FROM sideplots WHERE id = ?1", SELECT_COLUMNS);
    conn.query_row(&query, params![sideplot_id], map_row)
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                CliError::sideplot_not_found(format!("旁门 '{}' 不存在", sideplot_id))
            }
            _ => CliError::storage(format!("查询旁门失败：{}", e)),
        })
}

/// 列出卷内旁门（可选按种类与状态过滤，按创建时间升序）。
pub fn list(
    conn: &Connection,
    volume_id: i64,
    kind_filter: Option<SideplotKind>,
    status_filter: Option<SideplotStatus>,
) -> Result<Vec<Sideplot>, CliError> {
    let mut query = format!("SELECT {} FROM sideplots WHERE volume_id = ?", SELECT_COLUMNS);
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(volume_id)];

    if let Some(kind) = kind_filter {
        query.push_str(" AND kind = ?");
        params.push(Box::new(kind.as_str().to_string()));
    }
    if let Some(status) = status_filter {
        query.push_str(" AND status = ?");
        params.push(Box::new(status.as_str().to_string()));
    }
    query.push_str(" ORDER BY created_at ASC, sequence_number ASC");

    let mut stmt = conn
        .prepare(&query)
        .map_err(|e| CliError::storage(format!("准备查询旁门列表失败：{}", e)))?;
    let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows = stmt
        .query_map(params_refs.as_slice(), map_row)
        .map_err(|e| CliError::storage(format!("查询旁门列表失败：{}", e)))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| CliError::storage(format!("解析旁门失败：{}", e)))?);
    }
    Ok(result)
}

/// 更新旁门的可变字段（整体替换，由 service 层完成「未提供则保留原值」的合并）。
/// kind 不可变（创建时确定），不在更新列中。
pub fn update_fields(
    conn: &Connection,
    sideplot_id: &str,
    title: &str,
    summary: &str,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = conn
        .execute(
            "UPDATE sideplots SET title = ?1, summary = ?2, updated_at = ?3 WHERE id = ?4",
            params![title, summary, timestamp, sideplot_id],
        )
        .map_err(|e| CliError::storage(format!("更新旁门失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::sideplot_not_found(format!(
            "旁门 '{}' 不存在",
            sideplot_id
        )));
    }
    Ok(())
}

/// 推进旁门状态（open → planted → advanced → payoff|closed）。
pub fn transition(
    conn: &Connection,
    sideplot_id: &str,
    status: SideplotStatus,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = conn
        .execute(
            "UPDATE sideplots SET status = ?1, updated_at = ?2 WHERE id = ?3",
            params![status.as_str(), timestamp, sideplot_id],
        )
        .map_err(|e| CliError::storage(format!("推进旁门状态失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::sideplot_not_found(format!(
            "旁门 '{}' 不存在",
            sideplot_id
        )));
    }
    Ok(())
}
