// M8 契约测试：verdict get/list、setting/constraint import、view summary/entity/graph。
//
// 验证（每项都覆盖 JSON 结构 + 退出码）：
// - verdict get：按 (chapter, node) 精确查询；不存在 → 6 verdict_not_found
// - verdict list：全量 / 按章节过滤；章节不存在 → 6 chapter_not_found
// - setting import：批量 UPSERT，报告 imported + total
// - constraint import：批量导入，冲突跳过（幂等），报告 importedCount/skippedCount
// - view summary：实体计数 + 状态分布
// - view entity：解析实体 + 邻域关系；不存在 → 6 not_found
// - view graph：节点 + 边（归属/裁决落地）

use assert_cmd::Command;
use novel_cli::storage::connection::CURRENT_SCHEMA_VERSION;
use serde_json::Value;
use tempfile::tempdir;

fn novel() -> Command {
    Command::cargo_bin("novel").unwrap()
}

/// 初始化世界：卷 1 + 主线节点 mp-1-001 + 章节 chapter-001（已写正文）+ 裁决。
/// 返回项目目录（即 tempdir 路径）。
fn setup_world(dir: &tempfile::TempDir) {
    novel().args(["init", "test"]).current_dir(dir.path()).assert().success();
    novel().args(["volume", "create", "第一卷"]).current_dir(dir.path()).assert().success();
    novel()
        .args(["mainplot", "node", "create", "1", "--title", "节点A"])
        .current_dir(dir.path())
        .assert()
        .success();
    novel()
        .args(["chapter", "create", "测试章节", "--volume", "1"])
        .current_dir(dir.path())
        .assert()
        .success();

    let content_file = dir.path().join("content.md");
    std::fs::write(&content_file, "# 第一章\n\n这是测试正文内容。").unwrap();
    novel()
        .args(["chapter", "update", "chapter-001", "--content"])
        .arg(&content_file)
        .current_dir(dir.path())
        .assert()
        .success();

    novel()
        .args([
            "verdict",
            "set-mainplot-landing",
            "chapter-001",
            "--node-id",
            "mp-1-001",
            "--achieved",
            "1",
        ])
        .current_dir(dir.path())
        .assert()
        .success();
}

// ── verdict get ─────────────────────────────────────────────

#[test]
fn verdict_get_success_json() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["verdict", "get", "chapter-001", "--node-id", "mp-1-001", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schemaVersion"], CURRENT_SCHEMA_VERSION.to_string());
    assert_eq!(v["chapterId"], "chapter-001");
    assert_eq!(v["nodeId"], "mp-1-001");
    assert_eq!(v["verdictType"], "mainplot-landing");
    assert_eq!(v["achieved"], 1);
    assert!(v["contentHash"].as_str().unwrap().len() > 0);
}

#[test]
fn verdict_get_missing_returns_not_found() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["verdict", "get", "chapter-001", "--node-id", "mp-1-999", "--json"])
        .current_dir(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errorId"], "verdict_not_found");
    assert_eq!(v["category"], "not_found");
    assert_eq!(v["exitCode"], 6);
}

// ── verdict list ────────────────────────────────────────────

#[test]
fn verdict_list_all_and_filter() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    // 全量：1 条裁决
    let out = novel()
        .args(["verdict", "list", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total"], 1);
    assert_eq!(v["verdicts"].as_array().unwrap().len(), 1);
    assert_eq!(v["verdicts"][0]["chapterId"], "chapter-001");

    // 按章节过滤：1 条
    let out = novel()
        .args(["verdict", "list", "--chapter-id", "chapter-001", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total"], 1);
}

#[test]
fn verdict_list_missing_chapter_returns_chapter_not_found() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["verdict", "list", "--chapter-id", "chapter-999", "--json"])
        .current_dir(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errorId"], "chapter_not_found");
}

// ── setting import ──────────────────────────────────────────

#[test]
fn setting_import_bulk_upsert() {
    let dir = tempdir().unwrap();
    novel().args(["init", "test"]).current_dir(dir.path()).assert().success();

    let input = dir.path().join("settings.json");
    std::fs::write(
        &input,
        r#"{"settings":[{"name":"world-style","value":"奇幻史诗"},{"name":"four-poles-magic","value":"灵气复苏"}]}"#,
    )
    .unwrap();

    let out = novel()
        .args(["setting", "import", "--input"])
        .arg(&input)
        .arg("--json")
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total"], 2);
    assert_eq!(v["imported"].as_array().unwrap().len(), 2);

    // UPSERT：再次导入同名覆盖，总数仍为 2
    let out = novel()
        .args(["setting", "import", "--input"])
        .arg(&input)
        .arg("--json")
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total"], 2);
}

#[test]
fn setting_import_invalid_json_returns_invalid_input() {
    let dir = tempdir().unwrap();
    novel().args(["init", "test"]).current_dir(dir.path()).assert().success();

    let input = dir.path().join("bad.json");
    std::fs::write(&input, "not-json").unwrap();

    let out = novel()
        .args(["setting", "import", "--input"])
        .arg(&input)
        .arg("--json")
        .current_dir(dir.path())
        .assert()
        .code(2)
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errorId"], "invalid_input");
}

// ── constraint import ───────────────────────────────────────

#[test]
fn constraint_import_idempotent_skip() {
    let dir = tempdir().unwrap();
    novel().args(["init", "test"]).current_dir(dir.path()).assert().success();

    let input = dir.path().join("constraints.json");
    std::fs::write(
        &input,
        r#"{"constraints":[{"constraintType":"plot","scope":"world","name":"时间线一致","content":"时间线必须一致","severity":"hard"},{"constraintType":"world","scope":"world","name":"魔法守恒","content":"魔力守恒","severity":"warning"}]}"#,
    )
    .unwrap();

    let out = novel()
        .args(["constraint", "import", "--input"])
        .arg(&input)
        .arg("--json")
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["importedCount"], 2);
    assert_eq!(v["skippedCount"], 0);

    // 幂等：再次导入全部跳过
    let out = novel()
        .args(["constraint", "import", "--input"])
        .arg(&input)
        .arg("--json")
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["importedCount"], 0);
    assert_eq!(v["skippedCount"], 2);
}

#[test]
fn constraint_import_invalid_severity_returns_invalid_input() {
    let dir = tempdir().unwrap();
    novel().args(["init", "test"]).current_dir(dir.path()).assert().success();

    let input = dir.path().join("bad-constraint.json");
    std::fs::write(
        &input,
        r#"{"constraints":[{"constraintType":"plot","scope":"world","name":"x","content":"y","severity":"fatal"}]}"#,
    )
    .unwrap();

    let out = novel()
        .args(["constraint", "import", "--input"])
        .arg(&input)
        .arg("--json")
        .current_dir(dir.path())
        .assert()
        .code(2)
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errorId"], "invalid_input");
}

// ── view summary / entity / graph ───────────────────────────

#[test]
fn view_summary_counts() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["view", "summary", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schemaVersion"], CURRENT_SCHEMA_VERSION.to_string());
    assert_eq!(v["counts"]["volume"], 1);
    assert_eq!(v["counts"]["chapter"], 1);
    assert_eq!(v["counts"]["mainplotNode"], 1);
    assert_eq!(v["counts"]["verdict"], 1);
    assert!(v["statuses"]["chapter"].is_object());
}

#[test]
fn view_entity_returns_node_and_neighborhood() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["view", "entity", "chapter", "chapter-001", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["entityType"], "chapter");
    assert_eq!(v["id"], "chapter-001");
    assert_eq!(v["node"]["entityType"], "chapter");
    assert_eq!(v["node"]["label"], "测试章节");

    // 邻域应含：chapter → volume（belongs_to）+ chapter → mp-1-001（lands_on）
    let rels = v["relationships"].as_array().unwrap();
    assert!(rels.iter().any(|e| e["relation"] == "lands_on" && e["target"] == "mp-1-001"));
    assert!(rels.iter().any(|e| e["relation"] == "belongs_to" && e["target"] == "1"));
}

#[test]
fn view_entity_missing_returns_not_found() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["view", "entity", "chapter", "chapter-999", "--json"])
        .current_dir(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errorId"], "chapter_not_found");
}

#[test]
fn view_entity_invalid_type_returns_usage() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["view", "entity", "bogus", "x", "--json"])
        .current_dir(dir.path())
        .assert()
        .code(2)
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errorId"], "usage");
}

#[test]
fn view_graph_returns_nodes_and_edges() {
    let dir = tempdir().unwrap();
    setup_world(&dir);

    let out = novel()
        .args(["view", "graph", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schemaVersion"], CURRENT_SCHEMA_VERSION.to_string());

    let nodes = v["nodes"].as_array().unwrap();
    assert!(nodes.iter().any(|n| n["id"] == "chapter-001" && n["entityType"] == "chapter"));
    assert!(nodes.iter().any(|n| n["id"] == "mp-1-001" && n["entityType"] == "mainplot-node"));
    assert!(nodes.iter().any(|n| n["id"] == "1" && n["entityType"] == "volume"));

    let edges = v["edges"].as_array().unwrap();
    assert!(edges.iter().any(|e| e["relation"] == "lands_on" && e["source"] == "chapter-001" && e["target"] == "mp-1-001"));
    assert!(edges.iter().any(|e| e["relation"] == "belongs_to" && e["source"] == "chapter-001" && e["target"] == "1"));
}

#[test]
fn view_summary_empty_world() {
    let dir = tempdir().unwrap();
    novel().args(["init", "test"]).current_dir(dir.path()).assert().success();

    let out = novel()
        .args(["view", "summary", "--json"])
        .current_dir(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["counts"]["volume"], 0);
    assert_eq!(v["counts"]["chapter"], 0);
}
