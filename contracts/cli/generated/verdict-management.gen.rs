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

/// Scenario: 成功写入已达成裁决
#[test]
fn verdict_success_achieved() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("nodeId").is_some(), "缺字段 nodeId");
    assert!(actual.get("achieved").is_some(), "缺字段 achieved");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["chapterId"].as_str().unwrap_or(""), "chapter-001");
    assert_eq!(actual["nodeId"].as_str().unwrap_or(""), "mp-1-001");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 1);
}


/// Scenario: 成功写入未达成裁决
#[test]
fn verdict_success_unachieved() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "0", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
}


/// Scenario: 同节点重复写入覆盖旧裁决
#[test]
fn verdict_upsert_overwrite() {
    let dir = setup_fixture("setup-chapter-ready-for-review");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "0", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 0);
}


/// Scenario: 正文修改后重写裁决更新绑定 hash
#[test]
fn verdict_rebind_hash() {
    let dir = setup_fixture("setup-chapter-stale");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("nodeId").is_some(), "缺字段 nodeId");
    assert!(actual.get("achieved").is_some(), "缺字段 achieved");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 1);
}


/// Scenario: 正文被外部修改时拒绝写入裁决
#[test]
fn verdict_external_modification() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝写入
#[test]
fn verdict_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 章节不存在时拒绝写入
#[test]
fn verdict_chapter_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-999", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 缺失必填参数
#[test]
fn verdict_missing_node_id() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--achieved", "1"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 非法 achieved 值
#[test]
fn verdict_invalid_achieved() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "2"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 测试写入成功
#[test]
fn verdict_contract_success() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("nodeId").is_some(), "缺字段 nodeId");
    assert!(actual.get("achieved").is_some(), "缺字段 achieved");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert_eq!(actual["achieved"].as_i64().expect("字段 achieved 应为数值"), 1);
}


/// Scenario: 测试外部修改拒绝
#[test]
fn verdict_contract_external_modification() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["verdict", "set-mainplot-landing", "chapter-001", "--node-id", "mp-1-001", "--achieved", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("errorId").is_some(), "缺字段 errorId");
    assert!(actual.get("category").is_some(), "缺字段 category");
    assert!(actual.get("exitCode").is_some(), "缺字段 exitCode");
    assert!(actual.get("message").is_some(), "缺字段 message");
}


