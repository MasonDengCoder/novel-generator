// residue_service 模块：残余写入/读取用例。

use crate::errors::CliError;
use crate::repositories::residue_repository::{self, Residue, ResidueWithContent};
use crate::storage::chapters;
use crate::storage::connection::open_existing_at;
use std::path::Path;

/// 校验章节可写残余（存在、未 approved、卷未 archived）。
fn ensure_writable(conn: &rusqlite::Connection, chapter_id: &str) -> Result<(), CliError> {
    let chapter = chapters::get_chapter(conn, chapter_id)?;
    if chapter.status == "approved" {
        return Err(CliError::precondition_blocked(format!(
            "章节 {} 已 approved，残余不可再修改。",
            chapter_id
        )));
    }
    crate::validators::guards::volume_freeze_guard::ensure_chapter_volume_not_archived(
        conn, chapter_id,
    )?;
    Ok(())
}

/// 写入残余正文。
pub fn write(target: &Path, chapter_id: &str, content: &str) -> Result<Residue, CliError> {
    let conn = open_existing_at(target)?;
    let novel_dir = target.join(".novel");
    ensure_writable(&conn, chapter_id)?;
    residue_repository::write_content(&conn, &novel_dir, chapter_id, content)
}

/// 显式标记残余为空。
pub fn mark_empty(target: &Path, chapter_id: &str) -> Result<Residue, CliError> {
    let conn = open_existing_at(target)?;
    let novel_dir = target.join(".novel");
    ensure_writable(&conn, chapter_id)?;
    residue_repository::mark_empty(&conn, &novel_dir, chapter_id)
}

/// 读取残余（含正文，hash 检测）。
pub fn get(target: &Path, chapter_id: &str) -> Result<ResidueWithContent, CliError> {
    let conn = open_existing_at(target)?;
    let novel_dir = target.join(".novel");
    // 校验章节存在。
    chapters::get_chapter(&conn, chapter_id)?;
    residue_repository::get(&conn, &novel_dir, chapter_id)
}
