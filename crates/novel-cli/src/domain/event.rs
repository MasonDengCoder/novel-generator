// domain/event.rs
// 设定分层与滚动规划：Event（事件）实体与状态机。
//
// Event 是卷内承接卷目标或支线推进的情节单元，需在卷末收束到终态。

use serde::{Deserialize, Serialize};

/// 事件状态枚举（状态机：planned → active → resolved/deferred/converted/failed；
/// 也允许 planned 直接收束到终态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventStatus {
    Planned,
    Active,
    Resolved,
    Deferred,
    Converted,
    Failed,
}

impl EventStatus {
    /// 从字符串解析事件状态。
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "planned" => Some(Self::Planned),
            "active" => Some(Self::Active),
            "resolved" => Some(Self::Resolved),
            "deferred" => Some(Self::Deferred),
            "converted" => Some(Self::Converted),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    /// 转换为字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Active => "active",
            Self::Resolved => "resolved",
            Self::Deferred => "deferred",
            Self::Converted => "converted",
            Self::Failed => "failed",
        }
    }

    /// 是否处于卷末终态（resolved/deferred/converted/failed）。
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Resolved | Self::Deferred | Self::Converted | Self::Failed
        )
    }

    /// 检查是否可以转换到目标状态。
    pub fn can_transition_to(&self, target: EventStatus) -> bool {
        match (self, target) {
            (Self::Planned, Self::Active) => true,
            (Self::Planned, Self::Resolved) => true,
            (Self::Planned, Self::Deferred) => true,
            (Self::Planned, Self::Converted) => true,
            (Self::Planned, Self::Failed) => true,
            (Self::Active, Self::Resolved) => true,
            (Self::Active, Self::Deferred) => true,
            (Self::Active, Self::Converted) => true,
            (Self::Active, Self::Failed) => true,
            _ => false,
        }
    }
}

/// 事件实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// 事件 ID（格式：ev-<seq>，全局三位序号）
    pub id: String,
    /// 卷 ID
    pub volume_id: i64,
    /// 标题
    pub title: String,
    /// 原因
    pub cause: Option<String>,
    /// 预期结果
    pub expected_outcome: Option<String>,
    /// 主线绑定（主线节点 ID，可选）
    pub mainplot_node_id: Option<String>,
    /// 是否主线关键
    pub is_mainplot_critical: bool,
    /// 关联支线（M5 前为自由文本）
    pub related_sideplot: Option<String>,
    /// 当前状态
    pub status: EventStatus,
    /// 后续去向（deferred/converted 必填）
    pub follow_up: Option<String>,
    /// 收束时间（终态时间戳）
    pub resolved_at: Option<String>,
    /// 创建时间（ISO 8601 格式）
    pub created_at: String,
    /// 更新时间（ISO 8601 格式）
    pub updated_at: String,
}

impl Event {
    /// 创建新的 Event 实例。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        volume_id: i64,
        title: String,
        cause: Option<String>,
        expected_outcome: Option<String>,
        mainplot_node_id: Option<String>,
        is_mainplot_critical: bool,
        related_sideplot: Option<String>,
        status: EventStatus,
        follow_up: Option<String>,
        resolved_at: Option<String>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            volume_id,
            title,
            cause,
            expected_outcome,
            mainplot_node_id,
            is_mainplot_critical,
            related_sideplot,
            status,
            follow_up,
            resolved_at,
            created_at,
            updated_at,
        }
    }
}
