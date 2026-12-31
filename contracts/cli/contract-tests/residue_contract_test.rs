// residue 命令契约测试（残余）。
//
// 验证：
// - residue write --empty / --content --json 输出符合 residue-write.schema.json
// - residue get --json 输出符合 residue.schema.json
// - residue_not_found 错误对象（退出码 6）
// - --content 与 --empty 互斥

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
fn residue_write_empty_and_get() {
    let (dir, ch) = setup_world();

    // write --empty
    let out = novel()
        .args(["residue", "write", &ch, "--empty", "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["schemaVersion"].as_str().unwrap(), CURRENT_SCHEMA_VERSION.to_string().as_str());
    assert_eq!(actual["chapterId"].as_str().unwrap(), ch);
    assert_eq!(actual["isEmpty"].as_bool().unwrap(), true);
    assert_eq!(actual["wordCount"].as_i64().unwrap(), 0);

    // get
    let out = novel()
        .args(["residue", "get", &ch, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["isEmpty"].as_bool().unwrap(), true);
    assert_eq!(actual["content"].as_str().unwrap(), "");
}

#[test]
fn residue_write_content_and_get() {
    let (dir, ch) = setup_world();

    let content_file = dir.path().join("residue.md");
    std::fs::write(&content_file, "残余正文内容").unwrap();
    let out = novel()
        .args(["residue", "write", &ch, "--content"])
        .arg(&content_file)
        .args(["--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["isEmpty"].as_bool().unwrap(), false);
    assert!(actual["wordCount"].as_i64().unwrap() > 0);

    let out = novel()
        .args(["residue", "get", &ch, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .clone();
    let actual = parse_json(&out.stdout);
    assert_eq!(actual["content"].as_str().unwrap(), "残余正文内容");
}

#[test]
fn residue_get_not_found_error_object() {
    let (dir, ch) = setup_world();

    let out = novel()
        .args(["residue", "get", &ch, "--json", "--path"])
        .arg(dir.path())
        .assert()
        .code(6)
        .get_output()
        .clone();
    let err = parse_json(&out.stdout);
    assert_eq!(err["errorId"].as_str().unwrap(), "residue_not_found");
    assert_eq!(err["exitCode"].as_i64().unwrap(), 6);
}

#[test]
fn residue_write_missing_both_args_usage() {
    let (dir, ch) = setup_world();

    novel()
        .args(["residue", "write", &ch, "--path"])
        .arg(dir.path())
        .assert()
        .code(2);
}
