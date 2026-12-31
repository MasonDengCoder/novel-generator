// `novel character` 命令：角色管理命令。

use clap::{Arg, ArgAction, ArgMatches, Command};
use std::path::Path;

use crate::errors::CliError;
use crate::renderers::character_renderer;
use crate::services::character_service;

pub fn build() -> Command {
    Command::new("character")
        .about("角色管理命令")
        .subcommand_required(true)
        .subcommand(
            Command::new("create")
                .about("创建角色")
                .arg(
                    Arg::new("volume-id")
                        .required(true)
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("卷 ID"),
                )
                .arg(
                    Arg::new("name")
                        .long("name")
                        .required(true)
                        .value_name("TEXT")
                        .help("角色姓名"),
                )
                .arg(
                    Arg::new("identity")
                        .long("identity")
                        .value_name("TEXT")
                        .help("身份/定位"),
                )
                .arg(
                    Arg::new("arc")
                        .long("arc")
                        .value_name("TEXT")
                        .help("角色弧光"),
                )
                .arg(
                    Arg::new("active-status")
                        .long("active-status")
                        .value_name("STATUS")
                        .help("活跃状态：active、dormant（默认 active）"),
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
                .about("获取单个角色详情")
                .arg(
                    Arg::new("character-id")
                        .required(true)
                        .value_name("CHARACTER_ID")
                        .help("角色 ID"),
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
                .about("列举角色")
                .arg(
                    Arg::new("volume")
                        .long("volume")
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("按卷过滤"),
                )
                .arg(
                    Arg::new("active-status")
                        .long("active-status")
                        .value_name("STATUS")
                        .help("活跃状态过滤：active、dormant"),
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
                .about("更新角色字段（部分更新）")
                .arg(
                    Arg::new("character-id")
                        .required(true)
                        .value_name("CHARACTER_ID")
                        .help("角色 ID"),
                )
                .arg(
                    Arg::new("name")
                        .long("name")
                        .value_name("TEXT")
                        .help("角色姓名"),
                )
                .arg(
                    Arg::new("identity")
                        .long("identity")
                        .value_name("TEXT")
                        .help("身份/定位"),
                )
                .arg(
                    Arg::new("arc")
                        .long("arc")
                        .value_name("TEXT")
                        .help("角色弧光"),
                )
                .arg(
                    Arg::new("volume")
                        .long("volume")
                        .value_name("VOLUME_ID")
                        .value_parser(clap::value_parser!(i64))
                        .help("迁入目标卷 ID"),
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
                .about("推进角色活跃状态")
                .arg(
                    Arg::new("character-id")
                        .required(true)
                        .value_name("CHARACTER_ID")
                        .help("角色 ID"),
                )
                .arg(
                    Arg::new("to")
                        .long("to")
                        .required(true)
                        .value_name("STATUS")
                        .help("目标活跃状态：active、dormant"),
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
            Command::new("snapshot")
                .about("登记角色快照（或 dormant 角色的重激活快照）")
                .arg(
                    Arg::new("character-id")
                        .required(true)
                        .value_name("CHARACTER_ID")
                        .help("角色 ID"),
                )
                .arg(
                    Arg::new("kind")
                        .long("kind")
                        .required(true)
                        .value_name("KIND")
                        .help("快照来源标记：derived、inferred"),
                )
                .arg(
                    Arg::new("content")
                        .long("content")
                        .required(true)
                        .value_name("TEXT")
                        .help("快照内容（心理/关系/资源/局面）"),
                )
                .arg(
                    Arg::new("source-refs")
                        .long("source-refs")
                        .value_name("TEXT")
                        .help("快照 sourceRefs"),
                )
                .arg(
                    Arg::new("reactivation")
                        .long("reactivation")
                        .action(ArgAction::SetTrue)
                        .help("登记为 dormant 角色的重激活快照"),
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
        Some(("snapshot", sub_matches)) => handle_snapshot(sub_matches),
        _ => Err(CliError::usage(
            "未知 character 子命令。可用：create、get、list、update、status、snapshot。运行 `novel character --help` 查看用法。",
        )),
    }
}

fn path_from(matches: &ArgMatches) -> &Path {
    let path = matches.get_one::<String>("path").map(|s| s.as_str()).unwrap_or(".");
    Path::new(path)
}

fn handle_create(matches: &ArgMatches) -> Result<(), CliError> {
    let volume_id = *matches.get_one::<i64>("volume-id").unwrap();
    let name = matches.get_one::<String>("name").unwrap();
    let identity = matches.get_one::<String>("identity").map(|s| s.as_str());
    let arc = matches.get_one::<String>("arc").map(|s| s.as_str());
    let active_status = matches.get_one::<String>("active-status").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let character = character_service::create(target, volume_id, name, identity, arc, active_status)?;

    if json {
        character_renderer::render_character_json(&character)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        character_renderer::render_character(&character);
    }
    Ok(())
}

fn handle_get(matches: &ArgMatches) -> Result<(), CliError> {
    let character_id = matches.get_one::<String>("character-id").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let character = character_service::get(target, character_id)?;
    if json {
        character_renderer::render_character_json(&character)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        character_renderer::render_character(&character);
    }
    Ok(())
}

fn handle_list(matches: &ArgMatches) -> Result<(), CliError> {
    let volume_id = matches.get_one::<i64>("volume").copied();
    let status_filter = matches.get_one::<String>("active-status").map(|s| s.as_str());
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let characters = character_service::list(target, volume_id, status_filter)?;
    if json {
        character_renderer::render_character_list_json(&characters)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        character_renderer::render_character_list(&characters);
    }
    Ok(())
}

fn handle_update(matches: &ArgMatches) -> Result<(), CliError> {
    let character_id = matches.get_one::<String>("character-id").unwrap();
    let name = matches.get_one::<String>("name").map(|s| s.as_str());
    let identity = matches.get_one::<String>("identity").map(|s| s.as_str());
    let arc = matches.get_one::<String>("arc").map(|s| s.as_str());
    let volume_id = matches.get_one::<i64>("volume").copied();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    if name.is_none() && identity.is_none() && arc.is_none() && volume_id.is_none() {
        return Err(CliError::usage(
            "character update 需至少提供 --name/--identity/--arc/--volume 之一。".to_string(),
        ));
    }

    let character = character_service::update(target, character_id, name, identity, arc, volume_id)?;

    if json {
        character_renderer::render_character_json(&character)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        character_renderer::render_character(&character);
    }
    Ok(())
}

fn handle_status(matches: &ArgMatches) -> Result<(), CliError> {
    let character_id = matches.get_one::<String>("character-id").unwrap();
    let to_status = matches.get_one::<String>("to").unwrap();
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let character = character_service::status(target, character_id, to_status)?;
    if json {
        character_renderer::render_character_json(&character)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        character_renderer::render_character(&character);
    }
    Ok(())
}

fn handle_snapshot(matches: &ArgMatches) -> Result<(), CliError> {
    let character_id = matches.get_one::<String>("character-id").unwrap();
    let kind = matches.get_one::<String>("kind").unwrap();
    let content = matches.get_one::<String>("content").unwrap();
    let source_refs = matches.get_one::<String>("source-refs").map(|s| s.as_str());
    let reactivation = matches.get_flag("reactivation");
    let json = matches.get_flag("json");
    let target = path_from(matches);

    let character = character_service::snapshot(target, character_id, kind, content, source_refs, reactivation)?;

    if json {
        character_renderer::render_character_json(&character)
            .map_err(|e| CliError::storage(format!("JSON 序列化失败：{}", e)))?;
    } else {
        character_renderer::render_character(&character);
    }
    Ok(())
}
