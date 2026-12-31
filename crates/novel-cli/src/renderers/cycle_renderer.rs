// cycle_renderer 模块：创作周期输出渲染。

use crate::domain::CreationCycle;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use crate::validators::cycle_validator::CycleGateResult;
use schemars::JsonSchema;
use serde::Serialize;

/// 创作周期状态 JSON 输出结构（`cycle status` / `cycle advance` 共用）。
#[derive(Debug, Serialize, JsonSchema)]
pub struct CycleStatusJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub phase: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 终检单项检查结果 JSON 结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct CycleCheckJson {
    #[serde(rename = "checkType")]
    pub check_type: String,
    pub passed: bool,
    pub message: String,
    pub details: Vec<String>,
}

/// 终检 JSON 输出结构（`cycle final-check`）。
#[derive(Debug, Serialize, JsonSchema)]
pub struct CycleFinalCheckJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub phase: String,
    pub passed: bool,
    pub checks: Vec<CycleCheckJson>,
}

fn to_status_json(cycle: &CreationCycle) -> CycleStatusJson {
    CycleStatusJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        phase: cycle.phase.as_str().to_string(),
        updated_at: cycle.updated_at.clone(),
    }
}

fn to_check_json(check: &CycleGateResult) -> CycleCheckJson {
    CycleCheckJson {
        check_type: check.check_type.clone(),
        passed: check.passed,
        message: check.message.clone(),
        details: check.details.clone(),
    }
}

/// 渲染创作周期状态（人读）。
pub fn render_cycle_status(cycle: &CreationCycle) {
    println!(
        "创作周期：{}（{}）",
        cycle.phase.label(),
        cycle.phase.as_str()
    );
}

/// 渲染创作周期状态（JSON）。
pub fn render_cycle_status_json(cycle: &CreationCycle) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&to_status_json(cycle))?);
    Ok(())
}

/// 渲染阶段推进成功（人读）。
pub fn render_advance_success(from: &CreationCycle, to: &CreationCycle) {
    println!(
        "创作周期已推进：{}（{}）→ {}（{}）",
        from.phase.label(),
        from.phase.as_str(),
        to.phase.label(),
        to.phase.as_str()
    );
}

/// 渲染终检结果（人读）。
pub fn render_final_check(phase: &crate::domain::CyclePhase, checks: &[CycleGateResult]) {
    println!("终检（阶段：{}）", phase.label());
    for check in checks {
        let mark = if check.passed { "✓" } else { "✗" };
        println!("  {} {}", mark, check.check_type);
        if !check.passed {
            println!("    {}", check.message);
            for detail in &check.details {
                println!("      - {}", detail);
            }
        }
    }
    let all_passed = checks.iter().all(|c| c.passed);
    if all_passed {
        println!("终检结果：PASS");
    } else {
        println!("终检结果：FAIL");
    }
}

/// 渲染终检结果（JSON）。
pub fn render_final_check_json(
    phase: &crate::domain::CyclePhase,
    checks: &[CycleGateResult],
) -> Result<(), serde_json::Error> {
    let all_passed = checks.iter().all(|c| c.passed);
    let json = CycleFinalCheckJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        phase: phase.as_str().to_string(),
        passed: all_passed,
        checks: checks.iter().map(to_check_json).collect(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
