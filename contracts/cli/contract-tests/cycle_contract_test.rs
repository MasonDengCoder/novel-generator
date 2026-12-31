// cycle 命令契约测试（创作周期：开天 → 编织 → 运行 → 封典 → 完成）。
//
// 验证：
// - cycle status --json 输出符合 cycle-status schema，初始阶段 genesis
// - cycle advance 门禁（开天→编织须设定+约束；运行→封典须所有卷归档）
// - cycle advance 严格单步（跳步/回退/同阶段 → invalid_state_transition）
// - cycle final-check 仅封典阶段可用（否则 final_check_not_in_phase）
// - 完整 happy path 推进到 complete + 终检 PASS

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
    dir
}

fn parse_json(stdout: &[u8]) -> Value {
    serde_json::from_slice(stdout).expect("stdout 应为单一合法 JSON")
}

#[test]
fn cycle_status_fresh_world_is_genesis() {
    let dir = setup_world();

    let out = novel()
        .args(["cycle", "status", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["schemaVersion"].as_str().unwrap(), CURRENT_SCHEMA_VERSION.to_string().as_str());
    assert_eq!(actual["phase"].as_str().unwrap(), "genesis");
    assert!(actual["updatedAt"].as_str().is_some());
}

#[test]
fn cycle_advance_gate_blocked_on_empty_world() {
    let dir = setup_world();

    // 空世界：开天→编织缺少设定与约束 → 退出码 3（cycle_gate_blocked）。
    let out = novel()
        .args(["cycle", "advance", "--to", "weaving", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "cycle_gate_blocked");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 3);
}

#[test]
fn cycle_advance_invalid_transition_rejected() {
    let dir = setup_world();

    // 跳步（genesis → operation）→ 退出码 3（invalid_state_transition）。
    let out = novel()
        .args(["cycle", "advance", "--to", "operation", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "invalid_state_transition");

    // 同阶段（genesis → genesis）同样被拒。
    novel()
        .args(["cycle", "advance", "--to", "genesis", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3);
}

#[test]
fn cycle_final_check_not_in_phase_rejected() {
    let dir = setup_world();

    // 非封典阶段执行终检 → 退出码 3（final_check_not_in_phase）。
    let out = novel()
        .args(["cycle", "final-check", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "final_check_not_in_phase");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 3);
}

#[test]
fn cycle_full_happy_path_to_complete() {
    let dir = setup_world();

    // 开天：登记设定 + 最小强制限定规则集。
    novel()
        .args(["setting", "set", "intro", "世界简介", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args([
            "constraint", "define",
            "--type", "world", "--scope", "world", "--name", "规则A",
            "--content", "大势不可改", "--severity", "hard",
            "--path",
        ])
        .arg(dir.path())
        .assert()
        .success();

    // 开天 → 编织。
    novel()
        .args(["cycle", "advance", "--to", "weaving", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 编织：主线 + 分卷 + 章节占位（章节不绑定卷，保持卷为空以便直接归档）。
    novel()
        .args(["volume", "create", "卷一", "--order", "1", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["mainplot", "node", "create", "1", "--title", "主线A", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["chapter", "create", "第一章", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 编织 → 运行。
    let out = novel()
        .args(["cycle", "advance", "--to", "operation", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["phase"].as_str().unwrap(), "operation");

    // 运行 → 封典前：卷未归档 → 门禁阻断。
    let out = novel()
        .args(["cycle", "advance", "--to", "finalization", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "cycle_gate_blocked");

    // 归档卷（空卷直接封卷归档）。
    novel()
        .args(["volume", "seal", "1", "--path"])
        .arg(dir.path())
        .assert()
        .success();
    novel()
        .args(["volume", "archive", "1", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 运行 → 封典。
    novel()
        .args(["cycle", "advance", "--to", "finalization", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    // 终检：全空世界 → PASS（4 项检查）。
    let out = novel()
        .args(["cycle", "final-check", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["phase"].as_str().unwrap(), "finalization");
    assert_eq!(actual["passed"].as_bool().unwrap(), true);
    let checks = actual["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 4);
    for check in checks {
        assert_eq!(check["passed"].as_bool().unwrap(), true);
        assert!(check["checkType"].as_str().is_some());
    }

    // 封典 → 完成。
    let out = novel()
        .args(["cycle", "advance", "--to", "complete", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["phase"].as_str().unwrap(), "complete");

    // 终态不可再推进。
    novel()
        .args(["cycle", "advance", "--to", "complete", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(3);
}
