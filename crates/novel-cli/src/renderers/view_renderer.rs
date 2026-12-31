// view_renderer 模块：world 级只读视图的人读与 JSON 输出（view summary/entity/graph）。
//
// 职责（CLAUDE.md §6、§11.1）：只做格式化；JSON 输出含 schemaVersion、不含 ANSI/旁白。

use crate::services::view_service::{ViewEntity, ViewGraph, ViewSummary};
use serde_json::json;

/// 渲染 `view summary` JSON。
pub fn render_summary_json(report: &ViewSummary) {
    let mut value = serde_json::to_value(report).expect("summary 序列化失败");
    value["schemaVersion"] = json!(report.schema_version);
    println!("{}", serde_json::to_string_pretty(&value).unwrap());
}

/// 渲染 `view summary` 人读。
pub fn render_summary_human(report: &ViewSummary) {
    println!("世界实体计数：");
    println!("  卷: {}", report.counts.volume);
    println!("  章节: {}", report.counts.chapter);
    println!("  线索: {}", report.counts.thread);
    println!("  事件: {}", report.counts.event);
    println!("  小节: {}", report.counts.section);
    println!("  角色: {}", report.counts.character);
    println!("  旁门: {}", report.counts.sideplot);
    println!("  涌现: {}", report.counts.emergence);
    println!("  主线节点: {}", report.counts.mainplot_node);
    println!("  裁决: {}", report.counts.verdict);
    println!("  约束: {}", report.counts.constraint);
    println!("  设定: {}", report.counts.setting);
    println!("  残余: {}", report.counts.residue);
    println!("  四相日志: {}", report.counts.phase_log);
    println!("  规则检查: {}", report.counts.rule_check);
    println!();
    println!("状态分布：");
    print_status_group("章节", &report.statuses.chapter);
    print_status_group("卷", &report.statuses.volume);
    print_status_group("线索", &report.statuses.thread);
    print_status_group("事件", &report.statuses.event);
    print_status_group("涌现", &report.statuses.emergence);
    print_status_group("旁门", &report.statuses.sideplot);
}

fn print_status_group(name: &str, counts: &std::collections::BTreeMap<String, i64>) {
    if counts.is_empty() {
        println!("  {name}:（无）");
        return;
    }
    let items: Vec<String> = counts.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
    println!("  {}: {}", name, items.join(", "));
}

/// 渲染 `view entity` JSON。
pub fn render_entity_json(report: &ViewEntity) {
    let mut value = serde_json::to_value(report).expect("entity 序列化失败");
    value["schemaVersion"] = json!(report.schema_version);
    println!("{}", serde_json::to_string_pretty(&value).unwrap());
}

/// 渲染 `view entity` 人读。
pub fn render_entity_human(report: &ViewEntity) {
    println!(
        "实体: {} ({}) [{}]",
        report.node.label,
        report.node.entity_type,
        report.node.status.as_deref().unwrap_or("-")
    );
    println!("ID: {}", report.node.id);
    println!();
    if report.relationships.is_empty() {
        println!("关系:（无）");
    } else {
        println!("关系: {} 条", report.relationships.len());
        for e in &report.relationships {
            println!("  {} → {} ({})", e.source, e.target, e.relation);
        }
    }
}

/// 渲染 `view graph` JSON。
pub fn render_graph_json(report: &ViewGraph) {
    let mut value = serde_json::to_value(report).expect("graph 序列化失败");
    value["schemaVersion"] = json!(report.schema_version);
    println!("{}", serde_json::to_string_pretty(&value).unwrap());
}

/// 渲染 `view graph` 人读。
pub fn render_graph_human(report: &ViewGraph) {
    println!("节点: {}", report.nodes.len());
    for n in &report.nodes {
        println!(
            "  [{}] {} ({}) {}",
            n.entity_type,
            n.id,
            n.label,
            n.status.as_deref().unwrap_or("-")
        );
    }
    println!();
    println!("边: {}", report.edges.len());
    for e in &report.edges {
        println!("  {} → {} ({})", e.source, e.target, e.relation);
    }
}
