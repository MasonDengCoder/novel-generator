// domain/sideplot.rs
// 设定分层与滚动规划：Sideplot（旁门）实体与状态机。
//
// Sideplot 是卷内「可调整的小势」统一实体：支线（subplot）/伏笔（foreshadowing）/
// 爽点（payoff）/读者承诺（promise）四种 kind 共用一张表。
// 状态机：open → planted → advanced → payoff|closed（payoff/closed 为终态）；
// 卷内旁门须在封卷前收束到终态（payoff/closed）。

use serde::{Deserialize, Serialize};

/// 旁门种类枚举（kind）：支线/伏笔/爽点/读者承诺。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SideplotKind {
    /// 支线：次要情节线。
    Subplot,
    /// 伏笔：埋设的线索，等待回收。
    Foreshadowing,
    /// 爽点：情感/爽感兑现点。
    Payoff,
    /// 读者承诺：向读者作出的叙事承诺。
    Promise,
}

impl SideplotKind {
    /// 从字符串解析旁门种类。
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "subplot" => Some(Self::Subplot),
            "foreshadowing" => Some(Self::Foreshadowing),
            "payoff" => Some(Self::Payoff),
            "promise" => Some(Self::Promise),
            _ => None,
        }
    }

    /// 转换为字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Subplot => "subplot",
            Self::Foreshadowing => "foreshadowing",
            Self::Payoff => "payoff",
            Self::Promise => "promise",
        }
    }
}

/// 旁门状态枚举（状态机：open → planted → advanced → payoff|closed）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SideplotStatus {
    /// 已提出：登记旁门。
    Open,
    /// 已埋下/铺设：进入正文。
    Planted,
    /// 已推进：持续发展。
    Advanced,
    /// 已回收/兑现：伏笔揭晓、承诺兑现、爽点引爆（终态）。
    Payoff,
    /// 已收束：支线完结（终态）。
    Closed,
}

impl SideplotStatus {
    /// 从字符串解析旁门状态。
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "open" => Some(Self::Open),
            "planted" => Some(Self::Planted),
            "advanced" => Some(Self::Advanced),
            "payoff" => Some(Self::Payoff),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }

    /// 转换为字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Planted => "planted",
            Self::Advanced => "advanced",
            Self::Payoff => "payoff",
            Self::Closed => "closed",
        }
    }

    /// 是否处于卷末终态（payoff/closed）。
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Payoff | Self::Closed)
    }

    /// 检查是否可以转换到目标状态（open → planted → advanced → payoff|closed；
    /// 允许跳过中间态直接收束；终态不可再转换）。
    pub fn can_transition_to(&self, target: SideplotStatus) -> bool {
        match (self, target) {
            (Self::Open, Self::Planted) => true,
            (Self::Open, Self::Advanced) => true,
            (Self::Open, Self::Payoff) => true,
            (Self::Open, Self::Closed) => true,
            (Self::Planted, Self::Advanced) => true,
            (Self::Planted, Self::Payoff) => true,
            (Self::Planted, Self::Closed) => true,
            (Self::Advanced, Self::Payoff) => true,
            (Self::Advanced, Self::Closed) => true,
            _ => false,
        }
    }
}

/// 旁门实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sideplot {
    /// 旁门 ID（格式：sp-<vol>-<seq>，卷内三位序号）
    pub id: String,
    /// 所属卷 ID
    pub volume_id: i64,
    /// 旁门种类
    pub kind: SideplotKind,
    /// 标题
    pub title: String,
    /// 摘要/内容
    pub summary: String,
    /// 当前状态
    pub status: SideplotStatus,
    /// 创建时间（ISO 8601 格式）
    pub created_at: String,
    /// 更新时间（ISO 8601 格式）
    pub updated_at: String,
}

impl Sideplot {
    /// 创建新的 Sideplot 实例。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        volume_id: i64,
        kind: SideplotKind,
        title: String,
        summary: String,
        status: SideplotStatus,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            volume_id,
            kind,
            title,
            summary,
            status,
            created_at,
            updated_at,
        }
    }
}
