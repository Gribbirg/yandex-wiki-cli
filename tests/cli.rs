use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use serde_json::json;

const BIN: &str = "ywiki";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn version_uses_the_installed_command_name() {
    cargo_bin_cmd!("ywiki")
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("{BIN} {VERSION}\n"));
}

#[test]
fn debug_output_stays_out_of_json() {
    let result = cargo_bin_cmd!("ywiki")
        .args(["--json", "--verbose"])
        .assert()
        .success()
        .stderr(predicate::str::contains("running command"));
    let value: serde_json::Value = serde_json::from_slice(&result.get_output().stdout).unwrap();
    assert_eq!(
        value,
        json!({
            "name": "ywiki",
            "version": env!("CARGO_PKG_VERSION"),
            "dry_run": false
        })
    );
}

#[test]
fn quiet_preview_leaves_the_directory_empty() {
    let dir = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("ywiki")
        .current_dir(dir.path())
        .args(["--quiet", "--dry-run"])
        .assert()
        .success()
        .stdout(format!("[dry-run] {BIN} {VERSION}\n"))
        .stderr("");
    assert!(dir.path().read_dir().unwrap().next().is_none());
}

#[test]
fn incompatible_flags_are_usage_errors() {
    cargo_bin_cmd!("ywiki")
        .args(["--quiet", "--verbose"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("--verbose"));
}

#[test]
fn mutations_require_explicit_apply_and_reject_mixed_modes() {
    for flags in [&[][..], &["--dry-run", "--apply"][..]] {
        cargo_bin_cmd!("ywiki")
            .args(["pages", "delete", "--page-id", "42"])
            .args(flags)
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::contains("--apply"));
    }
    cargo_bin_cmd!("ywiki")
        .args(["--dry-run", "uploads", "abort-all", "--apply"])
        .assert()
        .code(2)
        .stdout("");
    cargo_bin_cmd!("ywiki")
        .env_remove("WIKI_TOKEN")
        .env_remove("WIKI_IAM_TOKEN")
        .args(["pages", "delete", "--page-id", "42", "--apply"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::contains("WIKI_TOKEN"));
}

#[test]
fn rejects_bad_input_before_network_access() {
    for args in [
        vec!["pages", "get", "--slug", "https://wiki.yandex.ru/homepage"],
        vec!["pages", "revisions", "--page-id", "42", "--page-size", "51"],
        vec![
            "pages",
            "append",
            "--page-id",
            "42",
            "--data",
            r#"{"content":"x"}"#,
        ],
        vec!["pages", "create", "--data", r#"{"title":"Missing slug"}"#],
        vec!["pages", "create", "--data", "[]"],
        vec!["search", "--query", "x", "--data", "{}"],
        vec!["search", "--data", r#"{"query":"x","limit":51}"#],
        vec!["grids", "get", "--grid-id", "123"],
        vec!["operations", "clone", "--task-id", ".."],
    ] {
        cargo_bin_cmd!("ywiki")
            .arg("--dry-run")
            .args(args)
            .assert()
            .code(2)
            .stdout("");
    }
}

#[test]
fn utf8_json_from_stdin_and_file_preserves_nested_fields() {
    let dir = tempfile::tempdir().unwrap();
    let data = json!({"query":"дизайн","filters":{"cluster":"команда/проект"},"limit":5});
    std::fs::write(dir.path().join("input.json"), data.to_string()).unwrap();
    for file in ["-", "input.json"] {
        let result = cargo_bin_cmd!("ywiki")
            .current_dir(dir.path())
            .args(["search", "--data-file", file, "--json", "--dry-run"])
            .write_stdin(data.to_string())
            .assert()
            .success()
            .stderr("");
        let output: serde_json::Value =
            serde_json::from_slice(&result.get_output().stdout).unwrap();
        assert_eq!(output["body"], data);
    }
}

#[test]
fn search_shortcut_and_path_segment_encoding() {
    let result = cargo_bin_cmd!("ywiki")
        .args(["search", "--query", "Сроки проекта", "--json", "--dry-run"])
        .assert()
        .success();
    let output: serde_json::Value = serde_json::from_slice(&result.get_output().stdout).unwrap();
    assert_eq!(output["body"], json!({"query":"Сроки проекта"}));
    cargo_bin_cmd!("ywiki")
        .args(["operations", "move", "--task-id", "a/b?#%", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "/v1/operations/move/a%2Fb%3F%23%25",
        ));
}

#[test]
fn offline_preview_never_includes_credentials() {
    let secret = "deadbeef-1234-4123-8123-123456789abc";
    cargo_bin_cmd!("ywiki")
        .env("WIKI_TOKEN", "fake-oauth")
        .env("WIKI_ORG_ID", "fake-org")
        .args([
            "recovery",
            "restore",
            "--token",
            secret,
            "--dry-run",
            "--verbose",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("[REDACTED]"))
        .stdout(predicate::str::contains(secret).not())
        .stdout(predicate::str::contains("fake-").not())
        .stderr(predicate::str::contains(secret).not())
        .stderr(predicate::str::contains("fake-").not());
}
