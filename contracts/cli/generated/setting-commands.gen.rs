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

/// Scenario: 设置新配置项
#[test]
fn setting_set_new_roundtrip() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "get", "pov", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("value").is_some(), "缺字段 value");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["name"].as_str().unwrap_or(""), "pov");
    assert_eq!(actual["value"].as_str().unwrap_or(""), "第一人称");
}


/// Scenario: 覆盖已存在的配置项
#[test]
fn setting_set_upsert_roundtrip() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "get", "world-style", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("value").is_some(), "缺字段 value");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["name"].as_str().unwrap_or(""), "world-style");
    assert_eq!(actual["value"].as_str().unwrap_or(""), "奇幻史诗");
}


/// Scenario: 世界未初始化时拒绝设置
#[test]
fn setting_set_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["setting", "set", "key", "value"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


/// Scenario: 查询存在的配置项（人读格式）
#[test]
fn setting_get_human_readable() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "get", "world-style"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("world-style: 奇幻史诗"));
}


/// Scenario: 查询存在的配置项（JSON 格式）
#[test]
fn setting_get_json() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "get", "world-style", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("value").is_some(), "缺字段 value");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["name"].as_str().unwrap_or(""), "world-style");
    assert_eq!(actual["value"].as_str().unwrap_or(""), "奇幻史诗");
}


/// Scenario: 查询不存在的配置项
#[test]
fn setting_get_not_found() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "get", "non-existent-key", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "setting_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝查询
#[test]
fn setting_get_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["setting", "get", "key", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 列出所有配置项（人读格式）
#[test]
fn setting_list_human_readable() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "list"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("Name"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Value"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Created At"));
}


/// Scenario: 列出所有配置项（JSON 格式）
#[test]
fn setting_list_json() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("settings").is_some(), "缺字段 settings");
    assert_eq!(actual["settings"].as_array().expect("字段 settings 应为数组").len(), 2);
}


/// Scenario: 无配置项时返回空列表
#[test]
fn setting_list_empty() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["setting", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("settings").is_some(), "缺字段 settings");
    assert_eq!(actual["settings"].as_array().expect("字段 settings 应为数组").len(), 0);
}


/// Scenario: 世界未初始化时拒绝列出
#[test]
fn setting_list_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["setting", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 渲染 llm 视图（JSON 格式）
#[test]
fn setting_render_llm_json() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "llm", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("view").is_some(), "缺字段 view");
    assert!(actual.get("settings").is_some(), "缺字段 settings");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "llm");
    for frag in actual["settings"].as_array().expect("settings 应为数组") {
        assert!(!frag["sourceRefs"].as_array().map_or(false, |a| a.is_empty()), "settings 项缺 sourceRefs");
    }
}


/// Scenario: 渲染 full 视图（人读格式）
#[test]
fn setting_render_full_human() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "full"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("View: full"));
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_intro() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "intro", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "intro");
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_four_poles() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "four-poles", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "four-poles");
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_world() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "world", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "world");
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_style() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "style", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "style");
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_summary() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "summary", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "summary");
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_full() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "full", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "full");
}


/// Scenario: 渲染各受控 view 名
#[test]
fn setting_render_view_llm() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "llm", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "llm");
}


/// Scenario: 受控 view 名非法时返回参数错误
#[test]
fn setting_render_invalid_view() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "invalid", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 缺少 --view 参数时返回参数错误
#[test]
fn setting_render_missing_view() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 世界未初始化时拒绝渲染
#[test]
fn setting_render_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["setting", "render", "--view", "llm", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 无设定项时返回空 settings 数组
#[test]
fn setting_render_empty_settings() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["setting", "render", "--view", "full", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["settings"].as_array().expect("字段 settings 应为数组").len(), 0);
}


/// Scenario: llm 视图为预算内固定组合
#[test]
fn setting_render_llm_fixed_combo() {
    let dir = setup_fixture("setup-settings");
    let out = novel()
        .args(["setting", "render", "--view", "llm", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("settings").is_some(), "缺字段 settings");
    for frag in actual["settings"].as_array().expect("settings 应为数组") {
        assert!(!frag["sourceRefs"].as_array().map_or(false, |a| a.is_empty()), "settings 项缺 sourceRefs");
    }
}


