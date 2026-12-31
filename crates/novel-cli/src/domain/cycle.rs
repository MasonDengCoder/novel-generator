// domain/cycle.rs
// 创作周期（creation cycle）：世界级生命周期实体与状态机。
//
// 创作周期是全书最顶层的生命周期，五阶段线性推进：
//   genesis（开天）→ weaving（编织）→ operation（运行）→ finalization（封典）→ complete（完成）
//
// 推进规则（docs/设计亮点-状态机与门禁体系.md §5）：
// - 开天→编织：简介、四极设定文档与最小强制限定规则集已登记或导入。
// - 编织→运行：主线、分卷、卷目标、章节占位已生成，主线冻结。
// - 运行→封典：所有卷已归档。
// - 封典→完成：终检返回 PASS。

use serde::{Deserialize, Serialize};

/// 创作周期阶段枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CyclePhase {
    /// 开天：世界基础设定与四极边界建立。
    Genesis,
    /// 编织：主线、分卷、卷目标、章节占位生成。
    Weaving,
    /// 运行：逐章写作、验证与推进。
    Operation,
    /// 封典：全书终检与最终归档。
    Finalization,
    /// 完成：全周期完成（终态）。
    Complete,
}

impl CyclePhase {
    /// 从字符串解析阶段。
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "genesis" => Some(Self::Genesis),
            "weaving" => Some(Self::Weaving),
            "operation" => Some(Self::Operation),
            "finalization" => Some(Self::Finalization),
            "complete" => Some(Self::Complete),
            _ => None,
        }
    }

    /// 转换为字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Genesis => "genesis",
            Self::Weaving => "weaving",
            Self::Operation => "operation",
            Self::Finalization => "finalization",
            Self::Complete => "complete",
        }
    }

    /// 人读中文标签。
    pub fn label(&self) -> &'static str {
        match self {
            Self::Genesis => "开天",
            Self::Weaving => "编织",
            Self::Operation => "运行",
            Self::Finalization => "封典",
            Self::Complete => "完成",
        }
    }

    /// 是否终态。
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Complete)
    }

    /// 下一个阶段（终态无后继）。
    pub fn next(&self) -> Option<Self> {
        match self {
            Self::Genesis => Some(Self::Weaving),
            Self::Weaving => Some(Self::Operation),
            Self::Operation => Some(Self::Finalization),
            Self::Finalization => Some(Self::Complete),
            Self::Complete => None,
        }
    }
}

/// 创作周期实体（单行，id=1）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreationCycle {
    /// 当前阶段。
    pub phase: CyclePhase,
    /// 更新时间（ISO 8601 格式）。
    pub updated_at: String,
}

impl CreationCycle {
    pub fn new(phase: CyclePhase, updated_at: String) -> Self {
        Self { phase, updated_at }
    }
}
