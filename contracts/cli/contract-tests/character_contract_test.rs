// character 命令契约测试（角色）。
//
// 验证：
// - character create/get/list/update/status/snapshot --json 输出符合 character/character-list schema
// - character_not_found 错误对象（退出码 6）
// - 活跃状态机 active ↔ dormant；同状态转换 → invalid_state_transition（退出码 3）
// - 重激活快照仅对 dormant 角色（active 角色 --reactivation → 退出码 3）
// - 快照登记与 sourceRefs 保留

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
fn character_create_get_full_fields() {
    let dir = setup_world();

    let out = novel()
        .args([
            "character", "create", "1",
            "--name", "林青",
            "--identity", "主角",
            "--arc", "从隐忍到觉醒",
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
    assert_eq!(actual["name"].as_str().unwrap(), "林青");
    assert_eq!(actual["identity"].as_str().unwrap(), "主角");
    assert_eq!(actual["arc"].as_str().unwrap(), "从隐忍到觉醒");
    assert_eq!(actual["activeStatus"].as_str().unwrap(), "active");
    assert!(actual["snapshotKind"].is_null());
    assert!(actual["reactivationSnapshot"].is_null());
    let id = actual["id"].as_str().unwrap().to_string();
    assert!(id.starts_with("ch-"));

    // get
    let out = novel()
        .args(["character", "get", &id, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["id"].as_str().unwrap(), id);
    assert_eq!(actual["name"].as_str().unwrap(), "林青");
}

#[test]
fn character_status_lifecycle_and_reactivation_snapshot() {
    let dir = setup_world();

    novel()
        .args(["character", "create", "1", "--name", "林青", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 登记当前快照（inferred + sourceRefs）。
    let out = novel()
        .args([
            "character", "snapshot", "ch-001",
            "--kind", "inferred",
            "--content", "心理：隐忍；关系：与师尊有隙",
            "--source-refs", "chapter:chapter-001",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["snapshotKind"].as_str().unwrap(), "inferred");
    assert_eq!(actual["snapshotContent"].as_str().unwrap(), "心理：隐忍；关系：与师尊有隙");
    assert_eq!(actual["snapshotSourceRefs"].as_str().unwrap(), "chapter:chapter-001");
    assert!(actual["snapshotUpdatedAt"].is_string());

    // active → dormant。
    novel()
        .args(["character", "status", "ch-001", "--to", "dormant", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // active 角色 --reactivation → 拒绝（此时已是 dormant，先验证同状态转换被拒）。
    novel()
        .args(["character", "status", "ch-001", "--to", "dormant", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3);

    // 登记重激活快照。
    let out = novel()
        .args([
            "character", "snapshot", "ch-001",
            "--kind", "inferred",
            "--content", "沉眠于宗门闭关，出关待定",
            "--reactivation",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["activeStatus"].as_str().unwrap(), "dormant");
    assert_eq!(actual["reactivationSnapshot"].as_str().unwrap(), "沉眠于宗门闭关，出关待定");
    assert!(actual["reactivationSnapshotAt"].is_string());

    // dormant → active（重激活清空重激活快照）。
    let out = novel()
        .args(["character", "status", "ch-001", "--to", "active", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["activeStatus"].as_str().unwrap(), "active");
    assert!(actual["reactivationSnapshot"].is_null());
}

#[test]
fn character_reactivation_requires_dormant() {
    let dir = setup_world();

    novel()
        .args(["character", "create", "1", "--name", "林青", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // active 角色 --reactivation → 退出码 3（invalid_state_transition）。
    let out = novel()
        .args([
            "character", "snapshot", "ch-001",
            "--kind", "inferred",
            "--content", "快照",
            "--reactivation",
            "--json", "--path",
        ])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "invalid_state_transition");
}

#[test]
fn character_not_found_error_object() {
    let dir = setup_world();

    let out = novel()
        .args(["character", "get", "ch-999", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "character_not_found");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 6);
}

#[test]
fn character_list_filter_by_volume_and_status() {
    let dir = setup_world();

    novel()
        .args(["character", "create", "1", "--name", "林青", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["character", "create", "1", "--name", "沈默", "--active-status", "dormant", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 全部
    let out = novel()
        .args(["character", "list", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["characters"].as_array().unwrap().len(), 2);

    // 按卷 + 状态过滤
    let out = novel()
        .args(["character", "list", "--volume", "1", "--active-status", "dormant", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    let characters = actual["characters"].as_array().unwrap();
    assert_eq!(characters.len(), 1);
    assert_eq!(characters[0]["name"].as_str().unwrap(), "沈默");
    assert_eq!(characters[0]["activeStatus"].as_str().unwrap(), "dormant");
}

#[test]
fn character_update_partial_fields() {
    let dir = setup_world();

    novel()
        .args(["character", "create", "1", "--name", "林青", "--identity", "主角", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 只更新 arc，其余保留原值。
    let out = novel()
        .args(["character", "update", "ch-001", "--arc", "从隐忍到觉醒", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["name"].as_str().unwrap(), "林青");
    assert_eq!(actual["identity"].as_str().unwrap(), "主角");
    assert_eq!(actual["arc"].as_str().unwrap(), "从隐忍到觉醒");

    // 无字段 → usage（退出码 2）。
    novel()
        .args(["character", "update", "ch-001", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(2);
}
