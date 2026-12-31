// event_renderer 模块：事件输出渲染。

use crate::domain::event::Event;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use comfy_table::{presets::UTF8_FULL, Table};
use schemars::JsonSchema;
use serde::Serialize;

/// 事件 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct EventJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub id: String,
    #[serde(rename = "volumeId")]
    pub volume_id: i64,
    pub title: String,
    pub cause: Option<String>,
    #[serde(rename = "expectedOutcome")]
    pub expected_outcome: Option<String>,
    #[serde(rename = "mainplotNodeId")]
    pub mainplot_node_id: Option<String>,
    #[serde(rename = "isMainplotCritical")]
    pub is_mainplot_critical: bool,
    #[serde(rename = "relatedSideplot")]
    pub related_sideplot: Option<String>,
    pub status: String,
    #[serde(rename = "followUp")]
    pub follow_up: Option<String>,
    #[serde(rename = "resolvedAt")]
    pub resolved_at: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 事件列表 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct EventListJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub events: Vec<EventJson>,
}

fn to_json(event: &Event) -> EventJson {
    EventJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        id: event.id.clone(),
        volume_id: event.volume_id,
        title: event.title.clone(),
        cause: event.cause.clone(),
        expected_outcome: event.expected_outcome.clone(),
        mainplot_node_id: event.mainplot_node_id.clone(),
        is_mainplot_critical: event.is_mainplot_critical,
        related_sideplot: event.related_sideplot.clone(),
        status: event.status.as_str().to_string(),
        follow_up: event.follow_up.clone(),
        resolved_at: event.resolved_at.clone(),
        created_at: event.created_at.clone(),
        updated_at: event.updated_at.clone(),
    }
}

/// 渲染单个事件（人读格式）。
pub fn render_event(event: &Event) {
    println!("事件：{}", event.id);
    println!("  卷：{}", event.volume_id);
    println!("  标题：{}", event.title);
    if let Some(ref cause) = event.cause {
        println!("  原因：{}", cause);
    }
    if let Some(ref expected) = event.expected_outcome {
        println!("  预期结果：{}", expected);
    }
    if let Some(ref node_id) = event.mainplot_node_id {
        println!("  主线绑定：{}", node_id);
    }
    println!(
        "  主线关键：{}",
        if event.is_mainplot_critical { "是" } else { "否" }
    );
    if let Some(ref sideplot) = event.related_sideplot {
        println!("  关联支线：{}", sideplot);
    }
    println!("  状态：{}", event.status.as_str());
    if let Some(ref follow_up) = event.follow_up {
        println!("  后续去向：{}", follow_up);
    }
    if let Some(ref resolved_at) = event.resolved_at {
        println!("  收束时间：{}", resolved_at);
    }
}

/// 渲染事件列表（人读表格格式）。
pub fn render_event_list(events: &[Event]) {
    if events.is_empty() {
        println!("无事件。");
        return;
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "标题", "状态", "主线关键", "后续去向"]);

    for event in events {
        let critical = if event.is_mainplot_critical { "是" } else { "否" };
        let follow_up = event.follow_up.as_deref().unwrap_or("-");
        table.add_row(vec![
            &event.id,
            &event.title,
            event.status.as_str(),
            critical,
            follow_up,
        ]);
    }

    println!("{}", table);
}

/// 渲染单个事件（JSON 格式）。
pub fn render_event_json(event: &Event) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&to_json(event))?);
    Ok(())
}

/// 渲染事件列表（JSON 格式）。
pub fn render_event_list_json(events: &[Event]) -> Result<(), serde_json::Error> {
    let json = EventListJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        events: events.iter().map(to_json).collect(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
