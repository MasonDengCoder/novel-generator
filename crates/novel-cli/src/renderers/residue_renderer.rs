// residue_renderer 模块：残余输出渲染。

use crate::repositories::residue_repository::{Residue, ResidueWithContent};
use crate::storage::connection::CURRENT_SCHEMA_VERSION;
use schemars::JsonSchema;
use serde::Serialize;

/// 残余写入 JSON 输出结构（不含正文，仅元数据）。
#[derive(Debug, Serialize, JsonSchema)]
pub struct ResidueWriteJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "contentHash")]
    pub content_hash: String,
    #[serde(rename = "wordCount")]
    pub word_count: i64,
    #[serde(rename = "isEmpty")]
    pub is_empty: bool,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 残余 JSON 输出结构。
#[derive(Debug, Serialize, JsonSchema)]
pub struct ResidueJson {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "contentHash")]
    pub content_hash: String,
    #[serde(rename = "wordCount")]
    pub word_count: i64,
    #[serde(rename = "isEmpty")]
    pub is_empty: bool,
    pub content: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// 渲染残余（人读格式）。
pub fn render_residue(residue: &ResidueWithContent) {
    println!("残余：{}", residue.chapter_id);
    println!("  字数：{}", residue.word_count);
    println!("  状态：{}", if residue.is_empty { "显式为空" } else { "已写入" });
    if residue.is_empty {
        println!("  内容：（空）");
    } else {
        println!("  内容：");
        println!("{}", residue.content);
    }
    println!("  更新时间：{}", residue.updated_at);
}

/// 渲染残余（JSON 格式，get 用，含正文）。
pub fn render_residue_json(residue: &ResidueWithContent) -> Result<(), serde_json::Error> {
    let json = ResidueJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        chapter_id: residue.chapter_id.clone(),
        content_hash: residue.content_hash.clone(),
        word_count: residue.word_count,
        is_empty: residue.is_empty,
        content: residue.content.clone(),
        created_at: residue.created_at.clone(),
        updated_at: residue.updated_at.clone(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}

/// 渲染残余写入结果（人读格式）。
pub fn render_residue_write(residue: &Residue) {
    println!("✓ 残余已{}", if residue.is_empty { "标记为空" } else { "写入" });
    println!("  章节：{}", residue.chapter_id);
    println!("  字数：{}", residue.word_count);
}

/// 渲染残余写入结果（JSON 格式，write 用，不含正文）。
pub fn render_residue_write_json(residue: &Residue) -> Result<(), serde_json::Error> {
    let json = ResidueWriteJson {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        chapter_id: residue.chapter_id.clone(),
        content_hash: residue.content_hash.clone(),
        word_count: residue.word_count,
        is_empty: residue.is_empty,
        updated_at: residue.updated_at.clone(),
    };
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
