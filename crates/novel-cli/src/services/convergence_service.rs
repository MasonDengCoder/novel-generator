// convergence_service 模块：收束遥测（`novel verify convergence`）。
//
// 语义（docs/需求说明书.md §4.2 确定性检测、docs/项目整体架构.md §2.1 验证对象）：
// - 收束 = 每卷朝绑定主线目标收敛的进度。遥测只读，不阻断，永远退出码 0。
// - 每卷输出主线节点达成、必达卷目标达成、章节 approved、线索 resolved、事件收束、
//   旁门收束、涌现归档等终态计数，以及主线收敛比（achieved/total）。
// - 强制执行的收束门禁仍在 `volume seal` 封卷前置检查与 `cycle final-check` 终检；
//   本命令只提供世界级遥测报告。
//
// 只读操作：不执行 INSERT/UPDATE/DELETE，不推进状态机。

use crate::errors::CliError;
use crate::storage::connection;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 收束遥测报告（renderer 消费）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConvergenceReport {
    #[serde(skip)]
    pub schema_version: String,
    pub verified_at: String,
    pub volumes: Vec<VolumeConvergence>,
}

/// 单卷收束遥测。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct VolumeConvergence {
    #[serde(rename = "volumeId")]
    pub volume_id: i64,
    pub name: String,
    pub status: String,
    pub mainplot: TermProgress,
    #[serde(rename = "mandatoryGoals")]
    pub mandatory_goals: TermProgress,
    pub chapters: TermProgress,
    pub threads: TermProgress,
    pub events: TermProgress,
    pub sideplots: TermProgress,
    pub emergences: TermProgress,
    #[serde(rename = "convergenceRatio")]
    pub convergence_ratio: f64,
}

/// 终态进度（total 与已收束/达成计数）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TermProgress {
    pub achieved: i64,
    pub total: i64,
}

/// 执行收束遥测，返回报告（只读，永远成功）。
pub fn verify_convergence(target: &Path) -> Result<ConvergenceReport, CliError> {
    let conn = connection::open_existing_at(target)?;
    let verified_at = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();

    let mut volumes = Vec::new();
    let mut stmt = conn
        .prepare("SELECT id, name, status FROM volumes ORDER BY volume_order ASC, id ASC")
        .map_err(|e| CliError::storage(format!("查询卷列表失败：{}", e)))?;
    let rows = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|e| CliError::storage(format!("查询卷列表失败：{}", e)))?
        .collect::<Result<Vec<(i64, String, String)>, _>>()
        .map_err(|e| CliError::storage(format!("解析卷列表失败：{}", e)))?;

    for (volume_id, name, status) in rows {
        let mainplot = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN achieved = 1 THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM mainplot_nodes WHERE volume_id = ?1",
            volume_id,
        )?;
        let mandatory_goals = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN m.achieved = 1 THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM volume_goals g JOIN mainplot_nodes m ON m.id = g.mainplot_node_id \
             WHERE g.volume_id = ?1 AND g.is_mandatory = 1",
            volume_id,
        )?;
        let chapters = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN status = 'approved' THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM chapters WHERE volume_id = ?1",
            volume_id,
        )?;
        let threads = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN status = 'resolved' THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM threads WHERE volume_id = ?1",
            volume_id,
        )?;
        let events = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN status IN ('resolved','deferred','converted','failed') THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM events WHERE volume_id = ?1",
            volume_id,
        )?;
        let sideplots = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN status IN ('payoff','closed') THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM sideplots WHERE volume_id = ?1",
            volume_id,
        )?;
        let emergences = count_pair(
            &conn,
            "SELECT COALESCE(SUM(CASE WHEN status = 'archived' THEN 1 ELSE 0 END), 0), COUNT(*) \
             FROM emergences WHERE volume_id = ?1",
            volume_id,
        )?;

        let convergence_ratio = if mainplot.total == 0 {
            0.0
        } else {
            (mainplot.achieved as f64 / mainplot.total as f64 * 10000.0).round() / 10000.0
        };

        volumes.push(VolumeConvergence {
            volume_id,
            name,
            status,
            mainplot,
            mandatory_goals,
            chapters,
            threads,
            events,
            sideplots,
            emergences,
            convergence_ratio,
        });
    }

    let schema_version = connection::read_schema_version(&conn).unwrap_or_default();

    Ok(ConvergenceReport {
        schema_version,
        verified_at,
        volumes,
    })
}

/// 执行单聚合查询，返回（已收束/达成数, 总数）。
fn count_pair(
    conn: &rusqlite::Connection,
    sql: &str,
    volume_id: i64,
) -> Result<TermProgress, CliError> {
    conn.query_row(sql, [volume_id], |row| {
        Ok(TermProgress {
            achieved: row.get(0)?,
            total: row.get(1)?,
        })
    })
    .map_err(|e| CliError::storage(format!("查询收束遥测失败：{}", e)))
}
