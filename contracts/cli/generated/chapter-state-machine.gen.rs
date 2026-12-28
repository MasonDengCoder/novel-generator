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

/// Scenario: 成功前向推进至 drafting
#[test]
fn state_forward_drafting() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "drafting", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "drafting");
}


/// Scenario: 成功推进至 review（门禁已满足）
#[test]
fn state_forward_review_gate_ok() {
    let dir = setup_fixture("setup-chapter-ready-for-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "review");
}


/// Scenario: 成功推进至 approved（门禁已满足）
#[test]
fn state_forward_approved_gate_ok() {
    let dir = setup_fixture("setup-chapter-at-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "approved", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "approved");
}


/// Scenario: 非法目标状态值
#[test]
fn state_invalid_target_value() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "foo"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 非法状态转换路径
#[test]
fn state_illegal_path_blocked() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "approved", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 终态不可转换
#[test]
fn state_terminal_no_transition() {
    let dir = setup_fixture("setup-approved-chapter");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "drafting", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 合法回退至 drafting
#[test]
fn state_backward_drafting() {
    let dir = setup_fixture("setup-chapter-at-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "drafting", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "drafting");
}


/// Scenario: 合法回退至 outline
#[test]
fn state_backward_outline() {
    let dir = setup_fixture("setup-chapter-at-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "outline", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "outline");
}


/// Scenario: 门禁检查失败时不修改状态
#[test]
fn state_gate_failure_no_modify() {
    let dir = setup_fixture("setup-chapter-hard-violation");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 正文被外部修改时拒绝推进
#[test]
fn state_external_modification_blocked() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "drafting", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝推进
#[test]
fn state_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 章节不存在时拒绝推进
#[test]
fn state_chapter_not_found() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "status", "chapter-999", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 查询章节时返回状态
#[test]
fn state_query_returns_status() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "outline");
}


