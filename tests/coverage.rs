use std::collections::{BTreeMap, HashSet};
use std::fs;

use assert_cmd::{Command, cargo::cargo_bin_cmd};
use serde::Deserialize;
use serde_json::{Value, json};

const UUID: &str = "c23bdfdc-fadc-4c7a-afe7-1558f59ca19c";

// Snapshot of the API reference, independent of the runtime catalog.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    command: String,
    method: String,
    path: String,
    #[serde(default)]
    query: BTreeMap<String, String>,
    body: Option<Value>,
}

fn path_arguments(cmd: &mut Command, case: &Case) -> String {
    let mut path = case.path.clone();
    let (id_flag, id) = match case.command.split_whitespace().next().unwrap() {
        "grids" => ("--grid-id", UUID),
        "recovery" => ("--token", UUID),
        _ => ("--page-id", "42"),
    };
    for (placeholder, flag, value) in [
        ("{idx}", id_flag, id),
        ("{access_id}", "--access-id", "grant123"),
        ("{file_id}", "--file-id", "12"),
        ("{comment_id}", "--comment-id", "31"),
        ("{column_slug}", "--column-slug", "name"),
        ("{row_id}", "--row-id", "7"),
        ("{session_id}", "--session-id", UUID),
        ("{task_id}", "--task-id", "task123"),
    ] {
        if path.contains(placeholder) {
            cmd.args([flag, value]);
            let segment = if flag == "--token" {
                "[REDACTED]"
            } else {
                value
            };
            path = path.replace(placeholder, segment);
        }
    }
    path
}

fn preview(case: &Case) {
    let dir = tempfile::tempdir().unwrap();
    let mut cmd = cargo_bin_cmd!("ywiki");
    cmd.current_dir(dir.path())
        .args(["--json", "--dry-run"])
        .args(case.command.split_whitespace());
    let path = path_arguments(&mut cmd, case);
    for (key, value) in &case.query {
        let flag = if key == "dry_run" {
            "--server-dry-run".to_owned()
        } else {
            format!("--{}", key.replace('_', "-"))
        };
        cmd.arg(flag).arg(value);
    }
    if let Some(body) = &case.body {
        cmd.arg("--data").arg(body.to_string());
    }
    match case.command.as_str() {
        "uploads part" => {
            fs::write(dir.path().join("part"), b"abc").unwrap();
            cmd.args(["--input", "part"]);
        }
        "attachments download" | "attachments download-by-url" | "attachments preview" => {
            cmd.args(["--output", "download"]);
        }
        _ => {}
    }
    let result = cmd.assert().success();
    let actual: Value = serde_json::from_slice(&result.get_output().stdout).unwrap();
    assert_eq!(actual["method"], case.method, "{}", case.command);
    assert_eq!(actual["path"], path, "{}", case.command);
    assert_eq!(actual["query"], json!(case.query), "{}", case.command);
    if let Some(body) = &case.body {
        assert_eq!(&actual["body"], body, "{}", case.command);
    }
    assert!(!dir.path().join("download").exists());
}

#[test]
fn every_documented_operation_previews_the_expected_request() {
    let result = cargo_bin_cmd!("ywiki")
        .args(["--json", "catalog"])
        .assert()
        .success();
    let catalog: Value = serde_json::from_slice(&result.get_output().stdout).unwrap();
    let mut commands = HashSet::new();
    for line in include_str!("fixtures/operations.jsonl").lines() {
        let case: Case = serde_json::from_str(line).unwrap();
        preview(&case);
        assert!(commands.insert(case.command), "duplicate case: {line}");
    }
    assert_eq!(commands.len(), 62);
    assert_eq!(
        catalog["operations"].as_array().unwrap().len(),
        commands.len()
    );
}

#[test]
fn dry_run_rejects_missing_upload_input() {
    let dir = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("ywiki")
        .current_dir(dir.path())
        .args([
            "--json",
            "--dry-run",
            "uploads",
            "part",
            "--session-id",
            UUID,
            "--part-number",
            "1",
            "--input",
            "missing",
        ])
        .assert()
        .failure()
        .stdout("");
    assert!(dir.path().read_dir().unwrap().next().is_none());
}
