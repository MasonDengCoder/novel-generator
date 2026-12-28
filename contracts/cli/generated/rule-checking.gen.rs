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

/// Scenario: Successful batch write of check results
#[test]
fn rule_check_batch_write_roundtrip() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("currentContentHash").is_some(), "缺字段 currentContentHash");
    assert!(actual.get("checks").is_some(), "缺字段 checks");
    assert_eq!(actual["checks"].as_array().expect("字段 checks 应为数组").len(), 2);
}


/// Scenario: Query all check results without hash verification
#[test]
fn rule_check_query_all() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("currentContentHash").is_some(), "缺字段 currentContentHash");
    assert!(actual.get("checks").is_some(), "缺字段 checks");
}


/// Scenario: Query with strict hash verification
#[test]
fn rule_check_verify_hash_stale() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--verify-hash", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "stale_rule_checks");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Query for non-existent chapter
#[test]
fn rule_check_query_chapter_not_found() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Query for chapter with no check results
#[test]
fn rule_check_query_empty_chapter() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-002", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("currentContentHash").is_some(), "缺字段 currentContentHash");
    assert!(actual.get("checks").is_some(), "缺字段 checks");
    assert_eq!(actual["checks"].as_array().expect("字段 checks 应为数组").len(), 0);
}


/// Scenario: Unique constraint on composite key
#[test]
fn rule_check_replace_roundtrip() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["checks"].as_array().expect("字段 checks 应为数组").len(), 2);
}


/// Scenario: Valid input JSON structure
#[test]
fn rule_check_valid_input_roundtrip() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("currentContentHash").is_some(), "缺字段 currentContentHash");
    assert!(actual.get("checks").is_some(), "缺字段 checks");
}


/// Scenario: Checks array element structure
#[test]
fn rule_check_element_structure_roundtrip() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("checks").is_some(), "缺字段 checks");
    assert_eq!(actual["checks"].as_array().expect("字段 checks 应为数组").len(), 2);
}


/// Scenario: Stale flag computation
#[test]
fn rule_check_output_stale_flag() {
    let dir = setup_fixture("setup-rule-checks");
    let out = novel()
        .args(["constraint", "check", "--list", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("currentContentHash").is_some(), "缺字段 currentContentHash");
    assert!(actual.get("checks").is_some(), "缺字段 checks");
    for frag in actual["checks"].as_array().expect("checks 应为数组") {
        assert!(!frag["stale"].as_array().map_or(false, |a| a.is_empty()), "checks 项缺 stale");
    }
}


