// domain/character.rs
// 设定分层与滚动规划：Character（角色）实体与活跃状态机。
//
// Character 是跨卷持久实体：记录身份、弧光、活跃状态与快照。
// 活跃状态机：active（活跃）↔ dormant（沉眠），双向转换；
// dormant 角色须在封卷前登记重激活快照（reactivation_snapshot）。

use serde::{Deserialize, Serialize};

/// 角色活跃状态枚举（状态机：active ↔ dormant）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CharacterActiveStatus {
    Active,
    Dormant,
}

impl CharacterActiveStatus {
    /// 从字符串解析角色活跃状态。
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "active" => Some(Self::Active),
            "dormant" => Some(Self::Dormant),
            _ => None,
        }
    }

    /// 转换为字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Dormant => "dormant",
        }
    }

    /// 检查是否可以转换到目标状态（双向转换，禁止原地转换）。
    pub fn can_transition_to(&self, target: CharacterActiveStatus) -> bool {
        *self != target
    }
}

/// 快照来源标记枚举（derived 确定性派生 / inferred 外部推理登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SnapshotKind {
    Derived,
    Inferred,
}

impl SnapshotKind {
    /// 从字符串解析快照来源标记。
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "derived" => Some(Self::Derived),
            "inferred" => Some(Self::Inferred),
            _ => None,
        }
    }

    /// 转换为字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Derived => "derived",
            Self::Inferred => "inferred",
        }
    }
}

/// 角色实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Character {
    /// 角色 ID（格式：ch-<seq>，全局三位序号）
    pub id: String,
    /// 当前所属卷 ID
    pub volume_id: i64,
    /// 姓名
    pub name: String,
    /// 身份/定位
    pub identity: String,
    /// 角色弧光
    pub arc: String,
    /// 活跃状态
    pub active_status: CharacterActiveStatus,
    /// 当前快照来源标记（derived/inferred）
    pub snapshot_kind: Option<SnapshotKind>,
    /// 当前快照内容（心理/关系/资源/局面）
    pub snapshot_content: Option<String>,
    /// 当前快照 sourceRefs
    pub snapshot_source_refs: Option<String>,
    /// 当前快照更新时间（ISO 8601 格式）
    pub snapshot_updated_at: Option<String>,
    /// dormant 角色的重激活快照
    pub reactivation_snapshot: Option<String>,
    /// 重激活快照登记时间（ISO 8601 格式）
    pub reactivation_snapshot_at: Option<String>,
    /// 创建时间（ISO 8601 格式）
    pub created_at: String,
    /// 更新时间（ISO 8601 格式）
    pub updated_at: String,
}

impl Character {
    /// 创建新的 Character 实例。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        volume_id: i64,
        name: String,
        identity: String,
        arc: String,
        active_status: CharacterActiveStatus,
        snapshot_kind: Option<SnapshotKind>,
        snapshot_content: Option<String>,
        snapshot_source_refs: Option<String>,
        snapshot_updated_at: Option<String>,
        reactivation_snapshot: Option<String>,
        reactivation_snapshot_at: Option<String>,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            volume_id,
            name,
            identity,
            arc,
            active_status,
            snapshot_kind,
            snapshot_content,
            snapshot_source_refs,
            snapshot_updated_at,
            reactivation_snapshot,
            reactivation_snapshot_at,
            created_at,
            updated_at,
        }
    }
}
