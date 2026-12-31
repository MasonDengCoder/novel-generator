// `novel cycle` 命令：创作周期（世界级生命周期）管理命令。
//
// 阶段：genesis（开天）→ weaving（编织）→ operation（运行）→ finalization（封典）→ complete（完成）。
// `advance` 严格单步推进并携带门禁；`final-check` 仅封典阶段可用。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::cycle_renderer;
use crate::services::cycle_service;

pub fn build() -> Command {
    Command::new("cycle")
        .about("创作周期管理命令（开天 → 编织 → 运行 → 封典 → 完成）")
        .subcommand_required(true)
        .subcommand(
            Command::new("status")
                .about("查看当前创作周期阶段")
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
            Command::new("advance")
                .about("推进创作周期到下一阶段（严格单步 + 门禁）")
                .arg(
                    Arg::new("to")
                        .long("to")
                        .required(true)
                        .value_name("PHASE")
                        .help("目标阶段：weaving、operation、finalization、complete"),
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
            Command::new("final-check")
                .about("执行封典终检（仅封典阶段可用）")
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
        Some(("status", sub_matches)) => handle_status(sub_matches),
        Some(("advance", sub_matches)) => handle_advance(sub_matches),
        Some(("final-check", sub_matches)) => handle_final_check(sub_matches),
        _ => Err(CliError::usage(
            "未知 cycle 子命令。可用：status、advance、final-check。运行 `novel cycle --help` 查看用法。",
        )),
    }
}

fn path_from(matches: &ArgMatches) -> &Path {
    let path = matches.get_one::<String>("path").map(|s| s.as_str()).unwrap_or(".");
    Path::new(path)
}

fn handle_status(matches: &ArgMatches) -> Result<(), CliError> {
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let cycle = cycle_service::status(target)?;
    if json {
        cycle_renderer::render_cycle_status_json(&cycle)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        cycle_renderer::render_cycle_status(&cycle);
    }
    Ok(())
}

fn handle_advance(matches: &ArgMatches) -> Result<(), CliError> {
    let to = matches.get_one::<String>("to").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let from = cycle_service::status(target)?;
    let to_cycle = cycle_service::advance(target, to)?;

    if json {
        cycle_renderer::render_cycle_status_json(&to_cycle)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        cycle_renderer::render_advance_success(&from, &to_cycle);
    }
    Ok(())
}

fn handle_final_check(matches: &ArgMatches) -> Result<(), CliError> {
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let (phase, checks) = cycle_service::final_check(target)?;
    if json {
        cycle_renderer::render_final_check_json(&phase, &checks)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        cycle_renderer::render_final_check(&phase, &checks);
    }
    Ok(())
}
