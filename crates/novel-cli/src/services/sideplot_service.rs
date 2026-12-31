// sideplot_service 模块：旁门生命周期管理业务逻辑。
//
// 职责（CLAUDE.md §6 / 不变量 12）：service 持有 DB-open，command 层仅传 `target: &Path`。
// 公开函数接收 `target: &Path`，内部首行 `open_existing_at(target)?`，再把 `&Connection`
// 传给 repository / validator / guard。

use crate::domain::Sideplot;
use crate::errors::CliError;
use crate::repositories::sideplot_repository;
use crate::storage::connection::open_existing_at;
use crate::validators::guards::volume_freeze_guard;
use crate::validators::sideplot_state_validator;
use std::path::Path;

/// 校验卷存在且为 active（旁门创建仅允许 active 卷）。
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
            "卷 {} 当前状态为 {}，无法在其下新建旁门（仅 active 卷允许）",
            volume_id, status
        ))),
        "archived" => Err(CliError::volume_already_archived(format!(
            "卷 {} 已归档，无法在其下新建旁门",
            volume_id
        ))),
        other => Err(CliError::volume_already_sealed(format!(
            "卷 {} 当前状态为 {}，无法在其下新建旁门",
            volume_id, other
        ))),
    }
}

/// 创建旁门。
pub fn create(
    target: &Path,
    volume_id: i64,
    kind: &str,
    title: &str,
    summary: Option<&str>,
) -> Result<Sideplot, CliError> {
    let conn = open_existing_at(target)?;

    // 卷存在且 active。
    ensure_volume_active(&conn, volume_id)?;

    // 解析种类。
    let kind = sideplot_state_validator::validate_kind(kind)?;

    sideplot_repository::create(&conn, volume_id, kind, title, summary.unwrap_or(""))
}

/// 获取单个旁门详情。
pub fn get(target: &Path, sideplot_id: &str) -> Result<Sideplot, CliError> {
    let conn = open_existing_at(target)?;
    sideplot_repository::get(&conn, sideplot_id)
}

/// 列出卷内旁门（可选按种类与状态过滤）。
pub fn list(
    target: &Path,
    volume_id: i64,
    kind_filter: Option<&str>,
    status_filter: Option<&str>,
) -> Result<Vec<Sideplot>, CliError> {
    let conn = open_existing_at(target)?;

    // 卷存在性校验。
    let volume_exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM volumes WHERE id = ?1)",
            [volume_id],
            |row| row.get(0),
        )
        .map_err(|e| CliError::storage(format!("检查卷是否存在失败：{}", e)))?;
    if !volume_exists {
        return Err(CliError::volume_not_found(format!("卷不存在：{}", volume_id)));
    }

    let kind = if let Some(k) = kind_filter {
        Some(sideplot_state_validator::validate_kind(k)?)
    } else {
        None
    };
    let status = if let Some(s) = status_filter {
        Some(sideplot_state_validator::validate_status(s)?)
    } else {
        None
    };

    sideplot_repository::list(&conn, volume_id, kind, status)
}

/// 更新旁门的可变字段（部分更新：未提供的字段保留原值；kind 不可变）。
pub fn update(
    target: &Path,
    sideplot_id: &str,
    title: Option<&str>,
    summary: Option<&str>,
) -> Result<Sideplot, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_sideplot_volume_not_archived(&conn, sideplot_id)?;

    let current = sideplot_repository::get(&conn, sideplot_id)?;

    // 终态旁门冻结。
    sideplot_state_validator::validate_not_terminal(current.status)?;

    // 合并：未提供的字段保留原值。
    let new_title = title.unwrap_or(&current.title);
    let new_summary = summary.unwrap_or(&current.summary);

    sideplot_repository::update_fields(&conn, sideplot_id, new_title, new_summary)?;

    sideplot_repository::get(&conn, sideplot_id)
}

/// 推进旁门状态（open → planted → advanced → payoff|closed）。
pub fn status(target: &Path, sideplot_id: &str, to_status: &str) -> Result<Sideplot, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_sideplot_volume_not_archived(&conn, sideplot_id)?;

    let target_status = sideplot_state_validator::validate_status(to_status)?;
    let current = sideplot_repository::get(&conn, sideplot_id)?;

    sideplot_state_validator::validate_transition(current.status, target_status)?;

    sideplot_repository::transition(&conn, sideplot_id, target_status)?;

    sideplot_repository::get(&conn, sideplot_id)
}
