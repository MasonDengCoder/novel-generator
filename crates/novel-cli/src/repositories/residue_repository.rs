// residue_repository 模块：残余 CRUD（文件 + SQLite 索引混合策略，同 chapters 的 hash 检测）。

use crate::errors::CliError;
use crate::storage::file_ops;
use crate::validators::chapter_validator;
use rusqlite::Connection;
use std::path::Path;

/// 残余元数据。
#[derive(Debug, Clone)]
pub struct Residue {
    pub chapter_id: String,
    pub content_hash: String,
    pub word_count: i64,
    pub is_empty: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// 残余元数据 + 正文内容（get 用）。
#[derive(Debug, Clone)]
pub struct ResidueWithContent {
    pub chapter_id: String,
    pub content_hash: String,
    pub word_count: i64,
    pub is_empty: bool,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

fn now_timestamp() -> Result<String, CliError> {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))
}

/// 残余文件路径（.novel/content/residues/<chapter-id>.md）。
pub fn residue_path(novel_dir: &Path, chapter_id: &str) -> std::path::PathBuf {
    novel_dir
        .join("content")
        .join("residues")
        .join(format!("{}.md", chapter_id))
}

/// 查询残余行（无行返回 None）。
pub fn get_row(conn: &Connection, chapter_id: &str) -> Result<Option<Residue>, CliError> {
    let mut stmt = conn
        .prepare(
            "SELECT chapter_id, content_hash, word_count, is_empty, created_at, updated_at \
             FROM residues WHERE chapter_id = ?1",
        )
        .map_err(|e| CliError::storage(format!("准备查询残余失败：{}", e)))?;

    match stmt.query_row([chapter_id], |r| {
        Ok(Residue {
            chapter_id: r.get(0)?,
            content_hash: r.get(1)?,
            word_count: r.get(2)?,
            is_empty: r.get::<_, i64>(3)? != 0,
            created_at: r.get(4)?,
            updated_at: r.get(5)?,
        })
    }) {
        Ok(residue) => Ok(Some(residue)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(CliError::storage(format!("查询残余失败：{}", e))),
    }
}

/// 残余是否存在（用于 review 门禁：残余已写入或显式为空均算存在）。
pub fn exists(conn: &Connection, chapter_id: &str) -> Result<bool, CliError> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM residues WHERE chapter_id = ?1",
            [chapter_id],
            |r| r.get(0),
        )
        .map_err(|e| CliError::storage(format!("查询残余是否存在失败：{}", e)))?;
    Ok(count > 0)
}

/// UPSERT 残余索引（内部）。
fn upsert(
    conn: &Connection,
    chapter_id: &str,
    content_hash: &str,
    word_count: i64,
    is_empty: bool,
    timestamp: &str,
) -> Result<(), CliError> {
    conn.execute(
        "INSERT INTO residues (chapter_id, content_hash, word_count, is_empty, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?5) \
         ON CONFLICT(chapter_id) DO UPDATE SET content_hash = ?2, word_count = ?3, is_empty = ?4, updated_at = ?5",
        rusqlite::params![chapter_id, content_hash, word_count, is_empty as i64, timestamp],
    )
    .map_err(|e| CliError::storage(format!("写入残余索引失败：{}", e)))?;
    Ok(())
}

/// 写入残余正文（--content）：写 temp → 原子替换文件 → UPSERT 索引（is_empty=0）。
pub fn write_content(
    conn: &Connection,
    novel_dir: &Path,
    chapter_id: &str,
    content: &str,
) -> Result<Residue, CliError> {
    let hash = chapter_validator::calculate_content_hash(content);
    let word_count = chapter_validator::calculate_word_count(content) as i64;
    let timestamp = now_timestamp()?;

    // 写临时文件 + 原子替换（atomic_replace 会创建目标目录）。
    let temp_path = file_ops::write_temp_file(novel_dir, content, "md")?;
    let target_path = residue_path(novel_dir, chapter_id);
    if let Err(e) = file_ops::atomic_replace(&temp_path, &target_path) {
        file_ops::cleanup_temp_file(&temp_path);
        return Err(e);
    }

    upsert(conn, chapter_id, &hash, word_count, false, &timestamp)?;

    Ok(Residue {
        chapter_id: chapter_id.to_string(),
        content_hash: hash,
        word_count,
        is_empty: false,
        created_at: timestamp.clone(),
        updated_at: timestamp,
    })
}

/// 显式标记残余为空（--empty）：移除旧文件 + UPSERT（is_empty=1，空内容 hash）。
pub fn mark_empty(
    conn: &Connection,
    novel_dir: &Path,
    chapter_id: &str,
) -> Result<Residue, CliError> {
    let hash = chapter_validator::calculate_content_hash("");
    let timestamp = now_timestamp()?;

    let target_path = residue_path(novel_dir, chapter_id);
    if target_path.exists() {
        std::fs::remove_file(&target_path)
            .map_err(|e| CliError::storage(format!("移除旧残余文件失败：{}", e)))?;
    }

    upsert(conn, chapter_id, &hash, 0, true, &timestamp)?;

    Ok(Residue {
        chapter_id: chapter_id.to_string(),
        content_hash: hash,
        word_count: 0,
        is_empty: true,
        created_at: timestamp.clone(),
        updated_at: timestamp,
    })
}

/// 读取残余（含正文内容，hash 检测外部修改）。
pub fn get(
    conn: &Connection,
    novel_dir: &Path,
    chapter_id: &str,
) -> Result<ResidueWithContent, CliError> {
    let residue = get_row(conn, chapter_id)?.ok_or_else(|| {
        CliError::residue_not_found(format!("章节 {} 尚无残余记录", chapter_id))
    })?;

    let content = if residue.is_empty {
        String::new()
    } else {
        let path = residue_path(novel_dir, chapter_id);
        let content = std::fs::read_to_string(&path)
            .map_err(|e| CliError::file_not_found(format!("残余文件不存在：{} - {}", path.display(), e)))?;
        let actual_hash = chapter_validator::calculate_content_hash(&content);
        if actual_hash != residue.content_hash {
            return Err(CliError::content_modified_externally(format!(
                "章节 {} 的残余已被外部修改，请重新运行 `novel residue write {} --content <file>`。",
                chapter_id, chapter_id
            )));
        }
        content
    };

    Ok(ResidueWithContent {
        chapter_id: residue.chapter_id,
        content_hash: residue.content_hash,
        word_count: residue.word_count,
        is_empty: residue.is_empty,
        content,
        created_at: residue.created_at,
        updated_at: residue.updated_at,
    })
}
