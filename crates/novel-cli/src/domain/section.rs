// domain/section.rs
// 设定分层与滚动规划：Section（小节）实体。
//
// Section 是事件下的 context 分组单元，不单独做最终收束判定。

use serde::{Deserialize, Serialize};

/// 小节实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    /// 小节 ID（格式：sec-<seq>，全局三位序号）
    pub id: String,
    /// 所属事件 ID
    pub event_id: String,
    /// 标题
    pub title: String,
    /// 地图/地点
    pub map: Option<String>,
    /// 阶段
    pub phase: Option<String>,
    /// 时间
    pub time: Option<String>,
    /// 场景意图
    pub scene_intent: Option<String>,
    /// 可选主线节拍（主线节点 ID）
    pub mainplot_beat: Option<String>,
    /// 创建时间（ISO 8601 格式）
    pub created_at: String,
    /// 更新时间（ISO 8601 格式）
    pub updated_at: String,
}

impl Section {
    /// 创建新的 Section 实例。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        event_id: String,
        title: String,
        map: Option<String>,
        phase: Option<String>,
        time: Option<String>,
        scene_intent: Option<String>,
        mainplot_beat: Option<String>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            event_id,
            title,
            map,
            phase,
            time,
            scene_intent,
            mainplot_beat,
            created_at,
            updated_at,
        }
    }
}
