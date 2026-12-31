// verify boundary / verify convergence 契约测试（撞极检测 + 收束遥测）。
//
// 验证：
// - verify boundary --json 输出符合 verify-boundary.schema.json（空世界 passed=true）
// - verify boundary 撞极（hard 约束违反绑定当前 hash）→ 退出码 3 + boundary_collision，
//   错误对象 details 承载完整报告
// - verify boundary 未检四极边界仅列入报告（passed=true，退出码 0）
// - verify convergence --json 输出符合 verify-convergence.schema.json（空世界/有卷）

use assert_cmd::Command;
use novel_cli::storage::connection::CURRENT_SCHEMA_VERSION;
use serde_json::Value;
use std::fs;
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

fn run(args: &[&str], dir: &std::path::Path) -> std::process::Output {
    novel()
        .args(args)
        .arg("--path")
        .arg(dir)
        .output()
        .expect("命令应可执行")
}

#[test]
fn verify_boundary_fresh_world_passes() {
    let dir = setup_world();

    let out = run(&["verify", "boundary", "--json"], dir.path());
    assert!(out.status.success(), "空世界撞极检测应通过");
    let actual = parse_json(&out.stdout);
    assert_eq!(
        actual["schemaVersion"].as_str().unwrap(),
        CURRENT_SCHEMA_VERSION.to_string().as_str()
    );
    assert_eq!(actual["passed"].as_bool().unwrap(), true);
    assert_eq!(actual["collisions"].as_array().unwrap().len(), 0);
    assert_eq!(actual["uncheckedBoundaries"].as_array().unwrap().len(), 0);
    assert!(actual["verifiedAt"].as_str().is_some());
}

#[test]
fn verify_boundary_detects_collision() {
    let dir = setup_world();

    // 建章节并写入正文，取得当前 contentHash。
    let create = run(&["chapter", "create", "第一章", "--json"], dir.path());
    assert!(create.status.success());
    let chapter_id = parse_json(&create.stdout)["id"].as_str().unwrap().to_string();

    let content_file = dir.path().join("chapter-1.txt");
    fs::write(&content_file, "第一章正文。\n").unwrap();
    novel()
        .args(["chapter", "update", &chapter_id, "--content"])
        .arg(&content_file)
        .arg("--path")
        .arg(dir.path())
        .assert()
        .success();

    let get = run(&["chapter", "get", &chapter_id, "--json"], dir.path());
    assert!(get.status.success());
    let content_hash = parse_json(&get.stdout)["contentHash"].as_str().unwrap().to_string();

    // 写入 hard 约束违反（passed=false）且绑定当前 hash。
    let check_json = format!(
        r#"{{
  "contentHash": "{}",
  "checks": [
    {{
      "constraintType": "world",
      "constraintScope": "world",
      "constraintName": "力量上限",
      "severity": "hard",
      "passed": false,
      "description": "撞极：力量越界",
      "location": null
    }}
  ]
}}"#,
        content_hash
    );
    let input_file = dir.path().join("check-input.json");
    fs::write(&input_file, check_json).unwrap();
    novel()
        .args(["constraint", "check", "--chapter", &chapter_id, "--input"])
        .arg(&input_file)
        .arg("--path")
        .arg(dir.path())
        .assert()
        .success();

    // 撞极检测应 hard 违规：退出码 3 + boundary_collision，details 承载撞极清单。
    let out = run(&["verify", "boundary", "--json"], dir.path());
    assert_eq!(out.status.code(), Some(3));
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "boundary_collision");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 3);
    let details = err["details"].as_object().expect("错误对象应携带 details");
    assert_eq!(details["passed"].as_bool().unwrap(), false);
    assert_eq!(details["collisions"].as_array().unwrap().len(), 1);
    let collision = &details["collisions"].as_array().unwrap()[0];
    assert_eq!(collision["chapterId"].as_str().unwrap(), chapter_id.as_str());
    assert_eq!(collision["constraintName"].as_str().unwrap(), "力量上限");
}

#[test]
fn verify_boundary_unchecked_listed_but_passes() {
    let dir = setup_world();

    // 定义 hard 约束但不写检查结果 → 未检四极边界，但不阻断（passed=true）。
    novel()
        .args([
            "constraint", "define",
            "--type", "world", "--scope", "world", "--name", "道德底线",
            "--content", "不可逾越", "--severity", "hard",
            "--path",
        ])
        .arg(dir.path())
        .assert()
        .success();

    let out = run(&["verify", "boundary", "--json"], dir.path());
    assert!(out.status.success());
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["passed"].as_bool().unwrap(), true);
    assert_eq!(actual["collisions"].as_array().unwrap().len(), 0);
    let unchecked = actual["uncheckedBoundaries"].as_array().unwrap();
    assert_eq!(unchecked.len(), 1);
    assert_eq!(unchecked[0]["constraintName"].as_str().unwrap(), "道德底线");
    assert!(unchecked[0]["content"].as_str().is_some());
}

#[test]
fn verify_convergence_empty_world() {
    let dir = setup_world();

    let out = run(&["verify", "convergence", "--json"], dir.path());
    assert!(out.status.success());
    let actual = parse_json(&out.stdout);
    assert_eq!(
        actual["schemaVersion"].as_str().unwrap(),
        CURRENT_SCHEMA_VERSION.to_string().as_str()
    );
    assert_eq!(actual["volumes"].as_array().unwrap().len(), 0);
    assert!(actual["verifiedAt"].as_str().is_some());
}

#[test]
fn verify_convergence_counts_progress() {
    let dir = setup_world();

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
        .args(["chapter", "create", "第一章", "--volume", "1", "--path"])
        .arg(dir.path())
        .assert()
        .success();

    let out = run(&["verify", "convergence", "--json"], dir.path());
    assert!(out.status.success());
    let actual = parse_json(&out.stdout);
    let volumes = actual["volumes"].as_array().unwrap();
    assert_eq!(volumes.len(), 1);
    let v = &volumes[0];
    assert_eq!(v["volumeId"].as_i64().unwrap(), 1);
    assert_eq!(v["name"].as_str().unwrap(), "卷一");
    assert_eq!(v["status"].as_str().unwrap(), "active");
    assert_eq!(v["mainplot"]["achieved"].as_i64().unwrap(), 0);
    assert_eq!(v["mainplot"]["total"].as_i64().unwrap(), 1);
    assert_eq!(v["chapters"]["achieved"].as_i64().unwrap(), 0);
    assert_eq!(v["chapters"]["total"].as_i64().unwrap(), 1);
    assert_eq!(v["convergenceRatio"].as_f64().unwrap(), 0.0);
    // 其余维度字段存在（遥测结构稳定）。
    assert!(v["mandatoryGoals"].is_object());
    assert!(v["threads"].is_object());
    assert!(v["events"].is_object());
    assert!(v["sideplots"].is_object());
    assert!(v["emergences"].is_object());
}
