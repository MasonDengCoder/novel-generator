// view_service 模块：世界级只读视图（summary / entity / graph）。
//
// 职责（CLAUDE.md §6、§11.1）：只读查询用例——不写 SQLite、不改正文文件、不更新
// updated_at、不推进状态机。组装跨实体聚合视图（汇总、单实体邻域、关系图）。
// JSON 输出含 schemaVersion（renderer 层注入），不含 ANSI/旁白。

use crate::errors::CliError;
use crate::storage::connection;
use rusqlite::Connection;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// 解析 view 相关命令的目标目录。
pub fn resolve_target(path: Option<&str>) -> Result<PathBuf, CliError> {
    let target = match path {
        Some(p) => std::path::absolute(p)
            .map_err(|e| CliError::usage(format!("解析 --path 失败: {e}")))?,
        None => std::env::current_dir()
            .map_err(|e| CliError::usage(format!("获取当前目录失败: {e}")))?,
    };
    if !target.is_dir() {
        return Err(CliError::usage(format!(
            "`--path` 指向的目录不存在: {}",
            target.display()
        )));
    }
    Ok(target)
}

/// 图节点（跨实体统一形态）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    pub id: String,
    pub entity_type: String,
    pub label: String,
    pub status: Option<String>,
}

/// 图边（有向关系：source → target）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub relation: String,
}

/// 汇总视图（`view summary`）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ViewSummary {
    #[serde(skip)]
    pub schema_version: String,
    pub counts: EntityCounts,
    pub statuses: StatusBreakdown,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EntityCounts {
    pub volume: i64,
    pub chapter: i64,
    pub thread: i64,
    pub event: i64,
    pub section: i64,
    pub character: i64,
    pub sideplot: i64,
    pub emergence: i64,
    pub mainplot_node: i64,
    pub verdict: i64,
    pub constraint: i64,
    pub setting: i64,
    pub residue: i64,
    pub phase_log: i64,
    pub rule_check: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StatusBreakdown {
    pub chapter: BTreeMap<String, i64>,
    pub volume: BTreeMap<String, i64>,
    pub thread: BTreeMap<String, i64>,
    pub event: BTreeMap<String, i64>,
    pub emergence: BTreeMap<String, i64>,
    pub sideplot: BTreeMap<String, i64>,
}

/// 单实体邻域视图（`view entity`）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ViewEntity {
    #[serde(skip)]
    pub schema_version: String,
    pub entity_type: String,
    pub id: String,
    pub node: GraphNode,
    pub relationships: Vec<GraphEdge>,
}

/// 关系图视图（`view graph`）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ViewGraph {
    #[serde(skip)]
    pub schema_version: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// view 命令支持的实体类型枚举（与 graph 节点一致）。
pub const ENTITY_TYPES: &[&str] = &[
    "volume",
    "chapter",
    "thread",
    "event",
    "section",
    "character",
    "sideplot",
    "emergence",
    "mainplot-node",
];

/// 校验实体类型名是否受控。
pub fn validate_entity_type(entity_type: &str) -> Result<(), CliError> {
    if ENTITY_TYPES.contains(&entity_type) {
        Ok(())
    } else {
        Err(CliError::usage(format!(
            "未知实体类型 '{}'：必须为 {}。",
            entity_type,
            ENTITY_TYPES.join("|")
        )))
    }
}

/// `view summary` 用例：世界级实体计数与状态分布（只读，永远退出码 0）。
pub fn view_summary(target: &Path) -> Result<(String, ViewSummary), CliError> {
    let conn = connection::open_existing_at(target)?;
    let schema_version = connection::read_schema_version(&conn)?;

    let counts = EntityCounts {
        volume: count_rows(&conn, "volumes")?,
        chapter: count_rows(&conn, "chapters")?,
        thread: count_rows(&conn, "threads")?,
        event: count_rows(&conn, "events")?,
        section: count_rows(&conn, "sections")?,
        character: count_rows(&conn, "characters")?,
        sideplot: count_rows(&conn, "sideplots")?,
        emergence: count_rows(&conn, "emergences")?,
        mainplot_node: count_rows(&conn, "mainplot_nodes")?,
        verdict: count_rows(&conn, "verdicts")?,
        constraint: count_rows(&conn, "constraints")?,
        setting: count_rows(&conn, "settings")?,
        residue: count_rows(&conn, "residues")?,
        phase_log: count_rows(&conn, "phase_logs")?,
        rule_check: count_rows(&conn, "rule_checks")?,
    };

    let statuses = StatusBreakdown {
        chapter: count_group_by(&conn, "chapters", "status")?,
        volume: count_group_by(&conn, "volumes", "status")?,
        thread: count_group_by(&conn, "threads", "status")?,
        event: count_group_by(&conn, "events", "status")?,
        emergence: count_group_by(&conn, "emergences", "status")?,
        sideplot: count_group_by(&conn, "sideplots", "status")?,
    };

    Ok((schema_version, ViewSummary { schema_version: String::new(), counts, statuses }))
}

/// `view entity` 用例：解析单实体并返回其图节点与邻域关系（只读）。
///
/// 前置条件：世界已初始化；实体类型受控；实体存在（不存在返回对应 `*_not_found`，退出码 6）。
pub fn view_entity(target: &Path, entity_type: &str, id: &str) -> Result<(String, ViewEntity), CliError> {
    validate_entity_type(entity_type)?;
    let conn = connection::open_existing_at(target)?;
    let schema_version = connection::read_schema_version(&conn)?;

    let (nodes, edges) = build_graph(&conn)?;

    let node = nodes
        .iter()
        .find(|n| n.entity_type == entity_type && n.id == id)
        .cloned()
        .ok_or_else(|| entity_not_found(entity_type, id))?;

    let relationships: Vec<GraphEdge> = edges
        .iter()
        .filter(|e| e.source == id || e.target == id)
        .cloned()
        .collect();

    Ok((schema_version, ViewEntity {
        schema_version: String::new(),
        entity_type: entity_type.to_string(),
        id: id.to_string(),
        node,
        relationships,
    }))
}

/// `view graph` 用例：全量关系图（节点 + 边，只读）。
pub fn view_graph(target: &Path) -> Result<(String, ViewGraph), CliError> {
    let conn = connection::open_existing_at(target)?;
    let schema_version = connection::read_schema_version(&conn)?;

    let (nodes, edges) = build_graph(&conn)?;

    Ok((schema_version, ViewGraph { schema_version: String::new(), nodes, edges }))
}

/// 实体不存在时按类型映射到对应错误码（复用既有 not_found 族）。
fn entity_not_found(entity_type: &str, id: &str) -> CliError {
    let msg = format!("实体 '{}' 不存在（类型 {}）。", id, entity_type);
    match entity_type {
        "volume" => CliError::volume_not_found(msg),
        "chapter" => CliError::chapter_not_found(msg, None),
        "thread" => CliError::thread_not_found(msg),
        "event" => CliError::event_not_found(msg),
        "section" => CliError::section_not_found(msg),
        "character" => CliError::character_not_found(msg),
        "sideplot" => CliError::sideplot_not_found(msg),
        "emergence" => CliError::emergence_not_found(msg),
        "mainplot-node" => CliError::mainplot_node_not_found(msg),
        _ => CliError::not_found(msg, None),
    }
}

/// 统计表行数。
fn count_rows(conn: &Connection, table: &str) -> Result<i64, CliError> {
    let sql = format!("SELECT COUNT(*) FROM {}", table);
    conn.query_row(&sql, [], |row| row.get(0))
        .map_err(|e| CliError::storage(format!("统计 {} 行数失败: {}", table, e)))
}

/// 按某列分组统计（用于状态分布）。
fn count_group_by(conn: &Connection, table: &str, col: &str) -> Result<BTreeMap<String, i64>, CliError> {
    let sql = format!("SELECT {} AS k, COUNT(*) AS c FROM {} GROUP BY {}", col, table, col);
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| CliError::storage(format!("准备状态分组统计失败: {}", e)))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(|e| CliError::storage(format!("执行状态分组统计失败: {}", e)))?;
    let mut out = BTreeMap::new();
    for r in rows {
        let (k, c) = r.map_err(|e| CliError::storage(format!("读取状态分组行失败: {}", e)))?;
        out.insert(k, c);
    }
    Ok(out)
}

/// 构建全量关系图（节点 + 边）。
///
/// 节点覆盖 9 类叙事实体（volume/chapter/thread/event/section/character/sideplot/
/// emergence/mainplot-node）。边覆盖实际记录关系（外键归属、线索绑定、裁决落地、
/// 涌现发现章节、事件/小节主线绑定）。settings/constraints/verdicts 等自由 KV 或
/// 复合键元数据实体不入图（其 sourceRefs 见 entity-ids-sourcerefs.md）。
fn build_graph(conn: &Connection) -> Result<(Vec<GraphNode>, Vec<GraphEdge>), CliError> {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    // ── 节点 ──
    nodes.extend(query_nodes(
        conn,
        "SELECT id, name, status FROM volumes",
        "volume",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, title, status FROM chapters",
        "chapter",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, name, status FROM threads",
        "thread",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, title, status FROM events",
        "event",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, title, NULL FROM sections",
        "section",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, name, active_status FROM characters",
        "character",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, title, status FROM sideplots",
        "sideplot",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, title, status FROM emergences",
        "emergence",
    )?);
    nodes.extend(query_nodes(
        conn,
        "SELECT id, title, NULL FROM mainplot_nodes",
        "mainplot-node",
    )?);

    // ── 边：belongs_to（实体 → 卷）──
    for table in [
        "chapters",
        "threads",
        "events",
        "characters",
        "sideplots",
        "emergences",
        "mainplot_nodes",
    ] {
        let sql = format!("SELECT id, volume_id FROM {} WHERE volume_id IS NOT NULL", table);
        edges.extend(query_edges(conn, &sql, "belongs_to")?);
    }

    // ── 边：section → event ──
    edges.extend(query_edges(conn, "SELECT id, event_id FROM sections", "belongs_to")?);

    // ── 边：emergence → chapter（发现章节）──
    edges.extend(query_edges(
        conn,
        "SELECT id, chapter_id FROM emergences WHERE chapter_id IS NOT NULL",
        "discovered_in",
    )?);

    // ── 边：thread → chapter（线索绑定）──
    edges.extend(query_edges(conn, "SELECT thread_id, chapter_id FROM thread_bindings", "bound_to")?);

    // ── 边：event → mainplot-node（主线绑定）──
    edges.extend(query_edges(
        conn,
        "SELECT id, mainplot_node_id FROM events WHERE mainplot_node_id IS NOT NULL",
        "binds_mainplot",
    )?);

    // ── 边：section → mainplot-node（主线节拍）──
    edges.extend(query_edges(
        conn,
        "SELECT id, mainplot_beat FROM sections WHERE mainplot_beat IS NOT NULL",
        "hits_beat",
    )?);

    // ── 边：chapter → mainplot-node（裁决落地，去重）──
    {
        let mut stmt = conn
            .prepare("SELECT chapter_id, node_id FROM verdicts WHERE verdict_type = 'mainplot-landing'")
            .map_err(|e| CliError::storage(format!("准备裁决边查询失败: {}", e)))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| CliError::storage(format!("执行裁决边查询失败: {}", e)))?;
        let mut seen = std::collections::HashSet::new();
        for r in rows {
            let (chapter_id, node_id) = r.map_err(|e| CliError::storage(format!("读取裁决边失败: {}", e)))?;
            if seen.insert((chapter_id.clone(), node_id.clone())) {
                edges.push(GraphEdge {
                    source: chapter_id,
                    target: node_id,
                    relation: "lands_on".to_string(),
                });
            }
        }
    }

    Ok((nodes, edges))
}

/// 查询一类节点（id, label, status），卷 id 为整数统一转字符串。
fn query_nodes(
    conn: &Connection,
    sql: &str,
    entity_type: &str,
) -> Result<Vec<GraphNode>, CliError> {
    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| CliError::storage(format!("准备节点查询失败: {}", e)))?;
    let rows = stmt
        .query_map([], |row| {
            let id_raw = row.get_ref(0)?;
            // id 可能是 TEXT 或 INTEGER（volumes.id 为 AUTOINCREMENT 整数）。
            let id = match id_raw {
                rusqlite::types::ValueRef::Text(t) => {
                    String::from_utf8_lossy(t).to_string()
                }
                rusqlite::types::ValueRef::Integer(i) => i.to_string(),
                _ => id_raw.as_str().unwrap_or("").to_string(),
            };
            let label: String = row.get(1)?;
            let status: Option<String> = row.get(2)?;
            Ok(GraphNode {
                id,
                entity_type: entity_type.to_string(),
                label,
                status,
            })
        })
        .map_err(|e| CliError::storage(format!("执行节点查询失败: {}", e)))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| CliError::storage(format!("读取节点行失败: {}", e)))
}

/// 查询一类「source → target」边，source/target 可能是 TEXT 或 INTEGER id。
fn query_edges(
    conn: &Connection,
    sql: &str,
    relation: &str,
) -> Result<Vec<GraphEdge>, CliError> {
    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| CliError::storage(format!("准备边查询失败: {}", e)))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((id_to_string(row.get_ref(0)?), id_to_string(row.get_ref(1)?)))
        })
        .map_err(|e| CliError::storage(format!("执行边查询失败: {}", e)))?;
    let mut out = Vec::new();
    for r in rows {
        let (source, target) = r.map_err(|e| CliError::storage(format!("读取边行失败: {}", e)))?;
        out.push(GraphEdge {
            source,
            target,
            relation: relation.to_string(),
        });
    }
    Ok(out)
}

/// 将 rusqlite 值引用转为字符串（TEXT 或 INTEGER）。
fn id_to_string(v: rusqlite::types::ValueRef) -> String {
    match v {
        rusqlite::types::ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
        rusqlite::types::ValueRef::Integer(i) => i.to_string(),
        _ => v.as_str().unwrap_or("").to_string(),
    }
}
