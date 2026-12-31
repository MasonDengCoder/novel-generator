// commands/view.rs
// 世界级只读视图：view summary / entity / graph 命令的参数解析与输出选择。
//
// 职责（CLAUDE.md §6）：参数解析、基础校验（实体类型枚举非法返回退出码 2）、
// 调用 service 层用例、选择渲染器输出。不实现业务规则，不直接访问 storage。

use clap::{Arg, ArgMatches, Command};

use crate::errors::CliError;
use crate::renderers::view_renderer;
use crate::services::view_service;

/// 构建 `novel view` 子命令。
pub fn build() -> Command {
    Command::new("view")
        .about("世界级只读视图（汇总 / 单实体邻域 / 关系图）")
        .subcommand(
            Command::new("summary")
                .about("世界实体计数与状态分布汇总（只读）")
                .arg(
                    Arg::new("json")
                        .long("json")
                        .help("输出 JSON 格式")
                        .action(clap::ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
        .subcommand(
            Command::new("entity")
                .about("解析单实体并返回其图节点与邻域关系（只读）")
                .arg(
                    Arg::new("entity-type")
                        .required(true)
                        .value_name("ENTITY-TYPE")
                        .help("实体类型：volume|chapter|thread|event|section|character|sideplot|emergence|mainplot-node"),
                )
                .arg(
                    Arg::new("id")
                        .required(true)
                        .value_name("ID")
                        .help("实体 ID（如 chapter-001、th-1-001、卷整数 ID）"),
                )
                .arg(
                    Arg::new("json")
                        .long("json")
                        .help("输出 JSON 格式")
                        .action(clap::ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
        .subcommand(
            Command::new("graph")
                .about("全量实体关系图（节点 + 边，只读）")
                .arg(
                    Arg::new("json")
                        .long("json")
                        .help("输出 JSON 格式")
                        .action(clap::ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
}

/// 分发 view 子命令。
pub fn handle(matches: &ArgMatches) -> Result<(), CliError> {
    match matches.subcommand() {
        Some(("summary", sub)) => handle_summary(sub),
        Some(("entity", sub)) => handle_entity(sub),
        Some(("graph", sub)) => handle_graph(sub),
        _ => Err(CliError::usage(
            "请指定 view 子命令：summary, entity, graph。运行 `novel view --help` 查看用法。",
        )),
    }
}

fn handle_summary(matches: &ArgMatches) -> Result<(), CliError> {
    let json_mode = matches.get_flag("json");
    let path = matches.get_one::<String>("path").map(String::as_str);

    let target = view_service::resolve_target(path)?;
    let (schema_version, mut report) = view_service::view_summary(&target)?;
    report.schema_version = schema_version;

    if json_mode {
        view_renderer::render_summary_json(&report);
    } else {
        view_renderer::render_summary_human(&report);
    }
    Ok(())
}

fn handle_entity(matches: &ArgMatches) -> Result<(), CliError> {
    let entity_type = matches
        .get_one::<String>("entity-type")
        .ok_or_else(|| CliError::usage("缺少参数: <entity-type>"))?;
    let id = matches
        .get_one::<String>("id")
        .ok_or_else(|| CliError::usage("缺少参数: <id>"))?;
    let json_mode = matches.get_flag("json");
    let path = matches.get_one::<String>("path").map(String::as_str);

    // 基础校验：实体类型受控枚举（service 层兜底，命令层先验避免先开库）
    view_service::validate_entity_type(entity_type)?;

    let target = view_service::resolve_target(path)?;
    let (schema_version, mut report) = view_service::view_entity(&target, entity_type, id)?;
    report.schema_version = schema_version;

    if json_mode {
        view_renderer::render_entity_json(&report);
    } else {
        view_renderer::render_entity_human(&report);
    }
    Ok(())
}

fn handle_graph(matches: &ArgMatches) -> Result<(), CliError> {
    let json_mode = matches.get_flag("json");
    let path = matches.get_one::<String>("path").map(String::as_str);

    let target = view_service::resolve_target(path)?;
    let (schema_version, mut report) = view_service::view_graph(&target)?;
    report.schema_version = schema_version;

    if json_mode {
        view_renderer::render_graph_json(&report);
    } else {
        view_renderer::render_graph_human(&report);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_view_command() {
        let cmd = build();
        assert_eq!(cmd.get_name(), "view");
        assert!(cmd.get_subcommands().any(|s| s.get_name() == "summary"));
        assert!(cmd.get_subcommands().any(|s| s.get_name() == "entity"));
        assert!(cmd.get_subcommands().any(|s| s.get_name() == "graph"));
    }

    #[test]
    fn test_validate_entity_type() {
        assert!(view_service::validate_entity_type("chapter").is_ok());
        assert!(view_service::validate_entity_type("bogus").is_err());
    }
}
