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

/// Scenario: 渲染 writer 视图（JSON 格式）
#[test]
fn chapter_context_writer_view_json() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("chapterId").is_some(), "缺字段 chapterId");
    assert!(actual.get("view").is_some(), "缺字段 view");
    assert!(actual.get("budget").is_some(), "缺字段 budget");
    assert!(actual.get("fragments").is_some(), "缺字段 fragments");
    assert!(actual.get("audit").and_then(|v| v.get("compressed")).is_some(), "缺 audit.compressed");
    assert!(actual.get("audit").and_then(|v| v.get("failures")).is_some(), "缺 audit.failures");
    assert!(actual.get("overflow").and_then(|v| v.get("omitted")).is_some(), "缺 overflow.omitted");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "writer");
    assert_eq!(actual["chapterId"].as_str().unwrap_or(""), "chapter-001");
    for frag in actual["fragments"].as_array().expect("fragments 应为数组") {
        assert!(!frag["sourceRefs"].as_array().map_or(false, |a| a.is_empty()), "fragments 项缺 sourceRefs");
    }
    let omitted = actual["overflow"]["omitted"].as_array().expect("应有 omitted");
    assert!(omitted.iter().any(|o| o["reason"].as_str().map_or(false, |r| r == "no_data_backing_table")));
}


/// Scenario: 渲染 verifier 与 repair 视图
#[test]
fn chapter_context_verifier_view() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "verifier", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "verifier");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("fragments").is_some(), "缺字段 fragments");
    assert!(actual.get("audit").is_some(), "缺字段 audit");
    assert!(actual.get("overflow").is_some(), "缺字段 overflow");
}


/// Scenario: 渲染 verifier 与 repair 视图
#[test]
fn chapter_context_repair_view() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "repair", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert_eq!(actual["view"].as_str().unwrap_or(""), "repair");
    assert!(actual.get("schemaVersion").is_some(), "缺字段 schemaVersion");
    assert!(actual.get("fragments").is_some(), "缺字段 fragments");
    assert!(actual.get("audit").is_some(), "缺字段 audit");
    assert!(actual.get("overflow").is_some(), "缺字段 overflow");
}


/// Scenario: 每个 fragment 携带稳定 sourceRefs
#[test]
fn chapter_context_fragment_source_refs() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    for frag in actual["fragments"].as_array().expect("fragments 应为数组") {
        assert!(!frag["sourceRefs"].as_array().map_or(false, |a| a.is_empty()), "fragments 项缺 sourceRefs");
    }
}


/// Scenario: P0/P1 装填内容来自权威状态
#[test]
fn chapter_context_p0p1_loaded_from_authority() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    assert!(actual.get("fragments").is_some(), "缺字段 fragments");
}


/// Scenario: 无数据支撑的层输出 omitted
#[test]
fn chapter_context_no_data_layers_omitted() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().success().get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为单一合法 JSON");
    let omitted = actual["overflow"]["omitted"].as_array().expect("应有 omitted");
    assert!(omitted.iter().any(|o| o["reason"].as_str().map_or(false, |r| r == "no_data_backing_table")));
}


/// Scenario: 预算超限返回结构化失败
#[test]
fn chapter_context_budget_exceeded_p0() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "1", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "context_budget_exceeded");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
    assert!(actual.get("details").and_then(|v| v.get("partialPacket")).is_some(), "缺 details.partialPacket");
}


/// Scenario: P1_min 超限建议拆章
#[test]
fn chapter_context_budget_exceeded_p1_min() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "100", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "context_budget_exceeded");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 受控 view 名非法时返回参数错误
#[test]
fn chapter_context_invalid_view() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "invalid", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 缺少 --view 或 --budget 时返回参数错误
#[test]
fn chapter_context_missing_view_and_budget() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: 缺少 --view 或 --budget 时返回参数错误
#[test]
fn chapter_context_missing_budget() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
}


/// Scenario: --budget 非正整数时返回参数错误
#[test]
fn chapter_context_budget_not_positive_zero() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "0", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(2).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "usage");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 章节不存在时返回资源不存在
#[test]
fn chapter_context_chapter_not_found() {
    let dir = setup_fixture("setup-minimal-world-with-content");
    let out = novel()
        .args(["chapter", "context", "chapter-999", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(6).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "chapter_not_found");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 世界未初始化时拒绝渲染
#[test]
fn chapter_context_world_not_initialized() {
    let dir = setup_fixture("setup-empty-dir");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(3).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "world_not_initialized");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


/// Scenario: 正文 hash 失配时拒绝渲染
#[test]
fn chapter_context_content_hash_mismatch() {
    let dir = setup_fixture("setup-chapter-with-modified-content");
    let out = novel()
        .args(["chapter", "context", "chapter-001", "--view", "writer", "--budget", "60000", "--json"])
        .arg("--path").arg(dir.path())
        .assert().code(5).get_output().clone();
    let actual: Value = serde_json::from_slice(&out.stdout).expect("stdout 应为合法 JSON");
    assert_eq!(actual["errorId"].as_str().unwrap(), "content_modified_externally");
    assert!(actual["message"].as_str().map_or(false, |m| !m.is_empty()));
}


