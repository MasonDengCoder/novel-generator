// phase_log_renderer 模块：四相日志输出渲染。

use crate::repositories::phase_log_repository::PhaseLog;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use comfy_table::{presets::UTF8_FULL, Table};
use schemars::JsonSchema;
use serde::Serialize;

/// 四相日志 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct PhaseLogJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    pub phase: String,
    pub dimension: String,
    pub note: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

/// 四相日志列表 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct PhaseLogListJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    pub phases: Vec<PhaseLogJson>,
}

fn to_json(entry: &PhaseLog) -> PhaseLogJson {
    PhaseLogJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        id: entry.id.clone(),
        chapter_id: entry.chapter_id.clone(),
        phase: entry.phase.clone(),
        dimension: entry.dimension.clone(),
        note: entry.note.clone(),
        created_at: entry.created_at.clone(),
    }
}

/// 渲染单条四相日志（人读格式）。
pub fn render_phase_log(entry: &PhaseLog) {
    println!("四相日志：{}", entry.id);
    println!("  章节：{}", entry.chapter_id);
    println!("  阶段：{}", entry.phase);
    println!("  维度：{}", entry.dimension);
    if let Some(ref note) = entry.note {
        println!("  备注：{}", note);
    }
    println!("  时间：{}", entry.created_at);
}

/// 渲染四相日志列表（人读表格）。
pub fn render_phase_log_list(chapter_id: &str, entries: &[PhaseLog]) {
    if entries.is_empty() {
        println!("无四相日志。");
        return;
    }
    println!("章节 {} 的四相日志：", chapter_id);
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "阶段", "维度", "备注", "时间"]);
    for e in entries {
        table.add_row(vec![
            e.id.as_str(),
            e.phase.as_str(),
            e.dimension.as_str(),
            e.note.as_deref().unwrap_or("-"),
            e.created_at.as_str(),
        ]);
    }
    println!("{}", table);
}

/// 渲染单条四相日志（JSON）。
pub fn render_phase_log_json(entry: &PhaseLog) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&to_json(entry))?);
    Ok(())
}

/// 渲染四相日志列表（JSON）。
pub fn render_phase_log_list_json(
    chapter_id: &str,
    entries: &[PhaseLog],
) -> Result<(), serde_json::Error> {
    let json = PhaseLogListJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        chapter_id: chapter_id.to_string(),
        phases: entries.iter().map(to_json).collect(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
