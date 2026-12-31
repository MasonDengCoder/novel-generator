// verdict_renderer 模块：主线落地裁决的人读与 JSON 输出（状态机与裁决）。
//
// 职责（CLAUDE.md §6）：renderer 只做格式化，不决定业务规则。
// --json 输出结构稳定、含 schemaVersion、不含 ANSI/旁白（contracts/cli/json-schemas/verdict.schema.json）。

use crate::repositories::verdict_repository::Verdict;
use crate::services::verdict_service::VerdictWritten;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use serde_json::json;

/// 渲染裁决写入成功的 JSON 输出。
pub fn render_verdict_json(verdict: &VerdictWritten) -> String {
    let output = json!({
        "schemaVersion": CURRENT_SCHEMA_VERSION.to_string(),
        "chapterId": verdict.chapter_id,
        "nodeId": verdict.node_id,
        "achieved": if verdict.achieved { 1 } else { 0 },
        "contentHash": verdict.content_hash,
        "createdAt": verdict.created_at,
    });

    serde_json::to_string_pretty(&output).unwrap()
}

/// 渲染裁决写入成功的人读输出。
pub fn render_verdict_human(verdict: &VerdictWritten) -> String {
    format!(
        "✓ 裁决已记录\n\n章节: {}\n主线节点: {}\n达成: {}\n绑定正文 hash: {}\n写入时间: {}\n",
        verdict.chapter_id,
        verdict.node_id,
        if verdict.achieved { "已达成 (1)" } else { "未达成 (0)" },
        verdict.content_hash,
        verdict.created_at,
    )
}

/// 渲染单个裁决查询（`verdict get`）的 JSON 输出。
pub fn render_verdict_get_json(verdict: &Verdict, schema_version: &str) {
    let output = json!({
        "schemaVersion": schema_version,
        "id": verdict.id,
        "chapterId": verdict.chapter_id,
        "verdictType": verdict.verdict_type,
        "nodeId": verdict.node_id,
        "achieved": if verdict.achieved { 1 } else { 0 },
        "contentHash": verdict.content_hash,
        "createdAt": verdict.created_at,
    });
    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}

/// 渲染单个裁决查询（`verdict get`）的人读输出。
pub fn render_verdict_get_human(verdict: &Verdict) {
    println!(
        "裁决 #{}\n\n章节: {}\n类型: {}\n主线节点: {}\n达成: {}\n绑定正文 hash: {}\n写入时间: {}\n",
        verdict.id,
        verdict.chapter_id,
        verdict.verdict_type,
        verdict.node_id,
        if verdict.achieved { "已达成 (1)" } else { "未达成 (0)" },
        verdict.content_hash,
        verdict.created_at,
    );
}

/// 渲染裁决列表（`verdict list`）的 JSON 输出。
pub fn render_verdict_list_json(verdicts: &[Verdict], schema_version: &str) {
    let items: Vec<serde_json::Value> = verdicts
        .iter()
        .map(|v| {
            json!({
                "id": v.id,
                "chapterId": v.chapter_id,
                "verdictType": v.verdict_type,
                "nodeId": v.node_id,
                "achieved": if v.achieved { 1 } else { 0 },
                "contentHash": v.content_hash,
                "createdAt": v.created_at,
            })
        })
        .collect();
    let output = json!({
        "schemaVersion": schema_version,
        "verdicts": items,
        "total": verdicts.len(),
    });
    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}

/// 渲染裁决列表（`verdict list`）的人读输出。
pub fn render_verdict_list_human(verdicts: &[Verdict]) {
    if verdicts.is_empty() {
        println!("（无裁决）");
        return;
    }
    println!("裁决共 {} 条：", verdicts.len());
    for v in verdicts {
        println!(
            "  #{} {} → {} 达成={} 绑定hash={} 时间={}",
            v.id,
            v.chapter_id,
            v.node_id,
            if v.achieved { "是" } else { "否" },
            v.content_hash,
            v.created_at,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> VerdictWritten {
        VerdictWritten {
            chapter_id: "chapter-001".to_string(),
            node_id: "mp-1-001".to_string(),
            achieved: true,
            content_hash: "hash-001".to_string(),
            created_at: "2026-07-01T01:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_render_verdict_json_achieved() {
        let v = sample();
        let json = render_verdict_json(&v);
        assert!(json.contains("\"schemaVersion\""));
        assert!(json.contains("\"chapterId\": \"chapter-001\""));
        assert!(json.contains("\"nodeId\": \"mp-1-001\""));
        assert!(json.contains("\"achieved\": 1"));
        assert!(json.contains("\"contentHash\": \"hash-001\""));
        assert!(json.contains("\"createdAt\": \"2026-07-01T01:00:00Z\""));
    }

    #[test]
    fn test_render_verdict_json_not_achieved() {
        let mut v = sample();
        v.achieved = false;
        let json = render_verdict_json(&v);
        assert!(json.contains("\"achieved\": 0"));
    }

    #[test]
    fn test_render_verdict_human() {
        let v = sample();
        let output = render_verdict_human(&v);
        assert!(output.contains("裁决已记录"));
        assert!(output.contains("chapter-001"));
        assert!(output.contains("mp-1-001"));
        assert!(output.contains("已达成"));
    }
}
