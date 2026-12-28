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

/// Scenario: Create thread with minimal fields
#[test]
fn thread_create_minimal() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["thread", "create", "1", "--name", "revenge-arc", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["id"].as_str().unwrap_or(""), "th-1-001");
    assert_eq!(actual["name"].as_str().unwrap_or(""), "revenge-arc");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "active");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
}


/// Scenario: Create thread with description
#[test]
fn thread_create_with_description() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["thread", "create", "1", "--name", "mentor-relationship", "--description", "Development of protagonist and mentor bond", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["id"].as_str().unwrap_or(""), "th-1-001");
    assert_eq!(actual["name"].as_str().unwrap_or(""), "mentor-relationship");
    assert_eq!(actual["description"].as_str().unwrap_or(""), "Development of protagonist and mentor bond");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "active");
}


/// Scenario: Create thread with duplicate name in same volume
#[test]
fn thread_create_duplicate_name() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "create", "1", "--name", "复仇线", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(4).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "thread_name_conflict");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Create thread in non-existent volume
#[test]
fn thread_create_volume_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["thread", "create", "999", "--name", "test-thread", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Bind thread to chapter with default type
#[test]
fn thread_bind_default_type() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "bind", "th-1-002", "--chapter", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("已绑定"));
}


/// Scenario: Bind thread with specific type
#[test]
fn thread_bind_specific_type() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "bind", "th-1-002", "--chapter", "chapter-002", "--type", "develop", "--note", "Mentor teaches combat skills"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("已绑定"));
}


/// Scenario: Bind same thread to same chapter twice
#[test]
fn thread_bind_duplicate_binding() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "bind", "th-1-001", "--chapter", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().code(4).get_output().clone();
}


/// Scenario: Bind non-existent thread
#[test]
fn thread_bind_not_found() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "bind", "th-999-99", "--chapter", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: Bind thread to non-existent chapter
#[test]
fn thread_bind_chapter_not_found() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "bind", "th-1-001", "--chapter", "chapter-999"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: Bind thread with invalid type
#[test]
fn thread_bind_invalid_type() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "bind", "th-1-002", "--chapter", "chapter-001", "--type", "invalid"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: List threads in JSON format
#[test]
fn thread_list_json() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("threads").is_some(), "缺字段 threads");
    assert_eq!(actual["threads"].as_array().expect("字段 threads 应为数组").len(), 2);
}


/// Scenario: List threads for empty volume
#[test]
fn thread_list_empty() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["thread", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("threads").is_some(), "缺字段 threads");
    assert_eq!(actual["threads"].as_array().expect("字段 threads 应为数组").len(), 0);
}


/// Scenario: List threads for non-existent volume
#[test]
fn thread_list_volume_not_found() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "list", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Query threads in JSON format
#[test]
fn thread_query_json() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "query", "--chapter", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("bindings").is_some(), "缺字段 bindings");
    assert_eq!(actual["bindings"].as_array().expect("字段 bindings 应为数组").len(), 1);
}


/// Scenario: Query chapter with no bindings
#[test]
fn thread_query_empty() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "query", "--chapter", "chapter-002", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("bindings").is_some(), "缺字段 bindings");
    assert_eq!(actual["bindings"].as_array().expect("字段 bindings 应为数组").len(), 0);
}


/// Scenario: Query non-existent chapter
#[test]
fn thread_query_chapter_not_found() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "query", "--chapter", "chapter-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Update thread to paused
#[test]
fn thread_update_paused() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "update", "th-1-001", "--status", "paused"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("paused"));
}


/// Scenario: Update thread to resolved
#[test]
fn thread_update_resolved() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "update", "th-1-001", "--status", "resolved"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("resolved"));
}


/// Scenario: Update with invalid status
#[test]
fn thread_update_invalid_status() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "update", "th-1-001", "--status", "invalid"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: Update non-existent thread
#[test]
fn thread_update_not_found() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "update", "th-999-99", "--status", "paused"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: JSON output schema validation
#[test]
fn thread_contract_schema_version() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("threads").is_some(), "缺字段 threads");
}


/// Scenario: Structured error format
#[test]
fn thread_contract_error_envelope() {
    let dir = setup_fixture("setup-thread-world");
    let out = novel()
        .args(["thread", "create", "1", "--name", "复仇线", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(4).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "thread_name_conflict");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("errorId").is_some(), "缺字段 errorId");
    assert!(actual.get("category").is_some(), "缺字段 category");
    assert!(actual.get("exitCode").is_some(), "缺字段 exitCode");
    assert!(actual.get("message").is_some(), "缺字段 message");
}


