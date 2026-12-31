// event_service 模块：事件生命周期管理业务逻辑。
//
// 职责（CLAUDE.md §6 / 不变量 12）：service 持有 DB-open，command 层仅传 `target: &Path`。
// 公开函数接收 `target: &Path`，内部首行 `open_existing_at(target)?`，再把 `&Connection` 传给 repository / validator / guard。

use crate::domain::Event;
use crate::errors::CliError;
use crate::repositories::event_repository;
use crate::storage::connection::open_existing_at;
use crate::validators::event_state_validator;
use crate::validators::guards::volume_freeze_guard;
use crate::validators::sideplot_state_validator;
use std::path::Path;

/// 校验卷存在且为 active（sealing/sealed/archived 拒绝在其下新建事件）。
fn ensure_volume_active_for_create(conn: &rusqlite::Connection, volume_id: i64) -> Result<(), CliError> {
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
            "卷 {} 当前状态为 {}，无法在其下新建事件（仅 active 卷允许）",
            volume_id, status
        ))),
        "archived" => Err(CliError::volume_already_archived(format!(
            "卷 {} 已归档，无法在其下新建事件",
            volume_id
        ))),
        other => Err(CliError::volume_already_sealed(format!(
            "卷 {} 当前状态为 {}，无法在其下新建事件",
            volume_id, other
        ))),
    }
}

/// 创建事件。
#[allow(clippy::too_many_arguments)]
pub fn create(
    target: &Path,
    volume_id: i64,
    title: &str,
    cause: Option<&str>,
    expected_outcome: Option<&str>,
    mainplot_node_id: Option<&str>,
    is_mainplot_critical: bool,
    related_sideplot: Option<&str>,
) -> Result<Event, CliError> {
    let conn = open_existing_at(target)?;

    // 卷存在且 active。
    ensure_volume_active_for_create(&conn, volume_id)?;

    // 主线绑定引用完整性。
    event_state_validator::validate_mainplot_node(&conn, mainplot_node_id)?;

    // 旁门引用完整性：related_sideplot 须存在且属于本卷。
    sideplot_state_validator::validate_sideplot_reference(&conn, volume_id, related_sideplot)?;

    event_repository::create(
        &conn,
        volume_id,
        title,
        cause,
        expected_outcome,
        mainplot_node_id,
        is_mainplot_critical,
        related_sideplot,
    )
}

/// 获取单个事件详情。
pub fn get(target: &Path, event_id: &str) -> Result<Event, CliError> {
    let conn = open_existing_at(target)?;
    event_repository::get(&conn, event_id)
}

/// 列出卷内事件（支持状态过滤）。
pub fn list(
    target: &Path,
    volume_id: i64,
    status_filter: Option<&str>,
) -> Result<Vec<Event>, CliError> {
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

    let status_enum = if let Some(status) = status_filter {
        Some(event_state_validator::validate_status(status)?)
    } else {
        None
    };

    event_repository::list(&conn, volume_id, status_enum)
}

/// 更新事件的可变字段（部分更新：未提供的字段保留原值）。
#[allow(clippy::too_many_arguments)]
pub fn update(
    target: &Path,
    event_id: &str,
    title: Option<&str>,
    cause: Option<&str>,
    expected_outcome: Option<&str>,
    mainplot_node_id: Option<&str>,
    is_mainplot_critical: Option<bool>,
    related_sideplot: Option<&str>,
) -> Result<Event, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_event_volume_not_archived(&conn, event_id)?;

    // 终态事件冻结。
    let current = event_repository::get(&conn, event_id)?;
    event_state_validator::validate_not_terminal(current.status)?;

    // 主线绑定引用完整性（仅当提供新值时校验）。
    event_state_validator::validate_mainplot_node(&conn, mainplot_node_id)?;

    // 旁门引用完整性（仅当提供新值时校验；须属于事件所属卷）。
    sideplot_state_validator::validate_sideplot_reference(&conn, current.volume_id, related_sideplot)?;

    // 合并：未提供的字段保留原值。
    let new_title = title.unwrap_or(&current.title);
    let new_cause = cause.or(current.cause.as_deref());
    let new_expected_outcome = expected_outcome.or(current.expected_outcome.as_deref());
    let new_mainplot_node = mainplot_node_id.or(current.mainplot_node_id.as_deref());
    let new_critical = is_mainplot_critical.unwrap_or(current.is_mainplot_critical);
    let new_sideplot = related_sideplot.or(current.related_sideplot.as_deref());

    event_repository::update_fields(
        &conn,
        event_id,
        new_title,
        new_cause,
        new_expected_outcome,
        new_mainplot_node,
        new_critical,
        new_sideplot,
    )?;

    event_repository::get(&conn, event_id)
}

/// 推进事件状态（planned → active → 终态）。
pub fn status(
    target: &Path,
    event_id: &str,
    to_status: &str,
    follow_up: Option<&str>,
) -> Result<Event, CliError> {
    let conn = open_existing_at(target)?;

    // 归档冻结门禁。
    volume_freeze_guard::ensure_event_volume_not_archived(&conn, event_id)?;

    // 解析目标状态。
    let target_status = event_state_validator::validate_status(to_status)?;

    let current = event_repository::get(&conn, event_id)?;

    // 状态转换校验（终态事件不可再转换，由 can_transition_to 兜底）。
    event_state_validator::validate_transition(current.status, target_status)?;

    // follow_up 与目标状态配合校验。
    event_state_validator::validate_follow_up(target_status, follow_up)?;

    event_repository::transition(&conn, event_id, target_status, follow_up)?;

    event_repository::get(&conn, event_id)
}
