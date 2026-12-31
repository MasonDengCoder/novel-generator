// event 命令契约测试（事件）。
//
// 验证：
// - event create/get/update/status/list --json 输出符合 event/event-list schema
// - 事件状态机（planned → active → 终态）
// - deferred/converted 必须绑定 --follow-up（退出码 3 + event_follow_up_required）
// - event_not_found 错误对象（退出码 6）
// - 主线节点引用完整性（mainplot_node_not_found）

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
    dir
}

fn parse_json(stdout: &[u8]) -> Value {
    serde_json::from_slice(stdout).expect("stdout 应为单一合法 JSON")
}

#[test]
fn event_create_get_full_fields() {
    let dir = setup_world();

    // 先创建旁门（M5 后 --related-sideplot 引用旁门 ID）。
    novel()
        .args(["sideplot", "create", "1", "--kind", "subplot", "--title", "支线X", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    let out = novel()
        .args([
            "event", "create", "1",
            "--title", "事件A",
            "--cause", "起因",
            "--expected-outcome", "结果",
            "--mainplot-node", "mp-1-001",
            "--is-mainplot-critical",
            "--related-sideplot", "sp-1-001",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["schemaVersion"].as_str().unwrap(), CURRENT_SCHEMA_VERSION.to_string().as_str());
    assert_eq!(actual["volumeId"].as_i64().unwrap(), 1);
    assert_eq!(actual["title"].as_str().unwrap(), "事件A");
    assert_eq!(actual["cause"].as_str().unwrap(), "起因");
    assert_eq!(actual["expectedOutcome"].as_str().unwrap(), "结果");
    assert_eq!(actual["mainplotNodeId"].as_str().unwrap(), "mp-1-001");
    assert_eq!(actual["isMainplotCritical"].as_bool().unwrap(), true);
    assert_eq!(actual["relatedSideplot"].as_str().unwrap(), "sp-1-001");
    assert_eq!(actual["status"].as_str().unwrap(), "planned");
    assert!(actual["followUp"].is_null());
    assert!(actual["resolvedAt"].is_null());
    let id = actual["id"].as_str().unwrap().to_string();
    assert!(id.starts_with("ev-"));

    // get
    let out = novel()
        .args(["event", "get", &id, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["id"].as_str().unwrap(), id);
    assert_eq!(actual["title"].as_str().unwrap(), "事件A");
}

#[test]
fn event_status_lifecycle_and_deferred_follow_up() {
    let dir = setup_world();

    novel()
        .args(["event", "create", "1", "--title", "事件B", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // planned → active
    let out = novel()
        .args(["event", "status", "ev-001", "--to", "active", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    assert_eq!(parse_json(&out.stdout)["status"].as_str().unwrap(), "active");

    // active → deferred 缺 follow-up → 退出码 3 + event_follow_up_required
    let out = novel()
        .args(["event", "status", "ev-001", "--to", "deferred", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "event_follow_up_required");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 3);

    // active → deferred 带 follow-up → 成功且终态
    let out = novel()
        .args(["event", "status", "ev-001", "--to", "deferred", "--follow-up", "转涌现 em-1-1", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["status"].as_str().unwrap(), "deferred");
    assert_eq!(actual["followUp"].as_str().unwrap(), "转涌现 em-1-1");
    assert!(actual["resolvedAt"].as_str().is_some());
}

#[test]
fn event_status_follow_up_with_non_deferred_usage() {
    let dir = setup_world();
    novel()
        .args(["event", "create", "1", "--title", "事件C", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    let out = novel()
        .args(["event", "status", "ev-001", "--to", "resolved", "--follow-up", "x", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(2)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "usage");
}

#[test]
fn event_not_found_error_object() {
    let dir = setup_world();

    let out = novel()
        .args(["event", "get", "ev-999", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "event_not_found");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 6);
}

#[test]
fn event_mainplot_node_not_found() {
    let dir = setup_world();

    let out = novel()
        .args(["event", "create", "1", "--title", "事件D", "--mainplot-node", "mp-9-999", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "mainplot_node_not_found");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 6);
}

#[test]
fn event_update_and_list_filter() {
    let dir = setup_world();
    novel()
        .args(["event", "create", "1", "--title", "事件E", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // update 部分字段
    let out = novel()
        .args(["event", "update", "ev-001", "--cause", "新起因", "--is-mainplot-critical", "1", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["cause"].as_str().unwrap(), "新起因");
    assert_eq!(actual["isMainplotCritical"].as_bool().unwrap(), true);
    assert_eq!(actual["title"].as_str().unwrap(), "事件E");

    // list + 状态过滤
    let out = novel()
        .args(["event", "list", "1", "--status", "planned", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    let events = actual["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["id"].as_str().unwrap(), "ev-001");
}
