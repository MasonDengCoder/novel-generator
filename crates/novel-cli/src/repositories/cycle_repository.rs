// cycle_repository 模块：封装创作周期（单行表）读取与阶段更新。
//
// 职责（CLAUDE.md §6）：封装 SQL 查询，不做业务判断（门禁判断属 validator/service 层）。

use crate::domain::{CreationCycle, CyclePhase};
use crate::errors::CliError;
use rusqlite::{Connection, params};

fn now_timestamp() -> Result<String, CliError> {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| CliError::storage(format!("格式化时间戳失败：{}", e)))
}

/// 读取创作周期（单行 id=1）。表由 V015 迁移建立并写入种子行。
pub fn get(conn: &Connection) -> Result<CreationCycle, CliError> {
    let (phase_str, updated_at): (String, String) = conn
        .query_row(
            "SELECT phase, updated_at FROM creation_cycle WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| CliError::storage(format!("读取创作周期失败：{}", e)))?;

    let phase = CyclePhase::from_str(&phase_str)
        .unwrap_or(CyclePhase::Genesis);

    Ok(CreationCycle::new(phase, updated_at))
}

/// 更新创作周期阶段（整体替换 phase + updated_at）。
pub fn update_phase(conn: &Connection, phase: CyclePhase) -> Result<(), CliError> {
    let timestamp = now_timestamp()?;
    conn.execute(
        "UPDATE creation_cycle SET phase = ?1, updated_at = ?2 WHERE id = 1",
        params![phase.as_str(), timestamp],
    )
    .map_err(|e| CliError::storage(format!("更新创作周期阶段失败：{}", e)))?;
    Ok(())
}
