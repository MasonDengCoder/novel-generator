// `novel section` 命令：小节管理命令。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::section_renderer;
use crate::services::section_service;

pub fn build() -> Command {
    Command::new("section")
        .about("小节管理命令")
        .subcommand_required(true)
        .subcommand(
            Command::new("create")
                .about("创建小节")
                .arg(
                    Arg::new("event")
                        .long("event")
                        .required(true)
                        .value_name("EVENT_ID")
                        .help("所属事件 ID"),
                )
                .arg(
                    Arg::new("title")
                        .long("title")
                        .required(true)
                        .value_name("TEXT")
                        .help("小节标题"),
                )
                .arg(
                    Arg::new("map")
                        .long("map")
                        .value_name("TEXT")
                        .help("地图/地点"),
                )
                .arg(
                    Arg::new("phase")
                        .long("phase")
                        .value_name("TEXT")
                        .help("阶段"),
                )
                .arg(
                    Arg::new("time")
                        .long("time")
                        .value_name("TEXT")
                        .help("时间"),
                )
                .arg(
                    Arg::new("scene-intent")
                        .long("scene-intent")
                        .value_name("TEXT")
                        .help("场景意图"),
                )
                .arg(
                    Arg::new("mainplot-beat")
                        .long("mainplot-beat")
                        .value_name("NODE_ID")
                        .help("可选主线节拍（主线节点 ID）"),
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
                .about("获取单个小节详情")
                .arg(
                    Arg::new("section-id")
                        .required(true)
                        .value_name("SECTION_ID")
                        .help("小节 ID"),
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
                .about("列举小节（全部或按事件过滤）")
                .arg(
                    Arg::new("event")
                        .long("event")
                        .value_name("EVENT_ID")
                        .help("按事件过滤"),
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
        _ => Err(CliError::usage(
            "未知 section 子命令。可用：create、get、list。运行 `novel section --help` 查看用法。",
        )),
    }
}

fn path_from(matches: &ArgMatches) -> &Path {
    let path = matches.get_one::<String>("path").map(|s| s.as_str()).unwrap_or(".");
    Path::new(path)
}

fn handle_create(matches: &ArgMatches) -> Result<(), CliError> {
    let event_id = matches.get_one::<String>("event").unwrap();
    let title = matches.get_one::<String>("title").unwrap();
    let map = matches.get_one::<String>("map").map(|s| s.as_str());
    let phase = matches.get_one::<String>("phase").map(|s| s.as_str());
    let time = matches.get_one::<String>("time").map(|s| s.as_str());
    let scene_intent = matches.get_one::<String>("scene-intent").map(|s| s.as_str());
    let mainplot_beat = matches.get_one::<String>("mainplot-beat").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let section = section_service::create(
        target,
        event_id,
        title,
        map,
        phase,
        time,
        scene_intent,
        mainplot_beat,
    )?;

    if json {
        section_renderer::render_section_json(&section)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        section_renderer::render_section(&section);
    }
    Ok(())
}

fn handle_get(matches: &ArgMatches) -> Result<(), CliError> {
    let section_id = matches.get_one::<String>("section-id").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let section = section_service::get(target, section_id)?;
    if json {
        section_renderer::render_section_json(&section)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        section_renderer::render_section(&section);
    }
    Ok(())
}

fn handle_list(matches: &ArgMatches) -> Result<(), CliError> {
    let event_id = matches.get_one::<String>("event").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let sections = section_service::list(target, event_id)?;
    if json {
        section_renderer::render_section_list_json(&sections)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        section_renderer::render_section_list(&sections);
    }
    Ok(())
}
