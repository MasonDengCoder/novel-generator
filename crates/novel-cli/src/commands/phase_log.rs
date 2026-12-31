// `novel phase-log` 命令：四相日志管理命令。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::phase_log_renderer;
use crate::services::phase_log_service;

pub fn build() -> Command {
    Command::new("phase-log")
        .about("四相日志管理命令")
        .subcommand_required(true)
        .subcommand(
            Command::new("add")
                .about("新增四相日志")
                .arg(
                    Arg::new("chapter-id")
                        .required(true)
                        .value_name("CHAPTER_ID")
                        .help("章节 ID"),
                )
                .arg(
                    Arg::new("phase")
                        .long("phase")
                        .required(true)
                        .value_name("TEXT")
                        .help("阶段名（如 birth/dwell/decay/death，可自定义）"),
                )
                .arg(
                    Arg::new("dimension")
                        .long("dimension")
                        .required(true)
                        .value_name("DIM")
                        .help("四相维度：setting|mainplot|emergence|pacing"),
                )
                .arg(
                    Arg::new("note")
                        .long("note")
                        .required(true)
                        .value_name("TEXT")
                        .help("备注"),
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
                .about("列出章节的四相日志")
                .arg(
                    Arg::new("chapter-id")
                        .required(true)
                        .value_name("CHAPTER_ID")
                        .help("章节 ID"),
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
        Some(("add", sub)) => handle_add(sub),
        Some(("list", sub)) => handle_list(sub),
        _ => Err(CliError::usage(
            "未知 phase-log 子命令。可用：add、list。运行 `novel phase-log --help` 查看用法。",
        )),
    }
}

fn handle_add(matches: &ArgMatches) -> Result<(), CliError> {
    let chapter_id = matches.get_one::<String>("chapter-id").unwrap();
    let phase = matches.get_one::<String>("phase").unwrap();
    let dimension = matches.get_one::<String>("dimension").unwrap();
    let note = matches.get_one::<String>("note").unwrap();
    let json = matches.get_flag("json");
    let path = matches
        .get_one::<String>("path")
        .map(|s| s.as_str())
        .unwrap_or(".");
    let target = Path::new(path);

    let entry = phase_log_service::add(target, chapter_id, phase, dimension, note)?;

    if json {
        phase_log_renderer::render_phase_log_json(&entry)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        phase_log_renderer::render_phase_log(&entry);
    }
    Ok(())
}

fn handle_list(matches: &ArgMatches) -> Result<(), CliError> {
    let chapter_id = matches.get_one::<String>("chapter-id").unwrap();
    let json = matches.get_flag("json");
    let path = matches
        .get_one::<String>("path")
        .map(|s| s.as_str())
        .unwrap_or(".");
    let target = Path::new(path);

    let entries = phase_log_service::list(target, chapter_id)?;

    if json {
        phase_log_renderer::render_phase_log_list_json(chapter_id, &entries)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        phase_log_renderer::render_phase_log_list(chapter_id, &entries);
    }
    Ok(())
}
