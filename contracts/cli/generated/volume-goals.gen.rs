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

/// Scenario: 成功设置卷目标
#[test]
fn volume_goals_set_success() {
    let dir = setup_fixture("setup-minimal-world-with-volume-and-node");
    let out = novel()
        .args(["volume", "goal", "set", "1", "mp-1-001", "--description", "完成主线A"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("设置卷目标成功"));
}


/// Scenario: 同一卷可以设置多个目标
#[test]
fn volume_goals_set_multiple() {
    let dir = setup_fixture("setup-volume-achieved-goal");
    let out = novel()
        .args(["volume", "goal", "get", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["goals"].as_array().expect("字段 goals 应为数组").len(), 2);
}


/// Scenario: 卷不存在时拒绝设置目标
#[test]
fn volume_goals_set_volume_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "goal", "set", "999", "mp-1-001"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: 主线节点 ID 格式验证
#[test]
fn volume_goals_set_invalid_node_id() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "goal", "set", "1", "node@bad"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 归档卷不可设置新目标
#[test]
fn volume_goals_set_archived_volume() {
    let dir = setup_fixture("setup-volume-archived");
    let out = novel()
        .args(["volume", "goal", "set", "1", "mp-1-001"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


/// Scenario: 成功查询卷目标（人读格式）
#[test]
fn volume_goals_get_human() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "goal", "get", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("主线节点 ID"));
}


/// Scenario: 成功查询卷目标（JSON 格式）
#[test]
fn volume_goals_get_json() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "goal", "get", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("goals").is_some(), "缺字段 goals");
    assert_eq!(actual["goals"].as_array().expect("字段 goals 应为数组").len(), 2);
}


/// Scenario: 无目标时返回空列表
#[test]
fn volume_goals_get_empty() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "goal", "get", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["goals"].as_array().expect("字段 goals 应为数组").len(), 0);
}


/// Scenario: 卷不存在时报错
#[test]
fn volume_goals_get_volume_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "goal", "get", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 默认创建必达目标
#[test]
fn volume_goals_default_mandatory() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 创建可选目标
#[test]
fn volume_goals_optional() {
    let dir = setup_fixture("setup-volume-optional-goal");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 封卷检查只验证必达目标
#[test]
fn volume_goals_seal_only_mandatory() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 所有必达目标已达成时通过检查
#[test]
fn volume_goals_all_mandatory_achieved() {
    let dir = setup_fixture("setup-volume-achieved-goal");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 存在未达成必达目标时阻断
#[test]
fn volume_goals_unachieved_mandatory_block() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 成功删除卷目标
#[test]
fn volume_goals_remove_success() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "goal", "remove", "1", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("删除卷目标成功"));
}


/// Scenario: 目标不存在时报错
#[test]
fn volume_goals_remove_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "goal", "remove", "1", "999"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: 已封卷的卷不可删除目标
#[test]
fn volume_goals_remove_sealed() {
    let dir = setup_fixture("setup-sealed-volume");
    let out = novel()
        .args(["volume", "goal", "remove", "2", "999"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


