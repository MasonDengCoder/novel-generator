//! 契约文档生成器（slice 04 full-contract-generation）。
//!
//! 把三个类型化契约源合并为完整、机器可验证的契约清单（contract manifest）：
//! - 命令契约注册表 `REGISTRY`（`super::register_contracts()`）——命令语义唯一来源；
//! - clap 命令树（`crate::commands::build_cli()`）——命令语法唯一来源；
//! - `ErrorCatalog`（`crate::errors::ErrorCatalog`）——错误 ID/类别/退出码唯一来源。
//!
//! 产物：
//! - `build_manifest()` → `ContractManifest`，可序列化为 JSON，供 AI/外部消费者机器消费；
//! - `render_markdown()` → 人读 Markdown 命令参考。
//!
//! 边界（CLAUDE.md §6）：本模块只读上述三个类型化源，不访问 storage / repository /
//! services，不读 SQLite / `.novel/content`。生成产物是派生物（derived artifact），
//! 权威语义仍以 `contracts/cli/` 契约为准。

use serde::Serialize;

use super::{register_contracts, CommandContract, OutputContract};
use crate::errors::{ErrorCatalog, ErrorEntry};

/// 契约清单 schemaVersion。清单结构变更时递增。
pub const MANIFEST_SCHEMA_VERSION: &str = "contract-manifest/v1";

/// 生成器标识，写入清单以便追溯来源。
pub const GENERATOR_ID: &str = "novel-cli contract-gen (slice 04 full-contract-generation)";

/// 顶层契约清单。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractManifest {
    pub schema_version: String,
    pub generator: &'static str,
    pub command_count: usize,
    pub commands: Vec<CommandEntry>,
    pub error_catalog: Vec<ErrorEntryView>,
}

/// 单条命令的完整契约视图。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandEntry {
    /// 完整命令路径（不含 `novel`），与 clap 叶子命令一一对应。
    pub command_path: String,
    /// 由 clap 派生的命令语法（如 `novel chapter create <TITLE> [OPTIONS]`）。
    pub syntax: String,
    /// clap 命令 about 短说明。
    pub about: String,
    /// 命令契约注册表的语义摘要。
    pub summary: String,
    /// 语义输入槽位。
    pub inputs: Vec<InputView>,
    /// 输出形态。
    pub outputs: Vec<OutputView>,
    /// 可返回错误（从 ErrorCatalog 解析出类别/退出码/说明）。
    pub errors: Vec<ErrorView>,
    /// 适用的状态机/guard 稳定引用。
    pub guards: Vec<String>,
    /// 位置参数。
    pub positional_args: Vec<PositionalArgView>,
    /// 选项（含 flag 与取值选项）。
    pub options: Vec<OptionArgView>,
}

/// 语义输入槽位视图。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InputView {
    pub slot: String,
    pub constraint: String,
}

/// 输出形态视图。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputView {
    /// `json_schema` | `human_readable` | `silent_success`
    pub kind: &'static str,
    /// 仅 `json_schema` 时存在：引用 `contracts/cli/json-schemas/<schema>.json`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
}

/// 错误视图（从 ErrorCatalog 解析）。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorView {
    pub id: String,
    pub category: String,
    pub exit_code: i32,
    pub message: String,
    pub retryable: bool,
}

/// 位置参数视图。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionalArgView {
    /// clap arg id（如 `title`）。
    pub name: String,
    /// 渲染语法（如 `<TITLE>` / `[PATH]`）。
    pub syntax: String,
    pub required: bool,
    pub help: String,
}

/// 选项视图。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionArgView {
    /// 渲染语法（如 `--json` / `--volume <VOLUME_ID>`）。
    pub syntax: String,
    pub required: bool,
    pub takes_value: bool,
    pub help: String,
}

/// 错误目录条目视图。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorEntryView {
    pub id: String,
    pub category: String,
    pub exit_code: i32,
    pub message: String,
    pub retryable: bool,
}

/// 构建完整契约清单：合并注册表语义 + clap 语法 + 错误目录。
pub fn build_manifest() -> ContractManifest {
    let root = crate::commands::build_cli();
    let contracts = register_contracts();

    let commands: Vec<CommandEntry> = contracts
        .iter()
        .map(|c| build_command_entry(&root, c))
        .collect();

    let error_catalog: Vec<ErrorEntryView> = ErrorCatalog::ENTRIES.iter().map(error_view).collect();

    ContractManifest {
        schema_version: MANIFEST_SCHEMA_VERSION.to_string(),
        generator: GENERATOR_ID,
        command_count: commands.len(),
        commands,
        error_catalog,
    }
}

/// 在 clap 树中按路径定位叶子命令。
fn find_leaf<'a>(root: &'a clap::Command, path: &str) -> Option<&'a clap::Command> {
    let mut cur = root;
    for part in path.split_whitespace() {
        cur = cur.find_subcommand(part)?;
    }
    Some(cur)
}

/// 由 clap 参数重建单行语法（plain，无 ANSI）。
fn render_syntax(path: &str, leaf: &clap::Command) -> String {
    let mut positionals: Vec<String> = Vec::new();
    let mut has_options = false;
    for arg in leaf.get_arguments() {
        let long = arg.get_long();
        let short = arg.get_short();
        // 过滤 clap 自动注入的通用选项。
        if long == Some("help") || long == Some("version") {
            continue;
        }
        if long.is_some() || short.is_some() {
            has_options = true;
        } else {
            positionals.push(arg_syntax(arg));
        }
    }
    let mut s = format!("novel {path}");
    for p in &positionals {
        s.push(' ');
        s.push_str(p);
    }
    if has_options {
        s.push_str(" [OPTIONS]");
    }
    s
}

/// 自建 arg 语法渲染（plain）。不依赖 clap 的 `Arg::Display`（后者在未完成 build 的
/// Command 树上会因 `num_vals` 未推导而 panic）。
fn arg_syntax(arg: &clap::Arg) -> String {
    let long = arg.get_long();
    let short = arg.get_short();
    let is_option = long.is_some() || short.is_some();

    let mut s = String::new();
    if let Some(sh) = short {
        s.push_str(&format!("-{sh}"));
        if long.is_some() {
            s.push_str(", ");
        }
    }
    if let Some(l) = long {
        s.push_str(&format!("--{l}"));
    }

    let value_names: Vec<&str> = arg
        .get_value_names()
        .map(|ns| ns.iter().map(|n| n.as_str()).collect())
        .unwrap_or_else(|| vec![arg.get_id().as_str()]);
    let joined = value_names.join(" ");

    if is_option {
        if arg.get_action().takes_values() && !joined.is_empty() {
            s.push_str(&format!(" <{joined}>"));
        }
    } else if !joined.is_empty() {
        if arg.is_required_set() {
            s.push_str(&format!("<{joined}>"));
        } else {
            s.push_str(&format!("[{joined}]"));
        }
    }
    s
}

fn build_command_entry(root: &clap::Command, c: &CommandContract) -> CommandEntry {
    let leaf = find_leaf(root, c.command_path)
        .unwrap_or_else(|| panic!("clap 树中找不到叶子命令: {}", c.command_path));

    let about = leaf.get_about().map(|s| s.to_string()).unwrap_or_default();

    let inputs = c
        .inputs
        .iter()
        .map(|i| InputView {
            slot: i.slot.to_string(),
            constraint: i.constraint.to_string(),
        })
        .collect();

    let outputs = c.outputs.iter().map(output_view).collect();

    let errors = c.errors.iter().map(|e| error_view_by_id(e.as_str())).collect();

    let guards = c.guard.iter().map(|g| g.target.to_string()).collect();

    let mut positional_args = Vec::new();
    let mut options = Vec::new();
    for arg in leaf.get_arguments() {
        let long = arg.get_long();
        let short = arg.get_short();
        if long == Some("help") || long == Some("version") {
            continue;
        }
        let help = arg.get_help().map(|s| s.to_string()).unwrap_or_default();
        if long.is_some() || short.is_some() {
            options.push(OptionArgView {
                syntax: arg_syntax(arg),
                required: arg.is_required_set(),
                takes_value: arg.get_action().takes_values(),
                help,
            });
        } else {
            positional_args.push(PositionalArgView {
                name: arg.get_id().as_str().to_string(),
                syntax: arg_syntax(arg),
                required: arg.is_required_set(),
                help,
            });
        }
    }

    CommandEntry {
        command_path: c.command_path.to_string(),
        syntax: render_syntax(c.command_path, leaf),
        about,
        summary: c.summary.to_string(),
        inputs,
        outputs,
        errors,
        guards,
        positional_args,
        options,
    }
}

fn output_view(o: &OutputContract) -> OutputView {
    match o {
        OutputContract::JsonSchema(s) => OutputView {
            kind: "json_schema",
            schema: Some(s.to_string()),
        },
        OutputContract::HumanReadable => OutputView {
            kind: "human_readable",
            schema: None,
        },
        OutputContract::SilentSuccess => OutputView {
            kind: "silent_success",
            schema: None,
        },
    }
}

fn error_view(entry: &ErrorEntry) -> ErrorEntryView {
    ErrorEntryView {
        id: entry.id.to_string(),
        category: entry.category.as_str().to_string(),
        exit_code: entry.exit_code(),
        message: entry.message_hint.to_string(),
        retryable: entry.retryable,
    }
}

fn error_view_by_id(id: &str) -> ErrorView {
    let entry = ErrorCatalog::get(id)
        .unwrap_or_else(|| panic!("错误 ID 未登记于 ErrorCatalog: {id}"));
    ErrorView {
        id: id.to_string(),
        category: entry.category.as_str().to_string(),
        exit_code: entry.exit_code(),
        message: entry.message_hint.to_string(),
        retryable: entry.retryable,
    }
}

/// 渲染 Markdown 命令参考（人读 + AI 可读）。
pub fn render_markdown(m: &ContractManifest) -> String {
    let mut out = String::new();
    out.push_str("# novel CLI 命令参考（自动生成）\n\n");
    out.push_str("> 本文件由 `contract-gen markdown` 自动生成，来源：命令契约注册表 + clap 语法树 + ErrorCatalog。\n");
    out.push_str("> 请勿手工编辑；权威语义契约以 `contracts/cli/commands.md` 为准。\n");
    out.push_str(&format!(
        "> schemaVersion: {} · 命令总数：{}\n\n",
        m.schema_version, m.command_count
    ));

    // 命令索引（按顶层命令分组）。
    out.push_str("## 命令索引\n\n");
    for group in groups(m) {
        let label = group;
        let anchor = label.replace(' ', "-");
        out.push_str(&format!("- [{label}](#{anchor})\n"));
    }
    out.push('\n');

    for group in groups(m) {
        out.push_str("---\n\n");
        out.push_str(&format!("## {group}\n\n"));
        for entry in m.commands.iter().filter(|e| top_level(&e.command_path) == group) {
            render_command_markdown(&mut out, entry);
        }
    }

    out
}

fn top_level(path: &str) -> &str {
    path.split_whitespace().next().unwrap_or(path)
}

fn groups(m: &ContractManifest) -> Vec<&str> {
    let mut seen: Vec<&str> = Vec::new();
    for e in &m.commands {
        let g = top_level(&e.command_path);
        if !seen.contains(&g) {
            seen.push(g);
        }
    }
    seen
}

fn render_command_markdown(out: &mut String, e: &CommandEntry) {
    out.push_str(&format!("### `{}`\n\n", e.syntax));
    out.push_str(&format!("{}\n\n", e.summary));

    if !e.positional_args.is_empty() || !e.options.is_empty() {
        out.push_str("**参数**\n\n");
        out.push_str("| 参数 | 必填 | 说明 |\n|---|---|---|\n");
        for p in &e.positional_args {
            out.push_str(&format!(
                "| `{}` | {} | {} |\n",
                p.syntax,
                if p.required { "是" } else { "否" },
                p.help
            ));
        }
        for o in &e.options {
            out.push_str(&format!(
                "| `{}` | {} | {} |\n",
                o.syntax,
                if o.required { "是" } else { "否" },
                o.help
            ));
        }
        out.push('\n');
    }

    if !e.outputs.is_empty() {
        let rendered: Vec<String> = e
            .outputs
            .iter()
            .map(|o| match o {
                OutputView {
                    kind,
                    schema: Some(s),
                } => format!("`{kind}`: `{s}`"),
                OutputView { kind, schema: None } => format!("`{kind}`"),
            })
            .collect();
        out.push_str(&format!("**输出**：{}\n\n", rendered.join(" · ")));
    }

    if !e.errors.is_empty() {
        let rendered: Vec<String> = e
            .errors
            .iter()
            .map(|er| format!("`{}`（{}，exit {}）", er.id, er.category, er.exit_code))
            .collect();
        out.push_str(&format!("**可能错误**：{}\n\n", rendered.join(" · ")));
    }

    out.push_str(&format!(
        "**守卫**：{}\n\n",
        if e.guards.is_empty() {
            "（无）".to_string()
        } else {
            e.guards.join(" · ")
        }
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 清单命令数 = 注册表命令数 = clap 叶子命令数。
    #[test]
    fn manifest_covers_all_leaf_commands() {
        let manifest = build_manifest();
        assert_eq!(manifest.command_count, register_contracts().len());
        assert_eq!(manifest.command_count, 46);
        // 每个注册表命令都在清单中，且无重复 command_path。
        let mut paths: Vec<&str> = manifest
            .commands
            .iter()
            .map(|c| c.command_path.as_str())
            .collect();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), manifest.command_count, "清单含重复命令路径");
    }

    /// 每条命令的错误都能在清单错误目录中找到（交叉引用完整）。
    #[test]
    fn manifest_errors_reference_catalog() {
        let manifest = build_manifest();
        let catalog_ids: Vec<&str> = manifest
            .error_catalog
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        for cmd in &manifest.commands {
            for err in &cmd.errors {
                assert!(
                    catalog_ids.contains(&err.id.as_str()),
                    "命令 {} 引用错误 {} 不在清单错误目录中",
                    cmd.command_path,
                    err.id
                );
            }
        }
    }

    /// Markdown 参考覆盖全部 46 条命令路径。
    #[test]
    fn markdown_contains_all_commands() {
        let manifest = build_manifest();
        let md = render_markdown(&manifest);
        for cmd in &manifest.commands {
            assert!(
                md.contains(&format!("### `{}`", cmd.syntax)),
                "Markdown 缺少命令语法: {}",
                cmd.syntax
            );
        }
    }

    /// 漂移检测：当前契约源（注册表 + clap + ErrorCatalog）生成的清单必须与已提交的
    /// `contract-manifest.json` 一致。不一致时运行 `contract-gen json --out` 重新生成。
    #[test]
    fn manifest_matches_committed_golden() {
        let generated = serde_json::to_value(build_manifest()).unwrap();
        let committed: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../contracts/cli/generated/contract-manifest.json"
        ))
        .unwrap();
        assert_eq!(
            generated, committed,
            "契约清单漂移：运行 `contract-gen json --out contracts/cli/generated/contract-manifest.json` 重新生成。"
        );
    }
}
