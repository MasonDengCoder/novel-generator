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

/// Scenario: 全部门禁满足时允许进入 review
#[test]
fn guard_review_all_gates_ok() {
    let dir = setup_fixture("setup-chapter-ready-for-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "review");
}


/// Scenario: 正文未写入时阻断进入 review
#[test]
fn guard_review_no_content_blocked() {
    let dir = setup_fixture("setup-chapter-drafting");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 存在 hard 违规时阻断进入 review
#[test]
fn guard_review_hard_violation_blocked() {
    let dir = setup_fixture("setup-chapter-hard-violation");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(String::from_utf8_lossy(&out.stdout).contains("hard"));
}


/// Scenario: 裁决未达成时阻断进入 review
#[test]
fn guard_review_verdict_not_achieved() {
    let dir = setup_fixture("setup-chapter-no-verdict");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(String::from_utf8_lossy(&out.stdout).contains("裁决"));
}


/// Scenario: 裁决或检查 stale 时阻断进入 review
#[test]
fn guard_review_stale_blocked() {
    let dir = setup_fixture("setup-chapter-stale");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(String::from_utf8_lossy(&out.stdout).contains("stale"));
}


/// Scenario: 整体验证通过时允许进入 approved
#[test]
fn guard_approved_all_ok() {
    let dir = setup_fixture("setup-chapter-at-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "approved", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "approved");
}


/// Scenario: 裁决在 review 期间被置为未达成时阻断 approved
#[test]
fn guard_approved_verdict_unachieved() {
    let dir = setup_fixture("setup-chapter-review-verdict-unachieved");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "approved", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 正文在 review 期间被外部修改时阻断 approved
#[test]
fn guard_approved_external_modification() {
    let dir = setup_fixture("setup-chapter-review-modified");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "approved", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 回退不要求门禁
#[test]
fn guard_backward_no_gates() {
    let dir = setup_fixture("setup-chapter-review-hard-violation");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "drafting", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "drafting");
}


/// Scenario: 回退时正文被外部修改仍阻断
#[test]
fn guard_backward_external_modification() {
    let dir = setup_fixture("setup-chapter-review-modified");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "drafting", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 多项门禁同时失败时报告全部
#[test]
fn guard_multiple_failures_reported() {
    let dir = setup_fixture("setup-chapter-hard-violation");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(String::from_utf8_lossy(&out.stdout).contains("hard"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("裁决"));
}


/// Scenario: 测试门禁满足的推进成功
#[test]
fn guard_test_gate_ok_advance() {
    let dir = setup_fixture("setup-chapter-ready-for-review");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "review");
}


/// Scenario: 测试 hard 违规阻断
#[test]
fn guard_test_hard_violation() {
    let dir = setup_fixture("setup-chapter-hard-violation");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 测试裁决未达成阻断
#[test]
fn guard_test_verdict_not_achieved() {
    let dir = setup_fixture("setup-chapter-no-verdict");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "precondition_blocked");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 测试 hash 不匹配阻断
#[test]
fn guard_test_hash_mismatch() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "status", "chapter-001", "review", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


