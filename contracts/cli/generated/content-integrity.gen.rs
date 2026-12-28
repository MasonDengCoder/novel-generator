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

/// Scenario: 写入正文时计算 hash
#[test]
fn integrity_hash_computed_on_write() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("wordCount").is_some(), "缺字段 wordCount");
    assert!(actual.get("content").is_some(), "缺字段 content");
}


/// Scenario: 创建章节时初始化空 hash
#[test]
fn integrity_create_empty_hash() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "第一章", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("id").is_some(), "缺字段 id");
}


/// Scenario: 读取未修改的正文
#[test]
fn integrity_read_unmodified() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("wordCount").is_some(), "缺字段 wordCount");
    assert!(actual.get("status").is_some(), "缺字段 status");
}


/// Scenario: 检测到外部修改
#[test]
fn integrity_detects_external_modification() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 检测到正文文件缺失
#[test]
fn integrity_detects_missing_content() {
    let dir = setup_fixture("setup-chapter-missing-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "file_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 列出章节时不验证 hash（默认）
#[test]
fn integrity_list_default_no_verify() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("chapters").is_some(), "缺字段 chapters");
    assert_eq!(actual["chapters"].as_array().expect("字段 chapters 应为数组").len(), 1);
}


/// Scenario: 列出章节时验证 hash（全部一致）
#[test]
fn integrity_list_verify_all_match() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "list", "--verify-hash", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("chapters").is_some(), "缺字段 chapters");
    assert_eq!(actual["chapters"].as_array().expect("字段 chapters 应为数组").len(), 1);
}


/// Scenario: 列出章节时验证 hash（发现不一致）
#[test]
fn integrity_list_verify_mismatch() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "list", "--verify-hash", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 成功路径下正文与元数据同步更新
#[test]
fn integrity_sync_metadata_on_success() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("wordCount").is_some(), "缺字段 wordCount");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
}


/// Scenario: 允许重新导入已外部修改的章节
#[test]
fn integrity_reimport_allowed() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "reimport", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
}


