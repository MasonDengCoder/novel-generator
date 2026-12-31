// section 命令契约测试（小节）。
//
// 验证：
// - section create/get/list --json 输出符合 section/section-list schema
// - section_not_found 错误对象（退出码 6）
// - 所属事件不存在 → event_not_found（退出码 6）
// - 可选主线节拍引用完整性

use assert_cmd::Command;
use novel_cli::storage::connection::CURRENT_SCHEMA_VERSION;
use serde_json::Value;
use tempfile::tempdir;

fn novel() -> Command {
    Command::cargo_bin("novel").unwrap()
}

fn setup_world() -> tempfile::TempDir {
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
        .args(["mainplot", "node", "create", "1", "--title", "主线节点A", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["event", "create", "1", "--title", "事件A", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    dir
}

fn parse_json(stdout: &[u8]) -> Value {
    serde_json::from_slice(stdout).expect("stdout 应为单一合法 JSON")
}

#[test]
fn section_create_get_full_fields() {
    let dir = setup_world();

    let out = novel()
        .args([
            "section", "create",
            "--event", "ev-001",
            "--title", "小节1",
            "--map", "地点",
            "--phase", "阶段",
            "--time", "时间",
            "--scene-intent", "意图",
            "--mainplot-beat", "mp-1-001",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["schemaVersion"].as_str().unwrap(), CURRENT_SCHEMA_VERSION.to_string().as_str());
    assert_eq!(actual["eventId"].as_str().unwrap(), "ev-001");
    assert_eq!(actual["title"].as_str().unwrap(), "小节1");
    assert_eq!(actual["map"].as_str().unwrap(), "地点");
    assert_eq!(actual["phase"].as_str().unwrap(), "阶段");
    assert_eq!(actual["time"].as_str().unwrap(), "时间");
    assert_eq!(actual["sceneIntent"].as_str().unwrap(), "意图");
    assert_eq!(actual["mainplotBeat"].as_str().unwrap(), "mp-1-001");
    let id = actual["id"].as_str().unwrap().to_string();
    assert!(id.starts_with("sec-"));

    // get
    let out = novel()
        .args(["section", "get", &id, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["id"].as_str().unwrap(), id);
    assert_eq!(actual["eventId"].as_str().unwrap(), "ev-001");
}

#[test]
fn section_list_all_and_by_event() {
    let dir = setup_world();

    novel()
        .args(["section", "create", "--event", "ev-001", "--title", "小节1", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["section", "create", "--event", "ev-001", "--title", "小节2", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 全部
    let out = novel()
        .args(["section", "list", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["sections"].as_array().unwrap().len(), 2);

    // 按事件过滤
    let out = novel()
        .args(["section", "list", "--event", "ev-001", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    let sections = actual["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0]["eventId"].as_str().unwrap(), "ev-001");
}

#[test]
fn section_not_found_error_object() {
    let dir = setup_world();

    let out = novel()
        .args(["section", "get", "sec-999", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "section_not_found");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 6);
}

#[test]
fn section_create_event_not_found() {
    let dir = setup_world();

    let out = novel()
        .args(["section", "create", "--event", "ev-999", "--title", "小节", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "event_not_found");
}
