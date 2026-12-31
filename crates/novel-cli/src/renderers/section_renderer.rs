// section_renderer 模块：小节输出渲染。

use crate::domain::section::Section;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use comfy_table::{presets::UTF8_FULL, Table};
use schemars::JsonSchema;
use serde::Serialize;

/// 小节 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct SectionJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub id: String,
    #[serde(rename = "eventId")]
    pub event_id: String,
    pub title: String,
    pub map: Option<String>,
    pub phase: Option<String>,
    pub time: Option<String>,
    #[serde(rename = "sceneIntent")]
    pub scene_intent: Option<String>,
    #[serde(rename = "mainplotBeat")]
    pub mainplot_beat: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 小节列表 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct SectionListJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub sections: Vec<SectionJson>,
}

fn to_json(section: &Section) -> SectionJson {
    SectionJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        id: section.id.clone(),
        event_id: section.event_id.clone(),
        title: section.title.clone(),
        map: section.map.clone(),
        phase: section.phase.clone(),
        time: section.time.clone(),
        scene_intent: section.scene_intent.clone(),
        mainplot_beat: section.mainplot_beat.clone(),
        created_at: section.created_at.clone(),
        updated_at: section.updated_at.clone(),
    }
}

/// 渲染单个小节（人读格式）。
pub fn render_section(section: &Section) {
    println!("小节：{}", section.id);
    println!("  所属事件：{}", section.event_id);
    println!("  标题：{}", section.title);
    if let Some(ref map) = section.map {
        println!("  地图：{}", map);
    }
    if let Some(ref phase) = section.phase {
        println!("  阶段：{}", phase);
    }
    if let Some(ref time) = section.time {
        println!("  时间：{}", time);
    }
    if let Some(ref scene_intent) = section.scene_intent {
        println!("  场景意图：{}", scene_intent);
    }
    if let Some(ref beat) = section.mainplot_beat {
        println!("  主线节拍：{}", beat);
    }
}

/// 渲染小节列表（人读表格格式）。
pub fn render_section_list(sections: &[Section]) {
    if sections.is_empty() {
        println!("无小节。");
        return;
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "所属事件", "标题", "阶段", "场景意图"]);

    for section in sections {
        let phase = section.phase.as_deref().unwrap_or("-");
        let scene_intent = section.scene_intent.as_deref().unwrap_or("-");
        table.add_row(vec![
            &section.id,
            &section.event_id,
            &section.title,
            phase,
            scene_intent,
        ]);
    }

    println!("{}", table);
}

/// 渲染单个小节（JSON 格式）。
pub fn render_section_json(section: &Section) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&to_json(section))?);
    Ok(())
}

/// 渲染小节列表（JSON 格式）。
pub fn render_section_list_json(sections: &[Section]) -> Result<(), serde_json::Error> {
    let json = SectionListJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        sections: sections.iter().map(to_json).collect(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
