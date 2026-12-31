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

/// Scenario: Create emergence with minimal fields
#[test]
fn em_create_minimal() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "create", "1", "--title", "测试涌现", "--description", "测试描述", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("discoveredAt").is_some(), "缺字段 discoveredAt");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "pending");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
}


/// Scenario: Create emergence associated with chapter
#[test]
fn em_create_with_chapter() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "create", "1", "--title", "章节涌现", "--description", "描述", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["chapterId"].as_str().unwrap_or(""), "chapter-001");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "pending");
}


/// Scenario: Create emergence in non-existent volume
#[test]
fn em_create_volume_not_found() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "create", "999", "--title", "T", "--description", "D", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Create emergence with non-existent chapter
#[test]
fn em_create_chapter_not_found() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "create", "1", "--title", "T", "--description", "D", "--chapter", "ch-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Rate pending emergence with valid score
#[test]
fn em_rate_pending_valid() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "rate", "em-1-1", "--impact", "8", "--coherence", "8", "--cost", "8", "--urgency", "8", "--rating", "8", "--reason", "高影响", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "rated");
    assert_eq!(actual["rating"].as_i64().expect("字段 rating 应为数值"), 8);
    assert!(actual.get("ratingReason").is_some(), "缺字段 ratingReason");
    assert!(actual.get("ratedAt").is_some(), "缺字段 ratedAt");
}


/// Scenario: Rate with minimum score
#[test]
fn em_rate_min_score() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "rate", "em-1-1", "--impact", "0", "--coherence", "0", "--cost", "0", "--urgency", "0", "--rating", "0", "--reason", "无价值", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["rating"].as_i64().expect("字段 rating 应为数值"), 0);
}


/// Scenario: Rate with maximum score
#[test]
fn em_rate_max_score() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "rate", "em-1-1", "--impact", "10", "--coherence", "10", "--cost", "10", "--urgency", "10", "--rating", "10", "--reason", "关键情节", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["rating"].as_i64().expect("字段 rating 应为数值"), 10);
}


/// Scenario: Rate with invalid score
#[test]
fn em_rate_invalid_score() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "rate", "em-1-1", "--impact", "5", "--coherence", "5", "--cost", "5", "--urgency", "5", "--rating", "11", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Rate emergence not in pending state
#[test]
fn em_rate_not_pending() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "rate", "em-1-2", "--impact", "7", "--coherence", "7", "--cost", "7", "--urgency", "7", "--rating", "7", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Rate non-existent emergence
#[test]
fn em_rate_not_found() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "rate", "em-1-99", "--impact", "5", "--coherence", "5", "--cost", "5", "--urgency", "5", "--rating", "5", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Rate with --json outputs structured emergence object
#[test]
fn em_rate_json_schema() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "rate", "em-1-1", "--impact", "8", "--coherence", "8", "--cost", "8", "--urgency", "8", "--rating", "8", "--reason", "高影响", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("rating").is_some(), "缺字段 rating");
    assert!(actual.get("ratingReason").is_some(), "缺字段 ratingReason");
    assert!(actual.get("ratedAt").is_some(), "缺字段 ratedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "rated");
    assert_eq!(actual["rating"].as_i64().expect("字段 rating 应为数值"), 8);
}


/// Scenario: Accept rated emergence
#[test]
fn em_decide_accept() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-2", "--decision", "accept", "--reason", "采纳", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "decided");
    assert_eq!(actual["decision"].as_str().unwrap_or(""), "accept");
    assert!(actual.get("decisionReason").is_some(), "缺字段 decisionReason");
    assert!(actual.get("decidedAt").is_some(), "缺字段 decidedAt");
}


/// Scenario: Defer rated emergence
#[test]
fn em_decide_defer() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-2", "--decision", "defer", "--reason", "延后", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["decision"].as_str().unwrap_or(""), "defer");
}


/// Scenario: Reject rated emergence
#[test]
fn em_decide_reject() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-2", "--decision", "reject", "--reason", "拒绝", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["decision"].as_str().unwrap_or(""), "reject");
}


/// Scenario: Decide on non-rated emergence
#[test]
fn em_decide_non_rated() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-1", "--decision", "accept", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Decide with invalid decision value
#[test]
fn em_decide_invalid_decision() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-2", "--decision", "maybe", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Decide on non-existent emergence
#[test]
fn em_decide_not_found() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-99", "--decision", "accept", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Decide with --json outputs structured emergence object
#[test]
fn em_decide_json_schema() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-2", "--decision", "accept", "--reason", "采纳", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("decision").is_some(), "缺字段 decision");
    assert!(actual.get("decisionReason").is_some(), "缺字段 decisionReason");
    assert!(actual.get("decidedAt").is_some(), "缺字段 decidedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "decided");
    assert_eq!(actual["decision"].as_str().unwrap_or(""), "accept");
}


/// Scenario: Execute accepted emergence with chapter target
#[test]
fn em_execute_accepted() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-3", "--target", "chapter-001", "--note", "已执行", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "executed");
    assert_eq!(actual["executionTarget"].as_str().unwrap_or(""), "chapter-001");
    assert!(actual.get("executionNote").is_some(), "缺字段 executionNote");
    assert!(actual.get("executedAt").is_some(), "缺字段 executedAt");
}


/// Scenario: Execute with non-existent target chapter
#[test]
fn em_execute_target_not_found() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-3", "--target", "ch-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Execute emergence with defer decision
#[test]
fn em_execute_defer() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-4", "--target", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Execute emergence with reject decision
#[test]
fn em_execute_reject() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-5", "--target", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Execute non-decided emergence
#[test]
fn em_execute_non_decided() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-2", "--target", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Execute with --json outputs structured emergence object
#[test]
fn em_execute_json_schema() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-3", "--target", "chapter-001", "--note", "执行", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("executionTarget").is_some(), "缺字段 executionTarget");
    assert!(actual.get("executionNote").is_some(), "缺字段 executionNote");
    assert!(actual.get("executedAt").is_some(), "缺字段 executedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "executed");
}


/// Scenario: Archive executed emergence
#[test]
fn em_archive_executed() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "archive", "em-1-6", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "archived");
    assert!(actual.get("archivedAt").is_some(), "缺字段 archivedAt");
}


/// Scenario: Archive non-executed emergence
#[test]
fn em_archive_non_executed() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "archive", "em-1-3", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Modify archived emergence
#[test]
fn em_modify_archived_rate() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "rate", "em-1-7", "--impact", "5", "--coherence", "5", "--cost", "5", "--urgency", "5", "--rating", "5", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_archived");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Modify archived emergence
#[test]
fn em_modify_archived_decide() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-7", "--decision", "accept", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_archived");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Modify archived emergence
#[test]
fn em_modify_archived_execute() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-7", "--target", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_archived");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Archive with --json outputs structured emergence object
#[test]
fn em_archive_json_schema() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "archive", "em-1-6", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("archivedAt").is_some(), "缺字段 archivedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "archived");
}


/// Scenario: List all emergences in volume
#[test]
fn em_list_all_human() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "list", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("em-1-7"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("archived"));
}


/// Scenario: List emergences filtered by status
#[test]
fn em_list_filter_rated() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "list", "1", "--status", "rated", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["emergences"].as_array().expect("字段 emergences 应为数组").len(), 1);
}


/// Scenario: List emergences filtered by status
#[test]
fn em_list_filter_decided() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "list", "1", "--status", "decided", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["emergences"].as_array().expect("字段 emergences 应为数组").len(), 3);
}


/// Scenario: List emergences in JSON format
#[test]
fn em_list_json_schema() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("emergences").is_some(), "缺字段 emergences");
    assert_eq!(actual["emergences"].as_array().expect("字段 emergences 应为数组").len(), 7);
}


/// Scenario: List emergences for empty volume
#[test]
fn em_list_empty_volume() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["emergence", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["emergences"].as_array().expect("字段 emergences 应为数组").len(), 0);
}


/// Scenario: List emergences for non-existent volume
#[test]
fn em_list_volume_not_found() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "list", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Get existing emergence
#[test]
fn em_get_human() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "get", "em-1-3"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("em-1-3"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("涌现3"));
}


/// Scenario: Get emergence with JSON output
#[test]
fn em_get_json() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "get", "em-1-1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("discoveredAt").is_some(), "缺字段 discoveredAt");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "pending");
}


/// Scenario: Get non-existent emergence
#[test]
fn em_get_not_found() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "get", "em-1-99", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Skip rating phase
#[test]
fn em_skip_rating_phase() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "decide", "em-1-1", "--decision", "accept", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Skip decision phase
#[test]
fn em_skip_decision_phase() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "execute", "em-1-2", "--target", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Skip execution phase
#[test]
fn em_skip_execution_phase() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "archive", "em-1-3", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Backward state transition
#[test]
fn em_backward_transition() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "rate", "em-1-3", "--impact", "5", "--coherence", "5", "--cost", "5", "--urgency", "5", "--rating", "5", "--reason", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "invalid_state_transition");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: JSON output schema validation
#[test]
fn em_contract_json_schema_version() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "get", "em-1-7", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("status").is_some(), "缺字段 status");
}


/// Scenario: Structured error format
#[test]
fn em_contract_structured_error() {
    let dir = setup_fixture("setup-emergence-states");
    let out = novel()
        .args(["emergence", "get", "em-1-99", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "emergence_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("errorId").is_some(), "缺字段 errorId");
    assert!(actual.get("category").is_some(), "缺字段 category");
    assert!(actual.get("exitCode").is_some(), "缺字段 exitCode");
    assert!(actual.get("message").is_some(), "缺字段 message");
}


/// Scenario: emergence get 成功路径契约测试覆盖 JSON schema
#[test]
fn em_contract_get_json_schema() {
    let dir = setup_fixture("setup-emergence-world");
    let out = novel()
        .args(["emergence", "get", "em-1-1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("discoveredAt").is_some(), "缺字段 discoveredAt");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "pending");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
}


