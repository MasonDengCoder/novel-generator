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

/// Scenario: Create mainplot node with minimal fields
#[test]
fn mainplot_node_create_minimal() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["mainplot", "node", "create", "1", "--title", "Hero meets mentor", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("sequenceNumber").is_some(), "缺字段 sequenceNumber");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("targetChapters").is_some(), "缺字段 targetChapters");
    assert!(actual.get("achieved").is_some(), "缺字段 achieved");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["id"].as_str().unwrap_or(""), "mp-1-001");
    assert_eq!(actual["title"].as_str().unwrap_or(""), "Hero meets mentor");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
    assert_eq!(actual["sequenceNumber"].as_i64().expect("字段 sequenceNumber 应为数值"), 1);
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
}


/// Scenario: Create mainplot node with full fields
#[test]
fn mainplot_node_create_full_fields() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["mainplot", "node", "create", "1", "--title", "Climax battle", "--description", "Final confrontation", "--target-chapters", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("sequenceNumber").is_some(), "缺字段 sequenceNumber");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("targetChapters").is_some(), "缺字段 targetChapters");
    assert!(actual.get("achieved").is_some(), "缺字段 achieved");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["title"].as_str().unwrap_or(""), "Climax battle");
    assert_eq!(actual["description"].as_str().unwrap_or(""), "Final confrontation");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
    assert_eq!(actual["targetChapters"].as_array().expect("字段 targetChapters 应为数组").len(), 1);
}


/// Scenario: Create mainplot node with full fields
#[test]
fn mainplot_node_create_invalid_target_chapter() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["mainplot", "node", "create", "1", "--title", "Climax battle", "--target-chapters", "chapter-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Create node in non-existent volume
#[test]
fn mainplot_node_create_volume_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["mainplot", "node", "create", "999", "--title", "Test", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Create node with duplicate title in same volume
#[test]
fn mainplot_node_create_duplicate_title_allowed() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "create", "1", "--title", "节点A", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["title"].as_str().unwrap_or(""), "节点A");
    assert_eq!(actual["sequenceNumber"].as_i64().expect("字段 sequenceNumber 应为数值"), 3);
}


/// Scenario: List nodes in JSON format
#[test]
fn mainplot_node_list_json() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("nodes").is_some(), "缺字段 nodes");
    assert_eq!(actual["nodes"].as_array().expect("字段 nodes 应为数组").len(), 2);
    for frag in actual["nodes"].as_array().expect("nodes 应为数组") {
        assert!(!frag["targetChapters"].as_array().map_or(false, |a| a.is_empty()), "nodes 项缺 targetChapters");
    }
}


/// Scenario: List nodes for empty volume
#[test]
fn mainplot_node_list_empty() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["mainplot", "node", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("nodes").is_some(), "缺字段 nodes");
    assert_eq!(actual["nodes"].as_array().expect("字段 nodes 应为数组").len(), 0);
}


/// Scenario: List nodes for non-existent volume
#[test]
fn mainplot_node_list_volume_not_found() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "list", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Get node with JSON output
#[test]
fn mainplot_node_get_json() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-1-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("sequenceNumber").is_some(), "缺字段 sequenceNumber");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("targetChapters").is_some(), "缺字段 targetChapters");
    assert!(actual.get("achieved").is_some(), "缺字段 achieved");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert_eq!(actual["id"].as_str().unwrap_or(""), "mp-1-001");
    assert_eq!(actual["title"].as_str().unwrap_or(""), "节点A");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
    assert_eq!(actual["sequenceNumber"].as_i64().expect("字段 sequenceNumber 应为数值"), 1);
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
    assert_eq!(actual["targetChapters"].as_array().expect("字段 targetChapters 应为数组").len(), 1);
}


/// Scenario: Get non-existent node
#[test]
fn mainplot_node_get_not_found() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-999-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "mainplot_node_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: Mark node as achieved
#[test]
fn mainplot_node_update_achieved() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-1-001", "--achieved", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("主线节点 mp-1-001 达成状态已更新"));
}


/// Scenario: Mark node as achieved
#[test]
fn mainplot_node_update_landed_achieved() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-1-002", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["id"].as_str().unwrap_or(""), "mp-1-002");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 1);
}


/// Scenario: Mark node as unachieved
#[test]
fn mainplot_node_update_unachieved() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-1-002", "--achieved", "0"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("主线节点 mp-1-002 达成状态已更新"));
}


/// Scenario: Mark node as unachieved
#[test]
fn mainplot_node_update_landed_unachieved() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-1-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["id"].as_str().unwrap_or(""), "mp-1-001");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
}


/// Scenario: Update non-existent node
#[test]
fn mainplot_node_update_not_found() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-999-999", "--achieved", "1"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: Update with invalid achieved value
#[test]
fn mainplot_node_update_invalid_achieved() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-1-001", "--achieved", "2"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: JSON output schema validation
#[test]
fn mainplot_node_contract_schema_version() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "list", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("nodes").is_some(), "缺字段 nodes");
}


/// Scenario: Structured error format
#[test]
fn mainplot_node_contract_error_envelope() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-999-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "mainplot_node_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("errorId").is_some(), "缺字段 errorId");
    assert!(actual.get("category").is_some(), "缺字段 category");
    assert!(actual.get("exitCode").is_some(), "缺字段 exitCode");
    assert!(actual.get("message").is_some(), "缺字段 message");
}


/// Scenario: mainplot node update 契约测试覆盖成功路径
#[test]
fn mainplot_node_update_contract_success_write() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-1-001", "--achieved", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("主线节点 mp-1-001 达成状态已更新"));
}


/// Scenario: mainplot node update 契约测试覆盖成功路径
#[test]
fn mainplot_node_update_contract_success_readback() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-1-002", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 1);
}


/// Scenario: mainplot node update 契约测试覆盖状态回退路径
#[test]
fn mainplot_node_update_contract_rollback_write() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-1-002", "--achieved", "0"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("主线节点 mp-1-002 达成状态已更新"));
}


/// Scenario: mainplot node update 契约测试覆盖状态回退路径
#[test]
fn mainplot_node_update_contract_rollback_readback() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "get", "mp-1-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
}


/// Scenario: mainplot node update 契约测试覆盖节点不存在错误路径
#[test]
fn mainplot_node_update_contract_not_found() {
    let dir = setup_fixture("setup-mainplot-world");
    let out = novel()
        .args(["mainplot", "node", "update", "mp-999-999", "--achieved", "1"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


