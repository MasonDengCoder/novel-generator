// sideplot_renderer 模块：旁门输出渲染。

use crate::domain::sideplot::Sideplot;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use comfy_table::{presets::UTF8_FULL, Table};
use schemars::JsonSchema;
use serde::Serialize;

/// 旁门 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct SideplotJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub id: String,
    #[serde(rename = "volumeId")]
    pub volume_id: i64,
    pub kind: String,
    pub title: String,
    pub summary: String,
    pub status: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 旁门列表 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct SideplotListJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub sideplots: Vec<SideplotJson>,
}

fn to_json(sideplot: &Sideplot) -> SideplotJson {
    SideplotJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        id: sideplot.id.clone(),
        volume_id: sideplot.volume_id,
        kind: sideplot.kind.as_str().to_string(),
        title: sideplot.title.clone(),
        summary: sideplot.summary.clone(),
        status: sideplot.status.as_str().to_string(),
        created_at: sideplot.created_at.clone(),
        updated_at: sideplot.updated_at.clone(),
    }
}

/// 渲染单个旁门（人读格式）。
pub fn render_sideplot(sideplot: &Sideplot) {
    println!("旁门：{}", sideplot.id);
    println!("  种类：{}", sideplot.kind.as_str());
    println!("  标题：{}", sideplot.title);
    if !sideplot.summary.is_empty() {
        println!("  摘要：{}", sideplot.summary);
    }
    println!("  状态：{}", sideplot.status.as_str());
    println!("  卷：{}", sideplot.volume_id);
}

/// 渲染旁门列表（人读表格格式）。
pub fn render_sideplot_list(sideplots: &[Sideplot]) {
    if sideplots.is_empty() {
        println!("无旁门。");
        return;
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "种类", "标题", "状态", "卷"]);

    for sideplot in sideplots {
        table.add_row(vec![
            &sideplot.id,
            sideplot.kind.as_str(),
            &sideplot.title,
            sideplot.status.as_str(),
            &sideplot.volume_id.to_string(),
        ]);
    }

    println!("{}", table);
}

/// 渲染单个旁门（JSON 格式）。
pub fn render_sideplot_json(sideplot: &Sideplot) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&to_json(sideplot))?);
    Ok(())
}

/// 渲染旁门列表（JSON 格式）。
pub fn render_sideplot_list_json(sideplots: &[Sideplot]) -> Result<(), serde_json::Error> {
    let json = SideplotListJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        sideplots: sideplots.iter().map(to_json).collect(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
