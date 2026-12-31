// phase_log_service 模块：四相日志写入/查询用例。

use crate::errors::CliError;
use crate::repositories::phase_log_repository::{self, PhaseLog};
use crate::storage::chapters;
use crate::storage::connection::open_existing_at;
use std::path::Path;

/// 新增一条四相日志。
pub fn add(
    target: &Path,
    chapter_id: &str,
    phase: &str,
    dimension: &str,
    note: &str,
) -> Result<PhaseLog, CliError> {
    let conn = open_existing_at(target)?;

    // 校验章节存在 + 卷未 archived。
    chapters::get_chapter(&conn, chapter_id)?;
    crate::validators::guards::volume_freeze_guard::ensure_chapter_volume_not_archived(
        &conn, chapter_id,
    )?;

    // 校验四相维度。
    if !phase_log_repository::DIMENSIONS.contains(&dimension) {
        return Err(CliError::usage(format!(
            "四相维度无效：{}，必须为 setting、mainplot、emergence 或 pacing",
            dimension
        )));
    }

    phase_log_repository::add(&conn, chapter_id, phase, dimension, note)
}

/// 列出章节的四相日志。
pub fn list(target: &Path, chapter_id: &str) -> Result<Vec<PhaseLog>, CliError> {
    let conn = open_existing_at(target)?;
    chapters::get_chapter(&conn, chapter_id)?;
    phase_log_repository::list(&conn, chapter_id)
}
