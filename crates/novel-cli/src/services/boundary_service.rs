// boundary_service 模块：撞极检测（`novel verify boundary`）。
//
// 语义（docs/需求说明书.md §4.2 确定性检测、§7 验收标准 5）：
// - 撞极 = 叙事撞破四极边界，即存在绑定章节**当前正文 hash** 的 `severity='hard'` 且
//   `passed=0` 的规则检查结果（与「进入 review 门禁」第 2 项「无 hard 违规」同源）。
// - 未检四极边界 = 已登记的 `severity='hard'` 约束，尚无任何章节针对当前 hash 的检查结果。
// - 撞极存在时 hard 违规（`boundary_collision`，退出码 3）；未检边界仅列入报告、不阻断。
//
// 只读操作：不执行 INSERT/UPDATE/DELETE，不推进状态机。

use crate::errors::CliError;
use crate::storage::connection;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 撞极检测报告（renderer 消费）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryReport {
    #[serde(skip)]
    pub schema_version: String,
    pub verified_at: String,
    pub passed: bool,
    pub collisions: Vec<BoundaryCollision>,
    pub unchecked_boundaries: Vec<UncheckedBoundary>,
}

/// 撞极点：绑定当前正文 hash 的 hard 约束违反。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryCollision {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "constraintType")]
    pub constraint_type: String,
    #[serde(rename = "constraintScope")]
    pub constraint_scope: String,
    #[serde(rename = "constraintName")]
    pub constraint_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// 未检四极边界：尚无任何章节针对当前 hash 的检查结果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UncheckedBoundary {
    #[serde(rename = "constraintType")]
    pub constraint_type: String,
    #[serde(rename = "constraintScope")]
    pub constraint_scope: String,
    #[serde(rename = "constraintName")]
    pub constraint_name: String,
    pub content: String,
}

/// 执行撞极检测，返回报告（只读）。
pub fn verify_boundary(target: &Path) -> Result<BoundaryReport, CliError> {
    let conn = connection::open_existing_at(target)?;
    let verified_at = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();

    let collisions = collect_collisions(&conn)?;
    let unchecked_boundaries = collect_unchecked(&conn)?;
    let schema_version = connection::read_schema_version(&conn).unwrap_or_default();

    Ok(BoundaryReport {
        schema_version,
        verified_at,
        passed: collisions.is_empty(),
        collisions,
        unchecked_boundaries,
    })
}

/// 撞极点：`rule_checks` 中 severity='hard' 且 passed=0 且绑定当前正文 hash 的行。
fn collect_collisions(conn: &rusqlite::Connection) -> Result<Vec<BoundaryCollision>, CliError> {
    let mut stmt = conn
        .prepare(
            "SELECT rc.chapter_id, rc.constraint_type, rc.constraint_scope, rc.constraint_name, \
                    rc.description, rc.location \
             FROM rule_checks rc \
             JOIN chapters c ON c.id = rc.chapter_id \
             WHERE rc.severity = 'hard' AND rc.passed = 0 AND rc.content_hash = c.content_hash \
             ORDER BY rc.chapter_id ASC, rc.constraint_type ASC, rc.constraint_scope ASC, rc.constraint_name ASC",
        )
        .map_err(|e| CliError::storage(format!("查询撞极失败：{}", e)))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(BoundaryCollision {
                chapter_id: row.get(0)?,
                constraint_type: row.get(1)?,
                constraint_scope: row.get(2)?,
                constraint_name: row.get(3)?,
                description: row.get(4)?,
                location: row.get(5)?,
            })
        })
        .map_err(|e| CliError::storage(format!("查询撞极失败：{}", e)))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| CliError::storage(format!("解析撞极失败：{}", e)))
}

/// 未检四极边界：`constraints` 中 severity='hard' 且无任何章节针对当前 hash 的检查结果。
fn collect_unchecked(conn: &rusqlite::Connection) -> Result<Vec<UncheckedBoundary>, CliError> {
    let mut stmt = conn
        .prepare(
            "SELECT c.constraint_type, c.scope, c.name, c.content \
             FROM constraints c \
             WHERE c.severity = 'hard' \
               AND NOT EXISTS ( \
                 SELECT 1 FROM rule_checks rc \
                 JOIN chapters ch ON ch.id = rc.chapter_id \
                 WHERE rc.constraint_type = c.constraint_type \
                   AND rc.constraint_scope = c.scope \
                   AND rc.constraint_name = c.name \
                   AND rc.content_hash = ch.content_hash \
               ) \
             ORDER BY c.constraint_type ASC, c.scope ASC, c.name ASC",
        )
        .map_err(|e| CliError::storage(format!("查询未检四极边界失败：{}", e)))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(UncheckedBoundary {
                constraint_type: row.get(0)?,
                constraint_scope: row.get(1)?,
                constraint_name: row.get(2)?,
                content: row.get(3)?,
            })
        })
        .map_err(|e| CliError::storage(format!("查询未检四极边界失败：{}", e)))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| CliError::storage(format!("解析未检四极边界失败：{}", e)))
}
