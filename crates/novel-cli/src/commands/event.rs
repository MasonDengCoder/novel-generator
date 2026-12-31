// `novel event` 命令：事件管理命令。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::event_renderer;
use crate::services::event_service;

pub fn build() -> Command {
    Command::new("event")
        .about("事件管理命令")
        .subcommand_required(true)
        .subcommand(
            Command::new("create")
                .about("创建事件")
                .arg(
                    Arg::new("volume-id")
                        .required(true)
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("卷 ID"),
                )
                .arg(
                    Arg::new("title")
                        .long("title")
                        .required(true)
                        .value_name("TEXT")
                        .help("事件标题"),
                )
                .arg(
                    Arg::new("cause")
                        .long("cause")
                        .value_name("TEXT")
                        .help("事件原因"),
                )
                .arg(
                    Arg::new("expected-outcome")
                        .long("expected-outcome")
                        .value_name("TEXT")
                        .help("预期结果"),
                )
                .arg(
                    Arg::new("mainplot-node")
                        .long("mainplot-node")
                        .value_name("NODE_ID")
                        .help("主线绑定（主线节点 ID）"),
                )
                .arg(
                    Arg::new("is-mainplot-critical")
                        .long("is-mainplot-critical")
                        .action(ArgAction::SetTrue)
                        .help("是否主线关键事件"),
                )
                .arg(
                    Arg::new("related-sideplot")
                        .long("related-sideplot")
                        .value_name("SIDEPLOT_ID")
                        .help("关联旁门（旁门 ID，须属于本卷）"),
                )
                .arg(
                    Arg::new("json")
                        .long("json")
                        .action(ArgAction::SetTrue)
                        .help("输出 JSON 格式"),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
        .subcommand(
            Command::new("get")
                .about("获取单个事件详情")
                .arg(
                    Arg::new("event-id")
                        .required(true)
                        .value_name("EVENT_ID")
                        .help("事件 ID"),
                )
                .arg(
                    Arg::new("json")
                        .long("json")
                        .action(ArgAction::SetTrue)
                        .help("输出 JSON 格式"),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
        .subcommand(
            Command::new("list")
                .about("列举卷内事件")
                .arg(
                    Arg::new("volume-id")
                        .required(true)
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("卷 ID"),
                )
                .arg(
                    Arg::new("status")
                        .long("status")
                        .value_name("STATUS")
                        .help("状态过滤：planned、active、resolved、deferred、converted、failed"),
                )
                .arg(
                    Arg::new("json")
                        .long("json")
                        .action(ArgAction::SetTrue)
                        .help("输出 JSON 格式"),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
        .subcommand(
            Command::new("update")
                .about("更新事件字段（部分更新）")
                .arg(
                    Arg::new("event-id")
                        .required(true)
                        .value_name("EVENT_ID")
                        .help("事件 ID"),
                )
                .arg(
                    Arg::new("title")
                        .long("title")
                        .value_name("TEXT")
                        .help("事件标题"),
                )
                .arg(
                    Arg::new("cause")
                        .long("cause")
                        .value_name("TEXT")
                        .help("事件原因"),
                )
                .arg(
                    Arg::new("expected-outcome")
                        .long("expected-outcome")
                        .value_name("TEXT")
                        .help("预期结果"),
                )
                .arg(
                    Arg::new("mainplot-node")
                        .long("mainplot-node")
                        .value_name("NODE_ID")
                        .help("主线绑定（主线节点 ID）"),
                )
                .arg(
                    Arg::new("is-mainplot-critical")
                        .long("is-mainplot-critical")
                        .value_name("0|1")
                        .value_parser(["0", "1"])
                        .help("是否主线关键：0=否，1=是"),
                )
                .arg(
                    Arg::new("related-sideplot")
                        .long("related-sideplot")
                        .value_name("SIDEPLOT_ID")
                        .help("关联旁门（旁门 ID，须属于本卷）"),
                )
                .arg(
                    Arg::new("json")
                        .long("json")
                        .action(ArgAction::SetTrue)
                        .help("输出 JSON 格式"),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
        .subcommand(
            Command::new("status")
                .about("推进事件状态")
                .arg(
                    Arg::new("event-id")
                        .required(true)
                        .value_name("EVENT_ID")
                        .help("事件 ID"),
                )
                .arg(
                    Arg::new("to")
                        .long("to")
                        .required(true)
                        .value_name("STATUS")
                        .help("目标状态：active、resolved、deferred、converted、failed"),
                )
                .arg(
                    Arg::new("follow-up")
                        .long("follow-up")
                        .value_name("TEXT")
                        .help("后续去向（--to deferred/converted 时必填）"),
                )
                .arg(
                    Arg::new("json")
                        .long("json")
                        .action(ArgAction::SetTrue)
                        .help("输出 JSON 格式"),
                )
                .arg(
                    Arg::new("path")
                        .long("path")
                        .value_name("DIR")
                        .help("世界所在目录，默认当前工作目录"),
                ),
        )
}

pub fn handle(matches: &ArgMatches) -> Result<(), CliError> {
    match matches.subcommand() {
        Some(("create", sub_matches)) => handle_create(sub_matches),
        Some(("get", sub_matches)) => handle_get(sub_matches),
        Some(("list", sub_matches)) => handle_list(sub_matches),
        Some(("update", sub_matches)) => handle_update(sub_matches),
        Some(("status", sub_matches)) => handle_status(sub_matches),
        _ => Err(CliError::usage(
            "未知 event 子命令。可用：create、get、list、update、status。运行 `novel event --help` 查看用法。",
        )),
    }
}

fn path_from(matches: &ArgMatches) -> &Path {
    let path = matches.get_one::<String>("path").map(|s| s.as_str()).unwrap_or(".");
    Path::new(path)
}

fn handle_create(matches: &ArgMatches) -> Result<(), CliError> {
    let volume_id = *matches.get_one::<i64>("volume-id").unwrap();
    let title = matches.get_one::<String>("title").unwrap();
    let cause = matches.get_one::<String>("cause").map(|s| s.as_str());
    let expected_outcome = matches.get_one::<String>("expected-outcome").map(|s| s.as_str());
    let mainplot_node = matches.get_one::<String>("mainplot-node").map(|s| s.as_str());
    let is_mainplot_critical = matches.get_flag("is-mainplot-critical");
    let related_sideplot = matches.get_one::<String>("related-sideplot").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let event = event_service::create(
        target,
        volume_id,
        title,
        cause,
        expected_outcome,
        mainplot_node,
        is_mainplot_critical,
        related_sideplot,
    )?;

    if json {
        event_renderer::render_event_json(&event)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        event_renderer::render_event(&event);
    }
    Ok(())
}

fn handle_get(matches: &ArgMatches) -> Result<(), CliError> {
    let event_id = matches.get_one::<String>("event-id").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let event = event_service::get(target, event_id)?;
    if json {
        event_renderer::render_event_json(&event)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        event_renderer::render_event(&event);
    }
    Ok(())
}

fn handle_list(matches: &ArgMatches) -> Result<(), CliError> {
    let volume_id = *matches.get_one::<i64>("volume-id").unwrap();
    let status_filter = matches.get_one::<String>("status").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let events = event_service::list(target, volume_id, status_filter)?;
    if json {
        event_renderer::render_event_list_json(&events)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        event_renderer::render_event_list(&events);
    }
    Ok(())
}

fn handle_update(matches: &ArgMatches) -> Result<(), CliError> {
    let event_id = matches.get_one::<String>("event-id").unwrap();
    let title = matches.get_one::<String>("title").map(|s| s.as_str());
    let cause = matches.get_one::<String>("cause").map(|s| s.as_str());
    let expected_outcome = matches.get_one::<String>("expected-outcome").map(|s| s.as_str());
    let mainplot_node = matches.get_one::<String>("mainplot-node").map(|s| s.as_str());
    let is_mainplot_critical = matches
        .get_one::<String>("is-mainplot-critical")
        .map(|s| s.as_str() == "1");
    let related_sideplot = matches.get_one::<String>("related-sideplot").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    // 至少提供一个字段。
    if title.is_none()
        && cause.is_none()
        && expected_outcome.is_none()
        && mainplot_node.is_none()
        && is_mainplot_critical.is_none()
        && related_sideplot.is_none()
    {
        return Err(CliError::usage(
            "event update 需至少提供 --title/--cause/--expected-outcome/--mainplot-node/--is-mainplot-critical/--related-sideplot 之一。".to_string(),
        ));
    }

    let event = event_service::update(
        target,
        event_id,
        title,
        cause,
        expected_outcome,
        mainplot_node,
        is_mainplot_critical,
        related_sideplot,
    )?;

    if json {
        event_renderer::render_event_json(&event)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        event_renderer::render_event(&event);
    }
    Ok(())
}

fn handle_status(matches: &ArgMatches) -> Result<(), CliError> {
    let event_id = matches.get_one::<String>("event-id").unwrap();
    let to_status = matches.get_one::<String>("to").unwrap();
    let follow_up = matches.get_one::<String>("follow-up").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let event = event_service::status(target, event_id, to_status, follow_up)?;
    if json {
        event_renderer::render_event_json(&event)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        event_renderer::render_event(&event);
    }
    Ok(())
}
