// event_state_validator 模块：事件状态机与引用完整性校验。

use crate::domain::EventStatus;
use crate::errors::CliError;
use rusqlite::Connection;

/// 解析事件目标状态；非法值返回 usage（退出码 2）。
pub fn validate_status(value: &str) -> Result<EventStatus, CliError> {
    EventStatus::from_str(value).ok_or_else(|| {
        CliError::usage(format!(
            "事件状态无效：{}，必须为 planned、active、resolved、deferred、converted 或 failed",
            value
        ))
    })
}

/// 校验事件状态转换（planned → active → 终态；也允许 planned 直接收束到终态）。
pub fn validate_transition(
    current: EventStatus,
    target: EventStatus,
) -> Result<(), CliError> {
    if !current.can_transition_to(target) {
        return Err(CliError::invalid_state_transition(format!(
            "无法从状态 {} 转换到 {}；事件只能 planned → active → resolved/deferred/converted/failed（或 planned 直接收束到终态）",
            current.as_str(),
            target.as_str()
        )));
    }
    Ok(())
}

/// 校验事件未处于终态：终态事件冻结，不可更新或再次转换。
pub fn validate_not_terminal(status: EventStatus) -> Result<(), CliError> {
    if status.is_terminal() {
        return Err(CliError::invalid_state_transition(
            "事件已处于终态，不可再更新或推进状态".to_string(),
        ));
    }
    Ok(())
}

/// 校验 follow_up 与目标状态的配合：
/// - 目标为 deferred/converted 时，必须提供 follow_up（否则 event_follow_up_required，退出码 3）；
/// - 目标非 deferred/converted 时，不允许提供 follow_up（否则 usage，退出码 2）。
pub fn validate_follow_up(
    target: EventStatus,
    follow_up: Option<&str>,
) -> Result<(), CliError> {
    match target {
        EventStatus::Deferred | EventStatus::Converted => {
            let empty = follow_up.map(|s| s.trim().is_empty()).unwrap_or(true);
            if empty {
                return Err(CliError::event_follow_up_required(format!(
                    "事件收束为 {} 时必须绑定后续去向（--follow-up）",
                    target.as_str()
                )));
            }
            Ok(())
        }
        _ => {
            if follow_up.is_some() {
                return Err(CliError::usage(
                    "--follow-up 仅在 --to deferred/converted 时允许提供".to_string(),
                ));
            }
            Ok(())
        }
    }
}

/// 校验主线节点引用完整性：mainplot_node_id 非 None 时须存在于 mainplot_nodes。
pub fn validate_mainplot_node(
    conn: &Connection,
    node_id: Option<&str>,
) -> Result<(), CliError> {
    if let Some(nid) = node_id {
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM mainplot_nodes WHERE id = ?1)",
                [nid],
                |row| row.get(0),
            )
            .map_err(|e| CliError::storage(format!("检查主线节点是否存在失败：{}", e)))?;
        if !exists {
            return Err(CliError::mainplot_node_not_found(format!(
                "主线节点 '{}' 不存在",
                nid
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_status_valid_and_invalid() {
        assert!(validate_status("planned").is_ok());
        assert!(validate_status("active").is_ok());
        assert!(validate_status("resolved").is_ok());
        assert!(validate_status("deferred").is_ok());
        assert!(validate_status("converted").is_ok());
        assert!(validate_status("failed").is_ok());
        assert!(validate_status("bogus").is_err());
    }

    #[test]
    fn test_validate_transition_valid() {
        assert!(validate_transition(EventStatus::Planned, EventStatus::Active).is_ok());
        assert!(validate_transition(EventStatus::Planned, EventStatus::Resolved).is_ok());
        assert!(validate_transition(EventStatus::Active, EventStatus::Deferred).is_ok());
        assert!(validate_transition(EventStatus::Active, EventStatus::Failed).is_ok());
    }

    #[test]
    fn test_validate_transition_invalid() {
        // 终态不可再转换。
        assert!(validate_transition(EventStatus::Resolved, EventStatus::Active).is_err());
        // active 不可回退到 planned。
        assert!(validate_transition(EventStatus::Active, EventStatus::Planned).is_err());
        // 相同状态不可转换。
        assert!(validate_transition(EventStatus::Active, EventStatus::Active).is_err());
    }

    #[test]
    fn test_validate_not_terminal() {
        assert!(validate_not_terminal(EventStatus::Planned).is_ok());
        assert!(validate_not_terminal(EventStatus::Active).is_ok());
        assert!(validate_not_terminal(EventStatus::Resolved).is_err());
        assert!(validate_not_terminal(EventStatus::Failed).is_err());
    }

    #[test]
    fn test_validate_follow_up() {
        assert!(validate_follow_up(EventStatus::Deferred, Some("绑定涌现 em-1-1")).is_ok());
        assert!(validate_follow_up(EventStatus::Converted, Some("转为支线")).is_ok());
        assert!(validate_follow_up(EventStatus::Resolved, None).is_ok());
        assert!(validate_follow_up(EventStatus::Failed, None).is_ok());
        // deferred 缺 follow-up → err。
        assert!(validate_follow_up(EventStatus::Deferred, None).is_err());
        assert!(validate_follow_up(EventStatus::Deferred, Some("   ")).is_err());
        // 非 deferred/converted 提供 follow-up → err。
        assert!(validate_follow_up(EventStatus::Resolved, Some("x")).is_err());
    }
}
