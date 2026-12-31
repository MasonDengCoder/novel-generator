// section_service 模块：小节业务逻辑。
//
// 职责（CLAUDE.md §6 / 不变量 12）：service 持有 DB-open，command 层仅传 `target: &Path`。

use crate::domain::Section;
use crate::errors::CliError;
use crate::repositories::section_repository;
use crate::storage::connection::open_existing_at;
use crate::validators::event_state_validator;
use std::path::Path;

/// 校验事件存在且其所属卷为 active（允许在其下新建小节）。
fn ensure_event_writable_for_section(conn: &rusqlite::Connection, event_id: &str) -> Result<(), CliError> {
    let volume_id: i64 = conn
        .query_row(
            "SELECT volume_id FROM events WHERE id = ?1",
            [event_id],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                CliError::event_not_found(format!("事件 '{}' 不存在", event_id))
            }
            _ => CliError::storage(format!("查询事件所属卷失败：{}", e)),
        })?;

    let status: String = conn
        .query_row(
            "SELECT status FROM volumes WHERE id = ?1",
            [volume_id],
            |row| row.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询卷状态失败：{}", e)))?;

    match status.as_str() {
        "active" => Ok(()),
        "sealing" | "sealed" => Err(CliError::volume_already_sealed(format!(
            "事件所属卷 {} 当前状态为 {}，无法在其下新建小节（仅 active 卷允许）",
            volume_id, status
        ))),
        "archived" => Err(CliError::volume_already_archived(format!(
            "事件所属卷 {} 已归档，无法在其下新建小节",
            volume_id
        ))),
        other => Err(CliError::volume_already_sealed(format!(
            "事件所属卷 {} 当前状态为 {}，无法在其下新建小节",
            volume_id, other
        ))),
    }
}

/// 创建小节。
#[allow(clippy::too_many_arguments)]
pub fn create(
    target: &Path,
    event_id: &str,
    title: &str,
    map: Option<&str>,
    phase: Option<&str>,
    time: Option<&str>,
    scene_intent: Option<&str>,
    mainplot_beat: Option<&str>,
) -> Result<Section, CliError> {
    let conn = open_existing_at(target)?;

    // 事件存在且可写。
    ensure_event_writable_for_section(&conn, event_id)?;

    // 可选主线节拍引用完整性。
    event_state_validator::validate_mainplot_node(&conn, mainplot_beat)?;

    section_repository::create(&conn, event_id, title, map, phase, time, scene_intent, mainplot_beat)
}

/// 获取单个小节详情。
pub fn get(target: &Path, section_id: &str) -> Result<Section, CliError> {
    let conn = open_existing_at(target)?;
    section_repository::get(&conn, section_id)
}

/// 列出小节（全部或按事件过滤）。
pub fn list(target: &Path, event_id: Option<&str>) -> Result<Vec<Section>, CliError> {
    let conn = open_existing_at(target)?;

    // 若指定事件，校验事件存在。
    if let Some(eid) = event_id {
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM events WHERE id = ?1)",
                [eid],
                |row| row.get(0),
            )
            .map_err(|e| CliError::storage(format!("检查事件是否存在失败：{}", e)))?;
        if !exists {
            return Err(CliError::event_not_found(format!("事件 '{}' 不存在", eid)));
        }
    }

    section_repository::list(&conn, event_id)
}
