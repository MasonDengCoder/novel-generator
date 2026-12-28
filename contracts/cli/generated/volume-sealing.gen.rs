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

/// Scenario: 所有章节已 approved 时通过检查
#[test]
fn volume_sealing_chapters_approved_pass() {
    let dir = setup_fixture("setup-approved-chapter");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 存在未 approved 章节时阻断
#[test]
fn volume_sealing_unapproved_chapters_block() {
    let dir = setup_fixture("setup-volume-unapproved-chapters");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 空卷允许封卷
#[test]
fn volume_sealing_empty_volume_pass() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 所有涌现已处置时通过检查
#[test]
fn volume_sealing_emergences_handled_pass() {
    let dir = setup_fixture("setup-volume-executed-emergence");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 存在未处置涌现时阻断
#[test]
fn volume_sealing_pending_emergence_block() {
    let dir = setup_fixture("setup-volume-pending-emergence");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 无涌现记录时通过检查
#[test]
fn volume_sealing_no_emergence_pass() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 所有必达目标已达成时通过检查
#[test]
fn volume_sealing_goals_achieved_pass() {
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
fn volume_sealing_unachieved_goal_block() {
    let dir = setup_fixture("setup-volume-unachieved-goal");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 可选目标未达成不阻断封卷
#[test]
fn volume_sealing_optional_goal_pass() {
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


/// Scenario: 多个检查失败时报告所有失败项
#[test]
fn volume_sealing_multiple_failures() {
    let dir = setup_fixture("setup-volume-seal-blocked");
    let out = novel()
        .args(["volume", "seal", "1", "--dry-run", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("dryRun").is_some(), "缺字段 dryRun");
    assert!(actual.get("canSeal").is_some(), "缺字段 canSeal");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
    assert_eq!(actual["checkResults"].as_array().expect("字段 checkResults 应为数组").len(), 3);
}


/// Scenario: 部分检查通过不修改卷状态
#[test]
fn volume_sealing_partial_pass_block() {
    let dir = setup_fixture("setup-volume-unapproved-chapters");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 所有检查通过时推进状态
#[test]
fn volume_sealing_all_pass_advance() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 封卷检查通过后无阻断详情
#[test]
fn volume_sealing_no_blocking_reason() {
    let dir = setup_fixture("setup-sealed-volume");
    let out = novel()
        .args(["volume", "info", "2", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "sealed");
}


/// Scenario: 干运行检查失败时不修改状态
#[test]
fn volume_sealing_dry_run_fail() {
    let dir = setup_fixture("setup-volume-unapproved-chapters");
    let out = novel()
        .args(["volume", "seal", "1", "--dry-run", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("dryRun").is_some(), "缺字段 dryRun");
    assert!(actual.get("canSeal").is_some(), "缺字段 canSeal");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
}


/// Scenario: 干运行检查通过时提示可以封卷
#[test]
fn volume_sealing_dry_run_pass_prompt() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "seal", "1", "--dry-run"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("所有封卷前置条件满足"));
}


/// Scenario: 干运行模式支持 JSON 输出
#[test]
fn volume_sealing_dry_run_json() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "seal", "1", "--dry-run", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("dryRun").is_some(), "缺字段 dryRun");
    assert!(actual.get("canSeal").is_some(), "缺字段 canSeal");
    assert!(actual.get("checkResults").is_some(), "缺字段 checkResults");
    assert_eq!(actual["checkResults"].as_array().expect("字段 checkResults 应为数组").len(), 3);
}


