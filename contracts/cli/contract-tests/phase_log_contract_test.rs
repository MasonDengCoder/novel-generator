// phase-log 命令契约测试（四相日志）。
//
// 验证：
// - phase-log add --json 输出符合 phase-log.schema.json
// - phase-log list --json 输出符合 phase-log-list.schema.json
// - 维度非法 → 退出码 2（usage）

use assert_cmd::Command;
use novel_cli::storage::connection::CURRENT_SCHEMA_VERSION;
use serde_json::Value;
use tempfile::tempdir;

fn novel() -> Command {
    Command::cargo_bin("novel").unwrap()
}

fn setup_world() -> (tempfile::TempDir, String) {
    let dir = tempdir().unwrap();
    novel()
        .args(["init", "demo", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["volume", "create", "卷一", "--order", "1", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["chapter", "create", "第一章", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    (dir, "chapter-001".to_string())
}

fn parse_json(stdout: &[u8]) -> Value {
    serde_json::from_slice(stdout).expect("stdout 应为单一合法 JSON")
}

#[test]
fn phase_log_add_and_list() {
    let (dir, ch) = setup_world();

    let out = novel()
        .args([
            "phase-log", "add", &ch,
            "--phase", "dwell", "--dimension", "mainplot", "--note", "推进主线",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["schemaVersion"].as_str().unwrap(), CURRENT_SCHEMA_VERSION.to_string().as_str());
    assert_eq!(actual["chapterId"].as_str().unwrap(), ch);
    assert_eq!(actual["phase"].as_str().unwrap(), "dwell");
    assert_eq!(actual["dimension"].as_str().unwrap(), "mainplot");
    assert_eq!(actual["note"].as_str().unwrap(), "推进主线");
    assert!(actual["id"].as_str().unwrap().starts_with("ph-"));

    let out = novel()
        .args(["phase-log", "list", &ch, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["chapterId"].as_str().unwrap(), ch);
    let phases = actual["phases"].as_array().unwrap();
    assert_eq!(phases.len(), 1);
    assert_eq!(phases[0]["dimension"].as_str().unwrap(), "mainplot");
}

#[test]
fn phase_log_invalid_dimension_usage() {
    let (dir, ch) = setup_world();

    let out = novel()
        .args([
            "phase-log", "add", &ch,
            "--phase", "dwell", "--dimension", "invalid", "--note", "x",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .code(2)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "usage");
}

#[test]
fn phase_log_list_empty() {
    let (dir, ch) = setup_world();

    let out = novel()
        .args(["phase-log", "list", &ch, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["phases"].as_array().unwrap().len(), 0);
}
