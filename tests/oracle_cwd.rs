#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

fn run(repo: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(arguments)
        .arg("--repo")
        .arg(repo)
        .output()
        .unwrap()
}

fn gate(repo: &Path) -> Value {
    let output = run(repo, &["gate", "--json"]);
    serde_json::from_slice(&output.stdout).unwrap()
}

fn record(repo: &Path, command: &str, expected_stdout: &str, expected_stderr: &str) {
    let output = run(
        repo,
        &[
            "freeze",
            "--test-cmd",
            "node -e 'process.exit(0)'",
            "--cli",
            command,
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let cases = repo.join(".upgrade/baseline/oracle/cli-001/project/rust/app-cases");
    assert_eq!(
        fs::read_to_string(cases.join("exact-command.stdout")).unwrap(),
        expected_stdout
    );
    assert_eq!(
        fs::read_to_string(cases.join("exact-command.stderr")).unwrap(),
        expected_stderr
    );
    assert_eq!(gate(repo)["verdict"], "verified");
}

#[test]
fn external_node_clients_resolve_the_staged_subject_from_the_working_directory() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path().join("subject ' with spaces & punctuation");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("index.js"), "module.exports = 'original value'\n").unwrap();
    let client = directory.path().join("client.cjs");
    fs::write(
        &client,
        "const path = require('node:path');\nconsole.log(require(path.join(process.cwd(), 'index.js')));\n",
    )
    .unwrap();
    let command = format!("node \"{}\"", client.display());

    record(&repo, &command, "original value\n", "");
    fs::write(repo.join("index.js"), "module.exports = 'upgraded value'\n").unwrap();

    let changed = gate(&repo);
    assert_eq!(changed["verdict"], "regression", "{changed}");
    assert_eq!(changed["oracle"]["targets"][0]["passed"], 0);
}

#[test]
fn cli_recordings_preserve_relative_files_arguments_stderr_and_nonzero_exits() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("data.txt"), "original data").unwrap();
    fs::write(
        repo.path().join("reader.cjs"),
        "const fs = require('node:fs');\nconsole.log(fs.readFileSync('data.txt', 'utf8') + ':' + process.argv[2]);\nconsole.error('intentional diagnostic');\nprocess.exit(2);\n",
    )
    .unwrap();

    record(
        repo.path(),
        "node reader.cjs 'value with spaces & punctuation'",
        "original data:value with spaces & punctuation\n",
        "intentional diagnostic\n",
    );
    let status = repo
        .path()
        .join(".upgrade/baseline/oracle/cli-001/project/rust/app-cases/exact-command.toml");
    assert!(
        fs::read_to_string(status)
            .unwrap()
            .contains("status.code = 2")
    );
    fs::write(repo.path().join("data.txt"), "upgraded data").unwrap();
    let changed = gate(repo.path());
    assert_eq!(changed["verdict"], "regression", "{changed}");
    assert_eq!(changed["oracle"]["targets"][0]["passed"], 0);
}

#[test]
fn cli_recordings_preserve_literal_backslashes_in_unix_repository_paths() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path().join("subject \\ with a literal backslash");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("data.txt"), "original data").unwrap();
    fs::write(
        repo.join("reader.cjs"),
        "console.log(require('node:fs').readFileSync('data.txt', 'utf8'));\n",
    )
    .unwrap();

    record(&repo, "node reader.cjs", "original data\n", "");
    fs::write(repo.join("data.txt"), "upgraded data").unwrap();

    let changed = gate(&repo);
    assert_eq!(changed["verdict"], "regression", "{changed}");
    assert_eq!(changed["oracle"]["targets"][0]["passed"], 0);
}
