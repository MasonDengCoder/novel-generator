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

/// Scenario: 在空目录初始化新世界
#[test]
fn init_creates_world() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["init", "demo", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("projectName").is_some(), "缺字段 projectName");
    assert!(actual.get("dbPath").is_some(), "缺字段 dbPath");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("worldRoot").is_some(), "缺字段 worldRoot");
    assert_eq!(actual["projectName"].as_str().unwrap_or(""), "demo");
}


/// Scenario: 在已存在 .novel 的目录初始化
#[test]
fn init_existing_world_conflict() {
    let dir = setup_fixture("setup-initialized-world");
    let out = novel()
        .args(["init", "demo", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(4).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "resource_conflict");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 缺少必填参数 name
#[test]
fn init_missing_name() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["init"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: name 含路径分隔符
#[test]
fn init_name_with_separator() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["init", "a/b", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 人读格式输出
#[test]
fn info_human_readable() {
    let dir = setup_fixture("setup-initialized-world");
    let out = novel()
        .args(["info"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("fixture-init"));
}


/// Scenario: JSON 格式输出
#[test]
fn info_json_schema() {
    let dir = setup_fixture("setup-initialized-world");
    let out = novel()
        .args(["info", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("projectName").is_some(), "缺字段 projectName");
    assert!(actual.get("dbPath").is_some(), "缺字段 dbPath");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("counts").is_some(), "缺字段 counts");
    assert_eq!(actual["counts"]["chapters"].as_i64().expect("字段 counts.chapters 应为数值"), 0);
    assert_eq!(actual["counts"]["volumes"].as_i64().expect("字段 counts.volumes 应为数值"), 0);
    assert_eq!(actual["counts"]["settings"].as_i64().expect("字段 counts.settings 应为数值"), 0);
    assert_eq!(actual["counts"]["constraints"].as_i64().expect("字段 counts.constraints 应为数值"), 0);
    assert_eq!(actual["counts"]["mainplotNodes"].as_i64().expect("字段 counts.mainplotNodes 应为数值"), 0);
}


/// Scenario: 在未初始化的目录查询
#[test]
fn info_uninitialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["info", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


