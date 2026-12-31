// `novel sideplot` 命令：旁门（支线/伏笔/爽点/承诺）管理命令。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::sideplot_renderer;
use crate::services::sideplot_service;

pub fn build() -> Command {
    Command::new("sideplot")
        .about("旁门管理命令（支线/伏笔/爽点/读者承诺）")
        .subcommand_required(true)
        .subcommand(
            Command::new("create")
                .about("创建旁门")
                .arg(
                    Arg::new("volume-id")
                        .required(true)
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("卷 ID"),
                )
                .arg(
                    Arg::new("kind")
                        .long("kind")
                        .required(true)
                        .value_name("KIND")
                        .help("旁门种类：subplot、foreshadowing、payoff、promise"),
                )
                .arg(
                    Arg::new("title")
                        .long("title")
                        .required(true)
                        .value_name("TEXT")
                        .help("旁门标题"),
                )
                .arg(
                    Arg::new("summary")
                        .long("summary")
                        .value_name("TEXT")
                        .help("摘要/内容"),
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
                .about("获取单个旁门详情")
                .arg(
                    Arg::new("sideplot-id")
                        .required(true)
                        .value_name("SIDEPLOT_ID")
                        .help("旁门 ID"),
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
                .about("列举卷内旁门")
                .arg(
                    Arg::new("volume-id")
                        .required(true)
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("卷 ID"),
                )
                .arg(
                    Arg::new("kind")
                        .long("kind")
                        .value_name("KIND")
                        .help("种类过滤：subplot、foreshadowing、payoff、promise"),
                )
                .arg(
                    Arg::new("status")
                        .long("status")
                        .value_name("STATUS")
                        .help("状态过滤：open、planted、advanced、payoff、closed"),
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
                .about("更新旁门字段（部分更新，kind 不可变）")
                .arg(
                    Arg::new("sideplot-id")
                        .required(true)
                        .value_name("SIDEPLOT_ID")
                        .help("旁门 ID"),
                )
                .arg(
                    Arg::new("title")
                        .long("title")
                        .value_name("TEXT")
                        .help("旁门标题"),
                )
                .arg(
                    Arg::new("summary")
                        .long("summary")
                        .value_name("TEXT")
                        .help("摘要/内容"),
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
                .about("推进旁门状态")
                .arg(
                    Arg::new("sideplot-id")
                        .required(true)
                        .value_name("SIDEPLOT_ID")
                        .help("旁门 ID"),
                )
                .arg(
                    Arg::new("to")
                        .long("to")
                        .required(true)
                        .value_name("STATUS")
                        .help("目标状态：planted、advanced、payoff、closed"),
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
            "未知 sideplot 子命令。可用：create、get、list、update、status。运行 `novel sideplot --help` 查看用法。",
        )),
    }
}

fn path_from(matches: &ArgMatches) -> &Path {
    let path = matches.get_one::<String>("path").map(|s| s.as_str()).unwrap_or(".");
    Path::new(path)
}

fn handle_create(matches: &ArgMatches) -> Result<(), CliError> {
    let volume_id = *matches.get_one::<i64>("volume-id").unwrap();
    let kind = matches.get_one::<String>("kind").unwrap();
    let title = matches.get_one::<String>("title").unwrap();
    let summary = matches.get_one::<String>("summary").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let sideplot = sideplot_service::create(target, volume_id, kind, title, summary)?;

    if json {
        sideplot_renderer::render_sideplot_json(&sideplot)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        sideplot_renderer::render_sideplot(&sideplot);
    }
    Ok(())
}

fn handle_get(matches: &ArgMatches) -> Result<(), CliError> {
    let sideplot_id = matches.get_one::<String>("sideplot-id").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let sideplot = sideplot_service::get(target, sideplot_id)?;
    if json {
        sideplot_renderer::render_sideplot_json(&sideplot)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        sideplot_renderer::render_sideplot(&sideplot);
    }
    Ok(())
}

fn handle_list(matches: &ArgMatches) -> Result<(), CliError> {
    let volume_id = *matches.get_one::<i64>("volume-id").unwrap();
    let kind_filter = matches.get_one::<String>("kind").map(|s| s.as_str());
    let status_filter = matches.get_one::<String>("status").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let sideplots = sideplot_service::list(target, volume_id, kind_filter, status_filter)?;
    if json {
        sideplot_renderer::render_sideplot_list_json(&sideplots)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        sideplot_renderer::render_sideplot_list(&sideplots);
    }
    Ok(())
}

fn handle_update(matches: &ArgMatches) -> Result<(), CliError> {
    let sideplot_id = matches.get_one::<String>("sideplot-id").unwrap();
    let title = matches.get_one::<String>("title").map(|s| s.as_str());
    let summary = matches.get_one::<String>("summary").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    if title.is_none() && summary.is_none() {
        return Err(CliError::usage(
            "sideplot update 需至少提供 --title/--summary 之一。".to_string(),
        ));
    }

    let sideplot = sideplot_service::update(target, sideplot_id, title, summary)?;

    if json {
        sideplot_renderer::render_sideplot_json(&sideplot)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        sideplot_renderer::render_sideplot(&sideplot);
    }
    Ok(())
}

fn handle_status(matches: &ArgMatches) -> Result<(), CliError> {
    let sideplot_id = matches.get_one::<String>("sideplot-id").unwrap();
    let to_status = matches.get_one::<String>("to").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let sideplot = sideplot_service::status(target, sideplot_id, to_status)?;
    if json {
        sideplot_renderer::render_sideplot_json(&sideplot)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        sideplot_renderer::render_sideplot(&sideplot);
    }
    Ok(())
}
