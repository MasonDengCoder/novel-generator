// character_renderer 模块：角色输出渲染。

use crate::domain::character::Character;
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use comfy_table::{presets::UTF8_FULL, Table};
use schemars::JsonSchema;
use serde::Serialize;

/// 角色 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct CharacterJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub id: String,
    #[serde(rename = "volumeId")]
    pub volume_id: i64,
    pub name: String,
    pub identity: String,
    pub arc: String,
    #[serde(rename = "activeStatus")]
    pub active_status: String,
    #[serde(rename = "snapshotKind")]
    pub snapshot_kind: Option<String>,
    #[serde(rename = "snapshotContent")]
    pub snapshot_content: Option<String>,
    #[serde(rename = "snapshotSourceRefs")]
    pub snapshot_source_refs: Option<String>,
    #[serde(rename = "snapshotUpdatedAt")]
    pub snapshot_updated_at: Option<String>,
    #[serde(rename = "reactivationSnapshot")]
    pub reactivation_snapshot: Option<String>,
    #[serde(rename = "reactivationSnapshotAt")]
    pub reactivation_snapshot_at: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 角色列表 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct CharacterListJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    pub characters: Vec<CharacterJson>,
}

fn to_json(character: &Character) -> CharacterJson {
    CharacterJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        id: character.id.clone(),
        volume_id: character.volume_id,
        name: character.name.clone(),
        identity: character.identity.clone(),
        arc: character.arc.clone(),
        active_status: character.active_status.as_str().to_string(),
        snapshot_kind: character.snapshot_kind.map(|k| k.as_str().to_string()),
        snapshot_content: character.snapshot_content.clone(),
        snapshot_source_refs: character.snapshot_source_refs.clone(),
        snapshot_updated_at: character.snapshot_updated_at.clone(),
        reactivation_snapshot: character.reactivation_snapshot.clone(),
        reactivation_snapshot_at: character.reactivation_snapshot_at.clone(),
        created_at: character.created_at.clone(),
        updated_at: character.updated_at.clone(),
    }
}

/// 渲染单个角色（人读格式）。
pub fn render_character(character: &Character) {
    println!("角色：{}", character.id);
    println!("  姓名：{}", character.name);
    println!("  卷：{}", character.volume_id);
    if !character.identity.is_empty() {
        println!("  身份：{}", character.identity);
    }
    if !character.arc.is_empty() {
        println!("  弧光：{}", character.arc);
    }
    println!("  活跃状态：{}", character.active_status.as_str());
    if let Some(ref kind) = character.snapshot_kind {
        println!("  快照来源：{}", kind.as_str());
    }
    if let Some(ref content) = character.snapshot_content {
        println!("  当前快照：{}", content);
    }
    if let Some(ref refs) = character.snapshot_source_refs {
        println!("  快照 sourceRefs：{}", refs);
    }
    if let Some(ref snapshot) = character.reactivation_snapshot {
        println!("  重激活快照：{}", snapshot);
    }
}

/// 渲染角色列表（人读表格格式）。
pub fn render_character_list(characters: &[Character]) {
    if characters.is_empty() {
        println!("无角色。");
        return;
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "姓名", "卷", "活跃状态", "身份"]);

    for character in characters {
        let identity = if character.identity.is_empty() {
            "-"
        } else {
            &character.identity
        };
        table.add_row(vec![
            &character.id,
            &character.name,
            &character.volume_id.to_string(),
            character.active_status.as_str(),
            identity,
        ]);
    }

    println!("{}", table);
}

/// 渲染单个角色（JSON 格式）。
pub fn render_character_json(character: &Character) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&to_json(character))?);
    Ok(())
}

/// 渲染角色列表（JSON 格式）。
pub fn render_character_list_json(characters: &[Character]) -> Result<(), serde_json::Error> {
    let json = CharacterListJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        characters: characters.iter().map(to_json).collect(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
