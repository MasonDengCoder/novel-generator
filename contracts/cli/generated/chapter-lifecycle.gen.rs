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

/// Scenario: 成功创建章节
#[test]
fn chapter_create_success() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "第一章：起源", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
}


/// Scenario: 在未初始化项目中创建章节
#[test]
fn chapter_create_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["chapter", "create", "标题", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 创建章节时标题为空
#[test]
fn chapter_create_empty_title() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "   ", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 成功创建章节并归属到卷
#[test]
fn chapter_create_with_volume() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "第一章", "--volume", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("volumeId").is_some(), "缺字段 volumeId");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert_eq!(actual["volumeId"].as_str().unwrap_or(""), "1");
}


/// Scenario: 不指定卷时创建章节同现状
#[test]
fn chapter_create_without_volume() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "独立章", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
}


/// Scenario: 指定的卷不存在时拒绝
#[test]
fn chapter_create_volume_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "第一章", "--volume", "999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 卷非 active 状态时拒绝加章
#[test]
fn chapter_create_volume_not_active() {
    let dir = setup_fixture("setup-sealed-volume");
    let out = novel()
        .args(["chapter", "create", "章", "--volume", "2", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "volume_already_sealed");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝创建并归属卷
#[test]
fn chapter_create_volume_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["chapter", "create", "标题", "--volume", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: --volume 非整数时返回参数错误
#[test]
fn chapter_create_volume_not_integer() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "create", "章", "--volume", "abc", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 成功写入正文并返回 JSON 回执
#[test]
fn chapter_update_content_roundtrip() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("wordCount").is_some(), "缺字段 wordCount");
}


/// Scenario: 写入不存在的章节
#[test]
fn chapter_update_chapter_not_found() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "update", "chapter-999", "--content", "Cargo.toml"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: 输入文件不存在
#[test]
fn chapter_update_file_not_found() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "update", "chapter-001", "--content", "/nonexistent.md"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: 输入文件不是有效 UTF-8
#[test]
fn chapter_update_invalid_utf8() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "update", "chapter-001", "--content", "../../contracts/cli/fixtures/assets/non-utf8.bin"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 成功读取章节（JSON 输出）
#[test]
fn chapter_get_json() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("id").is_some(), "缺字段 id");
    assert!(actual.get("title").is_some(), "缺字段 title");
    assert!(actual.get("content").is_some(), "缺字段 content");
    assert!(actual.get("contentHash").is_some(), "缺字段 contentHash");
    assert!(actual.get("wordCount").is_some(), "缺字段 wordCount");
    assert!(actual.get("createdAt").is_some(), "缺字段 createdAt");
    assert!(actual.get("updatedAt").is_some(), "缺字段 updatedAt");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
}


/// Scenario: 成功读取章节（人读输出）
#[test]
fn chapter_get_human() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "get", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("标题: 第一章"));
}


/// Scenario: 读取不存在的章节
#[test]
fn chapter_get_not_found() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "get", "chapter-999", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 成功列出章节（JSON 输出）
#[test]
fn chapter_list_json() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("chapters").is_some(), "缺字段 chapters");
    assert_eq!(actual["chapters"].as_array().expect("字段 chapters 应为数组").len(), 1);
}


/// Scenario: 成功列出章节（人读输出）
#[test]
fn chapter_list_human() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "list"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&out.stdout).contains("标题"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("chapter-001"));
}


/// Scenario: 列出空项目的章节
#[test]
fn chapter_list_empty() {
    let dir = setup_fixture("setup-minimal-world-with-volume");
    let out = novel()
        .args(["chapter", "list", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["chapters"].as_array().expect("字段 chapters 应为数组").len(), 0);
}


/// Scenario: 成功重新导入外部修改
#[test]
fn chapter_reimport_success() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "reimport", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
}


/// Scenario: 重新导入不存在的章节
#[test]
fn chapter_reimport_not_found() {
    let dir = setup_fixture("setup-minimal-world");
    let out = novel()
        .args(["chapter", "reimport", "chapter-999"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


/// Scenario: 重新导入时正文文件缺失
#[test]
fn chapter_reimport_missing_content() {
    let dir = setup_fixture("setup-chapter-missing-content");
    let out = novel()
        .args(["chapter", "reimport", "chapter-001"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
}


