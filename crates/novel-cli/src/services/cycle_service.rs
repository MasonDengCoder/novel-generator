// cycle_service 模块：创作周期（世界级生命周期）业务逻辑。
//
// 职责（CLAUDE.md §6 / 不变量 12）：service 持有 DB-open，command 层仅传 `target: &Path`。
// 公开函数接收 `target: &Path`，内部首行 `open_existing_at(target)?`，再把 `&Connection`
// 传给 repository / validator。

use crate::domain::{CreationCycle, CyclePhase};
use crate::errors::CliError;
use crate::repositories::cycle_repository;
use crate::storage::connection::open_existing_at;
use crate::validators::cycle_validator;
use crate::validators::cycle_validator::CycleGateResult;
use std::path::Path;

/// 读取当前创作周期。
pub fn status(target: &Path) -> Result<CreationCycle, CliError> {
    let conn = open_existing_at(target)?;
    cycle_repository::get(&conn)
}

/// 推进创作周期到下一阶段（严格单步 + 门禁）。
///
/// 门禁失败返回 `cycle_gate_blocked`（退出码 3），不修改状态；门禁通过则更新阶段并返回。
pub fn advance(target: &Path, to_phase: &str) -> Result<CreationCycle, CliError> {
    let conn = open_existing_at(target)?;

    let target_phase = cycle_validator::validate_phase(to_phase)?;
    let current = cycle_repository::get(&conn)?;

    cycle_validator::validate_advance(current.phase, target_phase)?;

    // 执行该转换的门禁。
    let checks = cycle_validator::check_advance_gate(&conn, current.phase, target_phase)?;
    ensure_all_passed(&checks, "创作周期阶段推进前置条件未满足")?;

    cycle_repository::update_phase(&conn, target_phase)?;
    cycle_repository::get(&conn)
}

/// 执行封典终检（仅封典阶段可用）。
///
/// 非封典阶段返回 `final_check_not_in_phase`（退出码 3）。终检结果不修改状态，
/// 由调用方根据 `passed` 决定是否继续推进 `finalization → complete`。
pub fn final_check(target: &Path) -> Result<(CyclePhase, Vec<CycleGateResult>), CliError> {
    let conn = open_existing_at(target)?;

    let current = cycle_repository::get(&conn)?;
    if current.phase != CyclePhase::Finalization {
        return Err(CliError::final_check_not_in_phase(format!(
            "终检仅可在封典（finalization）阶段执行，当前阶段为 {}（{}）。",
            current.phase.as_str(),
            current.phase.label()
        )));
    }

    let checks = cycle_validator::check_final(&conn)?;
    Ok((current.phase, checks))
}

/// 汇总门禁检查结果；存在未通过项时返回 `cycle_gate_blocked`（退出码 3）。
fn ensure_all_passed(checks: &[CycleGateResult], prefix: &str) -> Result<(), CliError> {
    if checks.iter().all(|c| c.passed) {
        return Ok(());
    }

    let failed: Vec<String> = checks
        .iter()
        .filter(|c| !c.passed)
        .flat_map(|c| {
            let mut lines = vec![format!("【{}】{}", c.check_type, c.message)];
            lines.extend(c.details.iter().map(|d| format!("  - {}", d)));
            lines
        })
        .collect();

    Err(CliError::cycle_gate_blocked(format!(
        "{}：\n{}",
        prefix,
        failed.join("\n")
    )))
}
