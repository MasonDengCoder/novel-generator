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

/// Scenario: 成功创建卷
#[test]
fn volume_create_success() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "create", "第二卷", "--description", "开端", "--order", "2"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("创建卷成功"));
}


/// Scenario: 重复卷名被拒绝
#[test]
fn volume_create_duplicate_name() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "create", "第一卷", "--order", "3"])
        .arg("--path").arg(dir.path())
        .assert().code(4).get_output().clone();
}


/// Scenario: 卷序号可重复
#[test]
fn volume_create_duplicate_order() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "create", "第三卷", "--order", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("创建卷成功"));
}


/// Scenario: 世界未初始化时拒绝创建
#[test]
fn volume_create_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["volume", "create", "第一卷"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


/// Scenario: 成功查询卷信息（人读格式）
#[test]
fn volume_info_human() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "info", "1"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("名称: 第一卷"));
}


/// Scenario: 成功查询卷信息（JSON 格式）
#[test]
fn volume_info_json() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "info", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("name").is_some(), "缺字段 name");
    assert!(actual.get("description").is_some(), "缺字段 description");
    assert!(actual.get("order").is_some(), "缺字段 order");
    assert!(actual.get("status").is_some(), "缺字段 status");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert!(actual.get("sealedAt").is_some(), "缺字段 sealedAt");
    assert!(actual.get("archivedAt").is_some(), "缺字段 archivedAt");
    assert_eq!(actual["name"].as_str().unwrap_or(""), "第一卷");
    assert_eq!(actual["status"].as_str().unwrap_or(""), "active");
    assert_eq!(actual["volumeId"].as_i64().expect("字段 volumeId 应为数值"), 1);
    assert_eq!(actual["order"].as_i64().expect("字段 order 应为数值"), 1);
}


/// Scenario: 卷不存在时报错
#[test]
fn volume_info_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "info", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 成功列举卷（人读格式）
#[test]
fn volume_list_human() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "list"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("名称"));
}


/// Scenario: 成功列举卷（JSON 格式）
#[test]
fn volume_list_json() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("volumes").is_some(), "缺字段 volumes");
    assert_eq!(actual["volumes"].as_array().expect("字段 volumes 应为数组").len(), 1);
}


/// Scenario: 无卷时返回空列表
#[test]
fn volume_list_empty() {
    let dir = setup_fixture("setup-initialized-empty");
    let out = novel()
        .args(["volume", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["volumes"].as_array().expect("字段 volumes 应为数组").len(), 0);
}


/// Scenario: 成功推进到 sealing 状态
#[test]
fn volume_seal_success() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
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


/// Scenario: 前置条件不满足时拒绝封卷
#[test]
fn volume_seal_precondition_blocked() {
    let dir = setup_fixture("setup-volume-unapproved-chapters");
    let out = novel()
        .args(["volume", "seal", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapters_not_approved");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 已封卷的卷不可重复封卷
#[test]
fn volume_seal_already_sealed() {
    let dir = setup_fixture("setup-sealed-volume");
    let out = novel()
        .args(["volume", "seal", "2", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_already_sealed");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 成功归档卷
#[test]
fn volume_archive_success() {
    let dir = setup_fixture("setup-sealed-volume");
    let out = novel()
        .args(["volume", "archive", "2"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("归档卷成功"));
}


/// Scenario: 未封卷的卷不可归档
#[test]
fn volume_archive_not_sealed() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["volume", "archive", "1"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


/// Scenario: 已归档的卷不可重复归档
#[test]
fn volume_archive_already_archived() {
    let dir = setup_fixture("setup-volume-archived");
    let out = novel()
        .args(["volume", "archive", "1"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
}


