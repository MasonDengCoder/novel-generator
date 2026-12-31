// character_state_validator 模块：角色活跃状态机与快照来源校验。

use crate::domain::{CharacterActiveStatus, SnapshotKind};
use crate::errors::CliError;

/// 解析角色活跃状态；非法值返回 usage（退出码 2）。
pub fn validate_active_status(value: &str) -> Result<CharacterActiveStatus, CliError> {
    CharacterActiveStatus::from_str(value).ok_or_else(|| {
        CliError::usage(format!(
            "角色活跃状态无效：{}，必须为 active 或 dormant",
            value
        ))
    })
}

/// 校验角色活跃状态转换（active ↔ dormant，禁止原地转换）。
pub fn validate_transition(
    current: CharacterActiveStatus,
    target: CharacterActiveStatus,
) -> Result<(), CliError> {
    if !current.can_transition_to(target) {
        return Err(CliError::invalid_state_transition(format!(
            "无法从状态 {} 转换到 {}；角色活跃状态只能 active ↔ dormant 双向转换",
            current.as_str(),
            target.as_str()
        )));
    }
    Ok(())
}

/// 解析快照来源标记；非法值返回 usage（退出码 2）。
pub fn validate_snapshot_kind(value: &str) -> Result<SnapshotKind, CliError> {
    SnapshotKind::from_str(value).ok_or_else(|| {
        CliError::usage(format!(
            "快照来源标记无效：{}，必须为 derived 或 inferred",
            value
        ))
    })
}

/// 校验重激活快照仅对 dormant 角色有意义（active 角色拒绝 --reactivation）。
pub fn validate_reactivation_allowed(
    current: CharacterActiveStatus,
) -> Result<(), CliError> {
    if current != CharacterActiveStatus::Dormant {
        return Err(CliError::invalid_state_transition(format!(
            "角色当前状态为 {}，重激活快照仅对 dormant 角色有意义",
            current.as_str()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_active_status_valid_and_invalid() {
        assert!(validate_active_status("active").is_ok());
        assert!(validate_active_status("dormant").is_ok());
        assert!(validate_active_status("bogus").is_err());
    }

    #[test]
    fn test_validate_transition_valid() {
        assert!(validate_transition(CharacterActiveStatus::Active, CharacterActiveStatus::Dormant).is_ok());
        assert!(validate_transition(CharacterActiveStatus::Dormant, CharacterActiveStatus::Active).is_ok());
    }

    #[test]
    fn test_validate_transition_invalid() {
        assert!(validate_transition(CharacterActiveStatus::Active, CharacterActiveStatus::Active).is_err());
        assert!(validate_transition(CharacterActiveStatus::Dormant, CharacterActiveStatus::Dormant).is_err());
    }

    #[test]
    fn test_validate_snapshot_kind() {
        assert!(validate_snapshot_kind("derived").is_ok());
        assert!(validate_snapshot_kind("inferred").is_ok());
        assert!(validate_snapshot_kind("bogus").is_err());
    }

    #[test]
    fn test_validate_reactivation_allowed() {
        assert!(validate_reactivation_allowed(CharacterActiveStatus::Dormant).is_ok());
        assert!(validate_reactivation_allowed(CharacterActiveStatus::Active).is_err());
    }
}
