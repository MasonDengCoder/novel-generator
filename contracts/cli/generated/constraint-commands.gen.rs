// 静态契约测试：由 contracts/cli/fixtures 驱动，断言 CLI 稳定契约行为。

// 镜像手写契约测试模式（assert_cmd 子进程 + tempdir + 逐字段断言）。

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use tempfile::tempdir;

fn novel() -> Command {
    Command::cargo_bin("novel").unwrap()
}

/// 用 fixture 脚本建临时世界，返回世界目录。
/// fixture 脚本经 NOVEL_BIN 调 novel；脚本路径从 CARGO_MANIFEST_DIR 解析到仓库根。
fn setup_fixture(fixture: &str) -> tempfile::TempDir {
    let dir = tempdir().unwrap();
    let novel_bin = assert_cmd::cargo::cargo_bin("novel");
    // CARGO_MANIFEST_DIR = crates/novel-cli，仓库根 = 其上两级。
    let manifest = env!("CARGO_MANIFEST_DIR");
    let repo_root = std::path::Path::new(manifest)
        .parent().and_then(|p| p.parent())
        .expect("无法从 CARGO_MANIFEST_DIR 解析仓库根");
    let script = repo_root.join(format!("contracts/cli/fixtures/{fixture}.sh"));
    let status = std::process::Command::new("bash")
        .arg(&script)
        .arg(dir.path())
        .env("NOVEL_BIN", &novel_bin)
        .status()
        .expect("fixture 脚本启动失败");
    assert!(status.success(), "fixture {fixture} 执行失败: {status}\n  script: {}", script.display());
    dir
}

/// Scenario: 定义新约束规则
#[test]
fn constraint_define_roundtrip() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("constraintType").is_some(), "缺字段 constraintType");
    assert!(actual.get("scope").is_some(), "缺字段 scope");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert!(actual.get("severity").is_some(), "缺字段 severity");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["severity"].as_str().unwrap_or(""), "hard");
}


/// Scenario: 同名约束在不同 scope 可共存
#[test]
fn constraint_define_same_name_scopes() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 5);
}


/// Scenario: 同名同 scope 约束被拒绝
#[test]
fn constraint_define_duplicate_rejected() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "define", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--content", "重复定义", "--severity", "hard"])
        .arg("--path").arg(dir.path())
        .assert().code(4).get_output().clone();
}


/// Scenario: 世界未初始化时拒绝定义
#[test]
fn constraint_define_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["constraint", "define", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--content", "全局规则", "--severity", "info"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


/// Scenario: severity 参数非法时返回参数错误
#[test]
fn constraint_define_invalid_severity() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "define", "--type", "plot", "--scope", "world", "--name", "非法档位", "--content", "内容", "--severity", "invalid"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 必填参数缺失时返回参数错误
#[test]
fn constraint_define_missing_name() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "define", "--type", "plot", "--scope", "world"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 查询存在的约束（JSON 格式）
#[test]
fn constraint_render_single_json() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("constraintType").is_some(), "缺字段 constraintType");
    assert!(actual.get("scope").is_some(), "缺字段 scope");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert!(actual.get("severity").is_some(), "缺字段 severity");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["constraintType"].as_str().unwrap_or(""), "plot");
    assert_eq!(actual["scope"].as_str().unwrap_or(""), "world");
    assert_eq!(actual["severity"].as_str().unwrap_or(""), "hard");
}


/// Scenario: 查询存在的约束（人读格式）
#[test]
fn constraint_render_single_human() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "时间线一致性"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("时间线一致性"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Content:"));
}


/// Scenario: 查询不存在的约束
#[test]
fn constraint_render_single_not_found() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "不存在", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "constraint_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝查询
#[test]
fn constraint_render_single_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 列出所有约束（JSON 格式）
#[test]
fn constraint_list_json() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("constraints").is_some(), "缺字段 constraints");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 5);
}


/// Scenario: 按 scope 前缀过滤
#[test]
fn constraint_list_scope_filter() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "list", "--scope", "volume:", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 1);
}


/// Scenario: 按 severity 过滤
#[test]
fn constraint_list_severity_filter() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "list", "--severity", "hard", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 2);
}


/// Scenario: 无约束时返回空列表
#[test]
fn constraint_list_empty() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["constraint", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 0);
}


/// Scenario: 世界未初始化时拒绝列出
#[test]
fn constraint_list_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["constraint", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 列出所有约束（人读格式）
#[test]
fn constraint_list_human_readable() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "list"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("Type"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Scope"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Severity"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Created At"));
}


/// Scenario: 定义任意格式内容
#[test]
fn constraint_define_arbitrary_content() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["content"].as_str().unwrap_or(""), "这是一段无结构的纯文本约束");
}


/// Scenario: 定义空内容时不报错
#[test]
fn constraint_define_empty_content() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "空内容", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert_eq!(actual["content"].as_str().unwrap_or(""), "");
}


/// Scenario: 渲染本章相关约束注入 LLM 视图（JSON 格式）
#[test]
fn constraint_render_chapter_llm_json() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "chapter", "--chapter-id", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("view").is_some(), "缺字段 view");
    assert!(actual.get("scope").is_some(), "缺字段 scope");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("constraints").is_some(), "缺字段 constraints");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "llm");
    assert_eq!(actual["scope"].as_str().unwrap_or(""), "chapter");
    assert_eq!(actual["chapterId"].as_str().unwrap_or(""), "chapter-001");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 5);
}


/// Scenario: 渲染全局约束 LLM 视图
#[test]
fn constraint_render_world_llm() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "world", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("view").is_some(), "缺字段 view");
    assert!(actual.get("scope").is_some(), "缺字段 scope");
    assert!(actual.get("constraints").is_some(), "缺字段 constraints");
    assert_eq!(actual["scope"].as_str().unwrap_or(""), "world");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 3);
}


/// Scenario: 渲染卷级约束 human 视图（人读格式）
#[test]
fn constraint_render_volume_human() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "human", "--scope", "volume", "--volume-id", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("View: human"));
}


/// Scenario: chapter scope 缺少 --chapter-id 时返回参数错误
#[test]
fn constraint_render_chapter_missing_chapter_id() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "chapter", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: volume scope 缺少 --volume-id 或 --chapter-id 时返回参数错误
#[test]
fn constraint_render_volume_missing_locator() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "volume", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: volume scope 用 --volume-id 定位卷
#[test]
fn constraint_render_volume_by_volume_id() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "volume", "--volume-id", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("view").is_some(), "缺字段 view");
    assert!(actual.get("scope").is_some(), "缺字段 scope");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("constraints").is_some(), "缺字段 constraints");
    assert_eq!(actual["scope"].as_str().unwrap_or(""), "volume");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 4);
}


/// Scenario: volume-id 指向的卷不存在时返回资源不存在
#[test]
fn constraint_render_volume_not_found() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "volume", "--volume-id", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 受控 view 名非法时返回参数错误
#[test]
fn constraint_render_invalid_view() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "invalid", "--scope", "world", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 受控 scope 名非法时返回参数错误
#[test]
fn constraint_render_invalid_scope() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "invalid", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 受控形态与单条形态参数互斥
#[test]
fn constraint_render_forms_mutually_exclusive() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "world", "--type", "plot", "--name", "时间线一致性", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 仅出现 --view 无 --scope 时返回参数错误
#[test]
fn constraint_render_view_without_scope() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: chapter-id 指向的章节不存在时返回资源不存在
#[test]
fn constraint_render_chapter_not_found() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "chapter", "--chapter-id", "chapter-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝渲染
#[test]
fn constraint_render_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "world", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 受控 scope 下无匹配约束时返回空数组
#[test]
fn constraint_render_scope_empty() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["constraint", "render", "--view", "llm", "--scope", "world", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["constraints"].as_array().expect("字段 constraints 应为数组").len(), 0);
}


/// Scenario: 单条精确形态行为不变
#[test]
fn constraint_render_single_form_unchanged() {
    let dir = setup_fixture("setup-constraints");
    let out = novel()
        .args(["constraint", "render", "--type", "plot", "--scope", "world", "--name", "时间线一致性", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("constraintType").is_some(), "缺字段 constraintType");
    assert!(actual.get("scope").is_some(), "缺字段 scope");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert!(actual.get("severity").is_some(), "缺字段 severity");
    assert_eq!(actual["scope"].as_str().unwrap_or(""), "world");
}


