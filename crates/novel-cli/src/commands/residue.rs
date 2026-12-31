// `novel residue` 命令：残余管理命令。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::residue_renderer;
use crate::services::residue_service;
use crate::validators::chapter_validator;

pub fn build() -> Command {
    Command::new("residue")
        .about("残余管理命令")
        .subcommand_required(true)
        .subcommand(
            Command::new("write")
                .about("写入残余正文或显式标记为空")
                .arg(
                    Arg::new("chapter-id")
                        .required(true)
                        .value_name("CHAPTER_ID")
                        .help("章节 ID"),
                )
                .arg(
                    Arg::new("content")
                        .long("content")
                        .value_name("FILE")
                        .help("残余正文文件路径（与 --empty 互斥）"),
                )
                .arg(
                    Arg::new("empty")
                        .long("empty")
                        .action(ArgAction::SetTrue)
                        .help("显式标记残余为空（与 --content 互斥）"),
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
                .about("读取残余")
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
        Some(("write", sub)) => handle_write(sub),
        Some(("get", sub)) => handle_get(sub),
        _ => Err(CliError::usage(
            "未知 residue 子命令。可用：write、get。运行 `novel residue --help` 查看用法。",
        )),
    }
}

fn handle_write(matches: &ArgMatches) -> Result<(), CliError> {
    let chapter_id = matches.get_one::<String>("chapter-id").unwrap();
    let content_file = matches.get_one::<String>("content").map(|s| s.as_str());
    let empty = matches.get_flag("empty");
    let json = matches.get_flag("json");
    let path = matches
        .get_one::<String>("path")
        .map(|s| s.as_str())
        .unwrap_or(".");
    let target = Path::new(path);

    // --content 与 --empty 互斥。
    if content_file.is_some() && empty {
        return Err(CliError::usage("--content 与 --empty 互斥，只能提供其一。"));
    }
    if content_file.is_none() && !empty {
        return Err(CliError::usage("必须提供 --content <file> 或 --empty 之一。"));
    }

    let residue = if empty {
        residue_service::mark_empty(target, chapter_id)?
    } else {
        let content = chapter_validator::validate_content_file(Path::new(content_file.unwrap()))?;
        residue_service::write(target, chapter_id, &content)?
    };

    if json {
        residue_renderer::render_residue_write_json(&residue)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        residue_renderer::render_residue_write(&residue);
    }
    Ok(())
}

fn handle_get(matches: &ArgMatches) -> Result<(), CliError> {
    let chapter_id = matches.get_one::<String>("chapter-id").unwrap();
    let json = matches.get_flag("json");
    let path = matches
        .get_one::<String>("path")
        .map(|s| s.as_str())
        .unwrap_or(".");
    let target = Path::new(path);

    let residue = residue_service::get(target, chapter_id)?;

    if json {
        residue_renderer::render_residue_json(&residue)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        residue_renderer::render_residue(&residue);
    }
    Ok(())
}
