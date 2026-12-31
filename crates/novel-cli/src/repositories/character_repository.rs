// character_repository 模块：封装角色 CRUD、活跃状态转换与快照登记。
//
// 职责（CLAUDE.md §6）：封装 SQL 查询，不做业务判断。

use crate::domain::{Character, CharacterActiveStatus, SnapshotKind};
use crate::errors::CliError;
use rusqlite::{Connection, params};

fn now_timestamp() -> Result<String, CliError> {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))
}

const SELECT_COLUMNS: &str = "id, volume_id, name, identity, arc, active_status, snapshot_kind, \
     snapshot_content, snapshot_source_refs, snapshot_updated_at, reactivation_snapshot, \
     reactivation_snapshot_at, created_at, updated_at";

fn map_row(row: &rusqlite::Row) -> rusqlite::Result<Character> {
    let active_status_str: String = row.get(5)?;
    let active_status =
        CharacterActiveStatus::from_str(&active_status_str).unwrap_or(CharacterActiveStatus::Active);
    let snapshot_kind: Option<String> = row.get(6)?;
    let snapshot_kind = snapshot_kind.and_then(|k| SnapshotKind::from_str(&k));
    Ok(Character {
        id: row.get(0)?,
        volume_id: row.get(1)?,
        name: row.get(2)?,
        identity: row.get(3)?,
        arc: row.get(4)?,
        active_status,
        snapshot_kind,
        snapshot_content: row.get(7)?,
        snapshot_source_refs: row.get(8)?,
        snapshot_updated_at: row.get(9)?,
        reactivation_snapshot: row.get(10)?,
        reactivation_snapshot_at: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

/// 创建角色。
pub fn create(
    conn: &Connection,
    volume_id: i64,
    name: &str,
    identity: &str,
    arc: &str,
    active_status: CharacterActiveStatus,
) -> Result<Character, CliError> {
    let timestamp = now_timestamp()?;

    // 全局自增序号：ch-<seq>（三位零填充）。
    let max_seq: Option<i64> = conn
        .query_row(
            "SELECT MAX(CAST(SUBSTR(id, 4) AS INTEGER)) FROM characters",
            [],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询角色最大序号失败：{}", e)))?;
    let seq = max_seq.unwrap_or(0) + 1;
    let id = format!("ch-{:03}", seq);

    conn.execute(
        "INSERT INTO characters (id, volume_id, name, identity, arc, active_status, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![id, volume_id, name, identity, arc, active_status.as_str(), timestamp],
    )
    .map_err(|e| CliError::storage(format!("创建角色失败：{}", e)))?;

    get(conn, &id)
}

/// 根据 ID 获取角色。
pub fn get(conn: &Connection, character_id: &str) -> Result<Character, CliError> {
    let query = format!("SELECT {} FROM characters WHERE id = ?1", SELECT_COLUMNS);
    conn.query_row(&query, params![character_id], map_row)
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                CliError::character_not_found(format!("角色 '{}' 不存在", character_id))
            }
            _ => CliError::storage(format!("查询角色失败：{}", e)),
        })
}

/// 列出角色（可选按卷与活跃状态过滤，按创建时间升序）。
pub fn list(
    conn: &Connection,
    volume_id: Option<i64>,
    status_filter: Option<CharacterActiveStatus>,
) -> Result<Vec<Character>, CliError> {
    let mut query = format!("SELECT {} FROM characters", SELECT_COLUMNS);
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    let mut conditions: Vec<&str> = Vec::new();

    if let Some(vid) = volume_id {
        conditions.push("volume_id = ?");
        params.push(Box::new(vid));
    }
    if let Some(status) = status_filter {
        conditions.push("active_status = ?");
        params.push(Box::new(status.as_str().to_string()));
    }
    if !conditions.is_empty() {
        query.push_str(" WHERE ");
        query.push_str(&conditions.join(" AND "));
    }
    query.push_str(" ORDER BY created_at ASC");

    let mut stmt = conn
        .prepare(&query)
        .map_err(|e| CliError::storage(format!("准备查询角色列表失败：{}", e)))?;
    let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows = stmt
        .query_map(params_refs.as_slice(), map_row)
        .map_err(|e| CliError::storage(format!("查询角色列表失败：{}", e)))?;

    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| CliError::storage(format!("解析角色失败：{}", e)))?);
    }
    Ok(result)
}

/// 更新角色的可变字段（整体替换，由 service 层完成「未提供则保留原值」的合并）。
pub fn update_fields(
    conn: &Connection,
    character_id: &str,
    name: &str,
    identity: &str,
    arc: &str,
    volume_id: i64,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = conn
        .execute(
            "UPDATE characters SET name = ?1, identity = ?2, arc = ?3, volume_id = ?4, updated_at = ?5 \
             WHERE id = ?6",
            params![name, identity, arc, volume_id, timestamp, character_id],
        )
        .map_err(|e| CliError::storage(format!("更新角色失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::character_not_found(format!(
            "角色 '{}' 不存在",
            character_id
        )));
    }
    Ok(())
}

/// 推进角色活跃状态（active ↔ dormant）。
///
/// 转换到 active（重激活）时清空重激活快照（已过期）；转换到 dormant 时保留
/// （重激活快照由外部 Agent 在封卷前登记）。
pub fn transition(
    conn: &Connection,
    character_id: &str,
    status: CharacterActiveStatus,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = if status == CharacterActiveStatus::Active {
        conn.execute(
            "UPDATE characters SET active_status = ?1, reactivation_snapshot = NULL, \
             reactivation_snapshot_at = NULL, updated_at = ?2 WHERE id = ?3",
            params![status.as_str(), timestamp, character_id],
        )
    } else {
        conn.execute(
            "UPDATE characters SET active_status = ?1, updated_at = ?2 WHERE id = ?3",
            params![status.as_str(), timestamp, character_id],
        )
    }
    .map_err(|e| CliError::storage(format!("推进角色活跃状态失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::character_not_found(format!(
            "角色 '{}' 不存在",
            character_id
        )));
    }
    Ok(())
}

/// 登记/更新角色当前快照（必须标记 derived/inferred，保留 sourceRefs，更新时间戳）。
pub fn set_snapshot(
    conn: &Connection,
    character_id: &str,
    kind: SnapshotKind,
    content: &str,
    source_refs: Option<&str>,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = conn
        .execute(
            "UPDATE characters SET snapshot_kind = ?1, snapshot_content = ?2, \
             snapshot_source_refs = ?3, snapshot_updated_at = ?4, updated_at = ?4 WHERE id = ?5",
            params![kind.as_str(), content, source_refs, timestamp, character_id],
        )
        .map_err(|e| CliError::storage(format!("登记角色快照失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::character_not_found(format!(
            "角色 '{}' 不存在",
            character_id
        )));
    }
    Ok(())
}

/// 登记 dormant 角色的重激活快照。
pub fn set_reactivation_snapshot(
    conn: &Connection,
    character_id: &str,
    content: &str,
) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    let rows_affected = conn
        .execute(
            "UPDATE characters SET reactivation_snapshot = ?1, reactivation_snapshot_at = ?2, \
             updated_at = ?2 WHERE id = ?3",
            params![content, timestamp, character_id],
        )
        .map_err(|e| CliError::storage(format!("登记重激活快照失败：{}", e)))?;

    if rows_affected == 0 {
        return Err(CliError::character_not_found(format!(
            "角色 '{}' 不存在",
            character_id
        )));
    }
    Ok(())
}
