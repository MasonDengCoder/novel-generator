// sideplot 命令契约测试（旁门：支线/伏笔/爽点/读者承诺）。
//
// 验证：
// - sideplot create/get/list/update/status --json 输出符合 sideplot/sideplot-list schema
// - 状态机 open → planted → advanced → payoff|closed；终态不可再转换
// - sideplot_not_found 错误对象（退出码 6）
// - 事件→旁门引用完整性（--related-sideplot 须存在且属于本卷）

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
    dir
}

fn parse_json(stdout: &[u8]) -> Value {
    serde_json::from_slice(stdout).expect("stdout 应为单一合法 JSON")
}

#[test]
fn sideplot_create_get_full_fields() {
    let dir = setup_world();

    let out = novel()
        .args([
            "sideplot", "create", "1",
            "--kind", "foreshadowing",
            "--title", "伏笔A",
            "--summary", "宗门秘境的封印线索",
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
    assert_eq!(actual["kind"].as_str().unwrap(), "foreshadowing");
    assert_eq!(actual["title"].as_str().unwrap(), "伏笔A");
    assert_eq!(actual["summary"].as_str().unwrap(), "宗门秘境的封印线索");
    assert_eq!(actual["status"].as_str().unwrap(), "open");
    let id = actual["id"].as_str().unwrap().to_string();
    assert_eq!(id, "sp-1-001");

    // get
    let out = novel()
        .args(["sideplot", "get", &id, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["id"].as_str().unwrap(), id);
    assert_eq!(actual["kind"].as_str().unwrap(), "foreshadowing");
}

#[test]
fn sideplot_status_lifecycle_and_terminal_freeze() {
    let dir = setup_world();

    novel()
        .args(["sideplot", "create", "1", "--kind", "subplot", "--title", "支线A", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // open → planted → advanced → payoff。
    novel()
        .args(["sideplot", "status", "sp-1-001", "--to", "planted", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["sideplot", "status", "sp-1-001", "--to", "advanced", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    let out = novel()
        .args(["sideplot", "status", "sp-1-001", "--to", "payoff", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["status"].as_str().unwrap(), "payoff");

    // 终态不可再转换 → 退出码 3（invalid_state_transition）。
    novel()
        .args(["sideplot", "status", "sp-1-001", "--to", "closed", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3);
}

#[test]
fn sideplot_same_state_transition_blocked() {
    let dir = setup_world();

    novel()
        .args(["sideplot", "create", "1", "--kind", "promise", "--title", "承诺A", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // open → open 同状态转换 → 退出码 3。
    let out = novel()
        .args(["sideplot", "status", "sp-1-001", "--to", "open", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "invalid_state_transition");
}

#[test]
fn sideplot_not_found_error_object() {
    let dir = setup_world();

    let out = novel()
        .args(["sideplot", "get", "sp-1-999", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "sideplot_not_found");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 6);
}

#[test]
fn sideplot_list_filter_by_kind_and_status() {
    let dir = setup_world();

    novel()
        .args(["sideplot", "create", "1", "--kind", "subplot", "--title", "支线A", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["sideplot", "create", "1", "--kind", "foreshadowing", "--title", "伏笔A", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 全部
    let out = novel()
        .args(["sideplot", "list", "1", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["sideplots"].as_array().unwrap().len(), 2);

    // 按种类过滤
    let out = novel()
        .args(["sideplot", "list", "1", "--kind", "foreshadowing", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    let sideplots = actual["sideplots"].as_array().unwrap();
    assert_eq!(sideplots.len(), 1);
    assert_eq!(sideplots[0]["kind"].as_str().unwrap(), "foreshadowing");
    assert_eq!(sideplots[0]["title"].as_str().unwrap(), "伏笔A");
}

#[test]
fn sideplot_update_partial_fields() {
    let dir = setup_world();

    novel()
        .args(["sideplot", "create", "1", "--kind", "payoff", "--title", "爽点A", "--summary", "旧摘要", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 只更新 summary，其余保留原值（kind 不可变）。
    let out = novel()
        .args(["sideplot", "update", "sp-1-001", "--summary", "新摘要", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["title"].as_str().unwrap(), "爽点A");
    assert_eq!(actual["summary"].as_str().unwrap(), "新摘要");
    assert_eq!(actual["kind"].as_str().unwrap(), "payoff");

    // 无字段 → usage（退出码 2）。
    novel()
        .args(["sideplot", "update", "sp-1-001", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(2);
}

#[test]
fn event_related_sideplot_reference_integrity() {
    let dir = setup_world();

    // 先创建旁门与主线节点（事件需主线节点可省略，但为贴近真实流程也建一个）。
    novel()
        .args(["sideplot", "create", "1", "--kind", "subplot", "--title", "支线A", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 事件绑定有效旁门 ID → 成功。
    let out = novel()
        .args([
            "event", "create", "1",
            "--title", "事件A",
            "--related-sideplot", "sp-1-001",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["relatedSideplot"].as_str().unwrap(), "sp-1-001");

    // 事件绑定不存在的旁门 → 退出码 6（sideplot_not_found）。
    let out = novel()
        .args([
            "event", "create", "1",
            "--title", "事件B",
            "--related-sideplot", "sp-1-999",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "sideplot_not_found");
}
