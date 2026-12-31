// sideplot_state_validator 模块：旁门状态机、种类与引用完整性校验。

use crate::domain::{SideplotKind, SideplotStatus};
use crate::errors::CliError;
use rusqlite::{Connection, OptionalExtension};

/// 解析旁门种类；非法值返回 usage（退出码 2）。
pub fn validate_kind(value: &str) -> Result<SideplotKind, CliError> {
    SideplotKind::from_str(value).ok_or_else(|| {
        CliError::usage(format!(
            "旁门种类无效：{}，必须为 subplot、foreshadowing、payoff 或 promise",
            value
        ))
    })
}

/// 解析旁门状态；非法值返回 usage（退出码 2）。
pub fn validate_status(value: &str) -> Result<SideplotStatus, CliError> {
    SideplotStatus::from_str(value).ok_or_else(|| {
        CliError::usage(format!(
            "旁门状态无效：{}，必须为 open、planted、advanced、payoff 或 closed",
            value
        ))
    })
}

/// 校验旁门状态转换（open → planted → advanced → payoff|closed；终态不可再转换）。
pub fn validate_transition(
    current: SideplotStatus,
    target: SideplotStatus,
) -> Result<(), CliError> {
    if !current.can_transition_to(target) {
        return Err(CliError::invalid_state_transition(format!(
            "无法从状态 {} 转换到 {}；旁门只能 open → planted → advanced → payoff|closed",
            current.as_str(),
            target.as_str()
        )));
    }
    Ok(())
}

/// 校验旁门未处于终态：终态旁门冻结，不可更新或再次推进。
pub fn validate_not_terminal(status: SideplotStatus) -> Result<(), CliError> {
    if status.is_terminal() {
        return Err(CliError::invalid_state_transition(
            "旁门已处于终态（payoff/closed），不可再更新或推进状态".to_string(),
        ));
    }
    Ok(())
}

/// 校验旁门引用完整性：sideplot_id 非 None 时须存在且属于指定卷。
///
/// 用于 `event create/update --related-sideplot <id>` 的事件→旁门绑定：引用旁门
/// 不存在或不属于事件所属卷时返回 `sideplot_not_found`（退出码 6）。
pub fn validate_sideplot_reference(
    conn: &Connection,
    volume_id: i64,
    sideplot_id: Option<&str>,
) -> Result<(), CliError> {
    if let Some(sid) = sideplot_id {
        let belongs: Option<i64> = conn
            .query_row(
                "SELECT volume_id FROM sideplots WHERE id = ?1",
                [sid],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| CliError::storage(format!("检查旁门引用失败：{}", e)))?;

        match belongs {
            None => {
                return Err(CliError::sideplot_not_found(format!(
                    "旁门 '{}' 不存在",
                    sid
                )));
            }
            Some(vid) if vid != volume_id => {
                return Err(CliError::sideplot_not_found(format!(
                    "旁门 '{}' 不属于卷 {}（属于卷 {}）",
                    sid, volume_id, vid
                )));
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_kind_valid_and_invalid() {
        assert!(validate_kind("subplot").is_ok());
        assert!(validate_kind("foreshadowing").is_ok());
        assert!(validate_kind("payoff").is_ok());
        assert!(validate_kind("promise").is_ok());
        assert!(validate_kind("bogus").is_err());
    }

    #[test]
    fn test_validate_status_valid_and_invalid() {
        assert!(validate_status("open").is_ok());
        assert!(validate_status("planted").is_ok());
        assert!(validate_status("advanced").is_ok());
        assert!(validate_status("payoff").is_ok());
        assert!(validate_status("closed").is_ok());
        assert!(validate_status("bogus").is_err());
    }

    #[test]
    fn test_validate_transition_valid() {
        assert!(validate_transition(SideplotStatus::Open, SideplotStatus::Planted).is_ok());
        assert!(validate_transition(SideplotStatus::Planted, SideplotStatus::Advanced).is_ok());
        assert!(validate_transition(SideplotStatus::Advanced, SideplotStatus::Payoff).is_ok());
        assert!(validate_transition(SideplotStatus::Advanced, SideplotStatus::Closed).is_ok());
        // 允许跳过中间态直接收束。
        assert!(validate_transition(SideplotStatus::Open, SideplotStatus::Closed).is_ok());
        assert!(validate_transition(SideplotStatus::Planted, SideplotStatus::Payoff).is_ok());
    }

    #[test]
    fn test_validate_transition_invalid() {
        // 终态不可再转换。
        assert!(validate_transition(SideplotStatus::Payoff, SideplotStatus::Closed).is_err());
        assert!(validate_transition(SideplotStatus::Closed, SideplotStatus::Open).is_err());
        // 不可回退。
        assert!(validate_transition(SideplotStatus::Advanced, SideplotStatus::Planted).is_err());
        // 相同状态不可转换。
        assert!(validate_transition(SideplotStatus::Open, SideplotStatus::Open).is_err());
    }

    #[test]
    fn test_validate_not_terminal() {
        assert!(validate_not_terminal(SideplotStatus::Open).is_ok());
        assert!(validate_not_terminal(SideplotStatus::Planted).is_ok());
        assert!(validate_not_terminal(SideplotStatus::Advanced).is_ok());
        assert!(validate_not_terminal(SideplotStatus::Payoff).is_err());
        assert!(validate_not_terminal(SideplotStatus::Closed).is_err());
    }
}
