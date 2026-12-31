// cycle_validator 模块：创作周期阶段推进门禁与终检。
//
// 阶段推进（docs/设计亮点-状态机与门禁体系.md §5）：
// - 开天→编织：设定已登记 + 最小强制限定规则集已登记。
// - 编织→运行：主线已生成 + 分卷已生成 + 章节占位已生成。
// - 运行→封典：所有卷已归档。
// - 封典→完成：终检返回 PASS（4 项全量检查）。
//
// 终检（`novel cycle final-check`）仅封典阶段可用，4 项：
// 1. 所有卷已归档
// 2. 所有涌现已归档
// 3. 所有旁门已收束
// 4. 所有必达卷目标已达成

use crate::domain::CyclePhase;
use crate::errors::CliError;
use rusqlite::Connection;

/// 周期门禁检查结果详情。
#[derive(Debug, Clone)]
pub struct CycleGateResult {
    pub check_type: String,
    pub passed: bool,
    pub message: String,
    pub details: Vec<String>,
}

/// 解析目标阶段；非法值返回 usage（退出码 2）。
pub fn validate_phase(value: &str) -> Result<CyclePhase, CliError> {
    CyclePhase::from_str(value).ok_or_else(|| {
        CliError::usage(format!(
            "非法创作周期阶段 '{}'。合法值：genesis、weaving、operation、finalization、complete。",
            value
        ))
    })
}

/// 校验阶段推进合法性：目标必须是当前阶段的下一阶段（严格单步，不可跳步/回退/同阶段）。
pub fn validate_advance(current: CyclePhase, target: CyclePhase) -> Result<(), CliError> {
    if current.is_terminal() {
        return Err(CliError::invalid_state_transition(format!(
            "创作周期已处于终态 {}（{}），无法继续推进。",
            current.as_str(),
            current.label()
        )));
    }
    match current.next() {
        Some(next) if next == target => Ok(()),
        Some(next) => Err(CliError::invalid_state_transition(format!(
            "创作周期只能从 {}（{}）推进到 {}（{}），不能推进到 {}。",
            current.as_str(),
            current.label(),
            next.as_str(),
            next.label(),
            target.as_str()
        ))),
        None => Err(CliError::invalid_state_transition(format!(
            "创作周期已处于终态 {}（{}），无法继续推进。",
            current.as_str(),
            current.label()
        ))),
    }
}

/// 执行阶段推进门禁，返回该转换的全部检查结果（不修改状态）。
pub fn check_advance_gate(
    conn: &Connection,
    current: CyclePhase,
    target: CyclePhase,
) -> Result<Vec<CycleGateResult>, CliError> {
    match (current, target) {
        (CyclePhase::Genesis, CyclePhase::Weaving) => check_genesis_complete(conn),
        (CyclePhase::Weaving, CyclePhase::Operation) => check_weaving_complete(conn),
        (CyclePhase::Operation, CyclePhase::Finalization) => check_all_volumes_archived(conn),
        (CyclePhase::Finalization, CyclePhase::Complete) => check_final(conn),
        _ => Ok(vec![]),
    }
}

/// 执行封典终检（4 项全量检查）。
pub fn check_final(conn: &Connection) -> Result<Vec<CycleGateResult>, CliError> {
    let mut results = Vec::new();

    let volumes = check_all_volumes_archived(conn)?;
    results.extend(volumes);

    results.push(check_emergences_archived(conn)?);
    results.push(check_sideplots_terminal_global(conn)?);
    results.push(check_mandatory_goals_achieved_global(conn)?);

    Ok(results)
}

/// 开天→编织门禁：设定与最小强制限定规则集已登记。
fn check_genesis_complete(conn: &Connection) -> Result<Vec<CycleGateResult>, CliError> {
    let settings = count_rows(conn, "settings")?;
    let constraints = count_rows(conn, "constraints")?;

    let mut results = Vec::new();
    results.push(count_check(
        "设定已登记",
        settings,
        "简介、四极设定文档已登记（`novel setting set`）",
    ));
    results.push(count_check(
        "最小强制限定规则集已登记",
        constraints,
        "最小强制限定规则集已登记（`novel constraint`）",
    ));
    Ok(results)
}

/// 编织→运行门禁：主线、分卷、章节占位已生成。
fn check_weaving_complete(conn: &Connection) -> Result<Vec<CycleGateResult>, CliError> {
    let mainplot = count_rows(conn, "mainplot_nodes")?;
    let volumes = count_rows(conn, "volumes")?;
    let chapters = count_rows(conn, "chapters")?;

    let mut results = Vec::new();
    results.push(count_check(
        "主线已生成",
        mainplot,
        "主线节点已生成（`novel mainplot node create`）",
    ));
    results.push(count_check(
        "分卷已生成",
        volumes,
        "分卷已生成（`novel volume create`）",
    ));
    results.push(count_check(
        "章节占位已生成",
        chapters,
        "章节占位已生成（`novel chapter create`）",
    ));
    Ok(results)
}

/// 运行→封典门禁（兼终检第 1 项）：所有卷已归档。
fn check_all_volumes_archived(conn: &Connection) -> Result<Vec<CycleGateResult>, CliError> {
    let volumes: Vec<(i64, String)> = {
        let mut stmt = conn
            .prepare("SELECT id, status FROM volumes ORDER BY id ASC")
            .map_err(|e| CliError::storage(format!("查询卷状态失败：{}", e)))?;
        let rows = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(|e| CliError::storage(format!("查询卷状态失败：{}", e)))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| CliError::storage(format!("解析卷状态失败：{}", e)))?
    };

    if volumes.is_empty() {
        return Ok(vec![CycleGateResult {
            check_type: "所有卷已归档".to_string(),
            passed: false,
            message: "无卷（须先创建并归档至少一卷）".to_string(),
            details: vec![],
        }]);
    }

    let mut not_archived = Vec::new();
    for (id, status) in &volumes {
        if status != "archived" {
            not_archived.push(format!("卷 {} 状态为 {}", id, status));
        }
    }

    if not_archived.is_empty() {
        Ok(vec![CycleGateResult {
            check_type: "所有卷已归档".to_string(),
            passed: true,
            message: format!("所有 {} 个卷已归档", volumes.len()),
            details: vec![],
        }])
    } else {
        Ok(vec![CycleGateResult {
            check_type: "所有卷已归档".to_string(),
            passed: false,
            message: format!("{} 个卷未归档", not_archived.len()),
            details: not_archived,
        }])
    }
}

/// 终检第 2 项：所有涌现已归档（全库，状态须 archived）。
fn check_emergences_archived(conn: &Connection) -> Result<CycleGateResult, CliError> {
    let mut stmt = conn
        .prepare("SELECT id, status FROM emergences")
        .map_err(|e| CliError::storage(format!("查询涌现状态失败：{}", e)))?;
    let emergences: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|e| CliError::storage(format!("查询涌现状态失败：{}", e)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| CliError::storage(format!("解析涌现状态失败：{}", e)))?;

    if emergences.is_empty() {
        return Ok(CycleGateResult {
            check_type: "所有涌现已归档".to_string(),
            passed: true,
            message: "无涌现记录".to_string(),
            details: vec![],
        });
    }

    let mut not_archived = Vec::new();
    for (id, status) in &emergences {
        if status != "archived" {
            not_archived.push(format!("涌现 {} 状态为 {}", id, status));
        }
    }

    if not_archived.is_empty() {
        Ok(CycleGateResult {
            check_type: "所有涌现已归档".to_string(),
            passed: true,
            message: format!("所有 {} 个涌现已归档", emergences.len()),
            details: vec![],
        })
    } else {
        Ok(CycleGateResult {
            check_type: "所有涌现已归档".to_string(),
            passed: false,
            message: format!("{} 个涌现未归档（须 `novel emergence archive <id>`）", not_archived.len()),
            details: not_archived,
        })
    }
}

/// 终检第 3 项：所有旁门已收束（全库，状态须 payoff/closed）。
fn check_sideplots_terminal_global(conn: &Connection) -> Result<CycleGateResult, CliError> {
    let mut stmt = conn
        .prepare("SELECT id, status FROM sideplots")
        .map_err(|e| CliError::storage(format!("查询旁门状态失败：{}", e)))?;
    let sideplots: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|e| CliError::storage(format!("查询旁门状态失败：{}", e)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| CliError::storage(format!("解析旁门状态失败：{}", e)))?;

    if sideplots.is_empty() {
        return Ok(CycleGateResult {
            check_type: "所有旁门已收束".to_string(),
            passed: true,
            message: "无旁门记录".to_string(),
            details: vec![],
        });
    }

    let mut not_terminal = Vec::new();
    for (id, status) in &sideplots {
        if status != "payoff" && status != "closed" {
            not_terminal.push(format!("旁门 {} 状态为 {}", id, status));
        }
    }

    if not_terminal.is_empty() {
        Ok(CycleGateResult {
            check_type: "所有旁门已收束".to_string(),
            passed: true,
            message: format!("所有 {} 个旁门已收束", sideplots.len()),
            details: vec![],
        })
    } else {
        Ok(CycleGateResult {
            check_type: "所有旁门已收束".to_string(),
            passed: false,
            message: format!("{} 个旁门未收束（须 `novel sideplot status <id> --to payoff|closed`）", not_terminal.len()),
            details: not_terminal,
        })
    }
}

/// 终检第 4 项：所有必达卷目标已达成（全库，必达目标对应主线节点须 achieved=1）。
fn check_mandatory_goals_achieved_global(conn: &Connection) -> Result<CycleGateResult, CliError> {
    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.mainplot_node_id, g.volume_id FROM volume_goals g \
             JOIN mainplot_nodes m ON m.id = g.mainplot_node_id \
             WHERE g.is_mandatory = 1 AND m.achieved != 1 \
             ORDER BY g.id ASC",
        )
        .map_err(|e| CliError::storage(format!("查询必达卷目标状态失败：{}", e)))?;
    let unachieved: Vec<(i64, String, i64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|e| CliError::storage(format!("查询必达卷目标状态失败：{}", e)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| CliError::storage(format!("解析必达卷目标状态失败：{}", e)))?;

    if unachieved.is_empty() {
        Ok(CycleGateResult {
            check_type: "所有必达卷目标已达成".to_string(),
            passed: true,
            message: "所有必达卷目标已达成".to_string(),
            details: vec![],
        })
    } else {
        let details = unachieved
            .iter()
            .map(|(goal_id, node_id, volume_id)| {
                format!("必达目标 {}（主线节点 {}，卷 {}）未达成", goal_id, node_id, volume_id)
            })
            .collect();
        Ok(CycleGateResult {
            check_type: "所有必达卷目标已达成".to_string(),
            passed: false,
            message: format!("{} 个必达卷目标未达成", unachieved.len()),
            details,
        })
    }
}

/// 通用表行数统计。
fn count_rows(conn: &Connection, table: &str) -> Result<i64, CliError> {
    let sql = format!("SELECT COUNT(*) FROM {table}");
    conn.query_row(&sql, [], |row| row.get(0))
        .map_err(|e| CliError::storage(format!("读取 {table} 计数失败：{}", e)))
}

/// 依据行数生成通过/阻断结果。
fn count_check(check_type: &str, count: i64, hint: &str) -> CycleGateResult {
    if count > 0 {
        CycleGateResult {
            check_type: check_type.to_string(),
            passed: true,
            message: format!("已登记（{} 条）", count),
            details: vec![],
        }
    } else {
        CycleGateResult {
            check_type: check_type.to_string(),
            passed: false,
            message: hint.to_string(),
            details: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::connection::run_migrations;
    use tempfile::tempdir;

    fn setup() -> (Connection, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        run_migrations(&conn, "2026-06-30T00:00:00Z").unwrap();
        (conn, dir)
    }

    #[test]
    fn validate_phase_accepts_known_and_rejects_unknown() {
        assert_eq!(validate_phase("genesis").unwrap(), CyclePhase::Genesis);
        assert_eq!(validate_phase("complete").unwrap(), CyclePhase::Complete);
        assert!(validate_phase("nonsense").is_err());
    }

    #[test]
    fn validate_advance_requires_exact_next_phase() {
        assert!(validate_advance(CyclePhase::Genesis, CyclePhase::Weaving).is_ok());
        // 跳步（genesis → operation）被拒。
        assert!(validate_advance(CyclePhase::Genesis, CyclePhase::Operation).is_err());
        // 回退被拒。
        assert!(validate_advance(CyclePhase::Weaving, CyclePhase::Genesis).is_err());
        // 同阶段被拒。
        assert!(validate_advance(CyclePhase::Weaving, CyclePhase::Weaving).is_err());
        // 终态无后继。
        assert!(validate_advance(CyclePhase::Complete, CyclePhase::Complete).is_err());
    }

    #[test]
    fn genesis_gate_requires_settings_and_constraints() {
        let (conn, _dir) = setup();

        let results = check_advance_gate(&conn, CyclePhase::Genesis, CyclePhase::Weaving).unwrap();
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| !r.passed), "空世界开天→编织应全部未通过");

        // 登记设定与约束后通过。
        conn.execute(
            "INSERT INTO settings (name, value) VALUES ('intro', 'x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO constraints (constraint_type, scope, name, content, severity) \
             VALUES ('world', 'global', '规则A', '规则内容', 'hard')",
            [],
        )
        .unwrap();

        let results = check_advance_gate(&conn, CyclePhase::Genesis, CyclePhase::Weaving).unwrap();
        assert!(results.iter().all(|r| r.passed), "登记后应通过");
    }

    #[test]
    fn weaving_gate_requires_mainplot_volumes_chapters() {
        let (conn, _dir) = setup();

        let results = check_advance_gate(&conn, CyclePhase::Weaving, CyclePhase::Operation).unwrap();
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| !r.passed));
    }

    #[test]
    fn final_check_requires_all_volumes_archived() {
        let (conn, _dir) = setup();
        // 无卷：终检不通过。
        let results = check_final(&conn).unwrap();
        assert_eq!(results.len(), 4);
        let volumes_check = &results[0];
        assert!(!volumes_check.passed, "无卷时所有卷已归档应失败");

        // 建卷并归档后通过该分项。
        conn.execute(
            "INSERT INTO volumes (id, name, volume_order, status, created_at, updated_at, archived_at) \
             VALUES (1, '第一卷', 1, 'archived', '2026-06-30T00:00:00Z', '2026-06-30T00:00:00Z', '2026-06-30T00:00:00Z')",
            [],
        )
        .unwrap();
        let results = check_final(&conn).unwrap();
        assert!(results[0].passed, "归档后所有卷已归档应通过");
    }

    #[test]
    fn final_check_blocks_unarchived_emergence() {
        let (conn, _dir) = setup();
        conn.execute(
            "INSERT INTO volumes (id, name, volume_order, status, created_at, updated_at, archived_at) \
             VALUES (1, '第一卷', 1, 'archived', '2026-06-30T00:00:00Z', '2026-06-30T00:00:00Z', '2026-06-30T00:00:00Z')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO emergences (id, volume_id, title, description, discovered_at, status, created_at, updated_at) \
             VALUES ('em-1-1', 1, '涌现A', '描述', '2026-06-30T00:00:00Z', 'executed', '2026-06-30T00:00:00Z', '2026-06-30T00:00:00Z')",
            [],
        )
        .unwrap();

        let results = check_final(&conn).unwrap();
        let emergences_check = results.iter().find(|r| r.check_type == "所有涌现已归档").unwrap();
        assert!(!emergences_check.passed, "executed 涌现应阻断终检");

        // 归档后通过。
        conn.execute(
            "UPDATE emergences SET status = 'archived' WHERE id = 'em-1-1'",
            [],
        )
        .unwrap();
        let results = check_final(&conn).unwrap();
        let emergences_check = results.iter().find(|r| r.check_type == "所有涌现已归档").unwrap();
        assert!(emergences_check.passed);
    }
}
