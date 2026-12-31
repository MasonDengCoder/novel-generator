// character_service 模块：角色生命周期管理业务逻辑。
//
// 职责（CLAUDE.md §6 / 不变量 12）：service 持有 DB-open，command 层仅传 `target: &Path`。
// 公开函数接收 `target: &Path`，内部首行 `open_existing_at(target)?`，再把 `&Connection`
// 传给 repository / validator / guard。

use crate::domain::{Character, CharacterActiveStatus};
use crate::errors::CliError;
use crate::repositories::character_repository;
use crate::storage::connection::open_existing_at;
use crate::validators::character_state_validator;
use crate::validators::guards::volume_freeze_guard;
use std::path::Path;

/// 校验卷存在且为 active（角色创建/迁入仅允许 active 卷）。
fn ensure_volume_active(conn: &rusqlite::Connection, volume_id: i64) -> Result<(), CliError> {
    let status: String = conn
        .query_row(
            "SELECT status FROM volumes WHERE id = ?1",
            [volume_id],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                CliError::volume_not_found(format!("卷不存在：{}", volume_id))
            }
            _ => CliError::storage(format!("查询卷状态失败：{}", e)),
        })?;

    match status.as_str() {
        "active" => Ok(()),
        "sealing" | "sealed" => Err(CliError::volume_already_sealed(format!(
            "卷 {} 当前状态为 {}，无法在其下新建/迁入角色（仅 active 卷允许）",
            volume_id, status
        ))),
        "archived" => Err(CliError::volume_already_archived(format!(
            "卷 {} 已归档，无法在其下新建/迁入角色",
            volume_id
        ))),
        other => Err(CliError::volume_already_sealed(format!(
            "卷 {} 当前状态为 {}，无法在其下新建/迁入角色",
            volume_id, other
        ))),
    }
}

/// 创建角色。
pub fn create(
    target: &Path,
    volume_id: i64,
    name: &str,
    identity: Option<&str>,
    arc: Option<&str>,
    active_status: Option<&str>,
) -> Result<Character, CliError> {
    let conn = open_existing_at(target)?;

    // 卷存在且 active。
    ensure_volume_active(&conn, volume_id)?;

    // 解析活跃状态（缺省 active）。
    let status = if let Some(s) = active_status {
        character_state_validator::validate_active_status(s)?
    } else {
        CharacterActiveStatus::Active
    };

    character_repository::create(
        &conn,
        volume_id,
        name,
        identity.unwrap_or(""),
        arc.unwrap_or(""),
        status,
    )
}

/// 获取单个角色详情。
pub fn get(target: &Path, character_id: &str) -> Result<Character, CliError> {
    let conn = open_existing_at(target)?;
    character_repository::get(&conn, character_id)
}

/// 列出角色（可选按卷与活跃状态过滤）。
pub fn list(
    target: &Path,
    volume_id: Option<i64>,
    status_filter: Option<&str>,
) -> Result<Vec<Character>, CliError> {
    let conn = open_existing_at(target)?;

    // 卷存在性校验（仅当指定卷时）。
    if let Some(vid) = volume_id {
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM volumes WHERE id = ?1)",
                [vid],
                |row| row.get(0),
            )
            .map_err(|e| CliError::storage(format!("检查卷是否存在失败：{}", e)))?;
        if !exists {
            return Err(CliError::volume_not_found(format!("卷不存在：{}", vid)));
        }
    }

    let status = if let Some(s) = status_filter {
        Some(character_state_validator::validate_active_status(s)?)
    } else {
        None
    };

    character_repository::list(&conn, volume_id, status)
}

/// 更新角色的可变字段（部分更新：未提供的字段保留原值）。
pub fn update(
    target: &Path,
    character_id: &str,
    name: Option<&str>,
    identity: Option<&str>,
    arc: Option<&str>,
    volume_id: Option<i64>,
) -> Result<Character, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_character_volume_not_archived(&conn, character_id)?;

    let current = character_repository::get(&conn, character_id)?;

    // 迁入目标卷须存在且 active。
    if let Some(vid) = volume_id {
        ensure_volume_active(&conn, vid)?;
    }

    // 合并：未提供的字段保留原值。
    let new_name = name.unwrap_or(&current.name);
    let new_identity = identity.unwrap_or(&current.identity);
    let new_arc = arc.unwrap_or(&current.arc);
    let new_volume = volume_id.unwrap_or(current.volume_id);

    character_repository::update_fields(
        &conn,
        character_id,
        new_name,
        new_identity,
        new_arc,
        new_volume,
    )?;

    character_repository::get(&conn, character_id)
}

/// 推进角色活跃状态（active ↔ dormant）。
pub fn status(
    target: &Path,
    character_id: &str,
    to_status: &str,
) -> Result<Character, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_character_volume_not_archived(&conn, character_id)?;

    let target_status = character_state_validator::validate_active_status(to_status)?;
    let current = character_repository::get(&conn, character_id)?;

    character_state_validator::validate_transition(current.active_status, target_status)?;

    character_repository::transition(&conn, character_id, target_status)?;

    character_repository::get(&conn, character_id)
}

/// 登记角色快照（--reactivation 时登记 dormant 角色的重激活快照）。
#[allow(clippy::too_many_arguments)]
pub fn snapshot(
    target: &Path,
    character_id: &str,
    kind: &str,
    content: &str,
    source_refs: Option<&str>,
    reactivation: bool,
) -> Result<Character, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_character_volume_not_archived(&conn, character_id)?;

    let current = character_repository::get(&conn, character_id)?;

    if reactivation {
        // 重激活快照仅对 dormant 角色有意义。
        character_state_validator::validate_reactivation_allowed(current.active_status)?;
        character_repository::set_reactivation_snapshot(&conn, character_id, content)?;
    } else {
        let kind = character_state_validator::validate_snapshot_kind(kind)?;
        character_repository::set_snapshot(&conn, character_id, kind, content, source_refs)?;
    }

    character_repository::get(&conn, character_id)
}
