use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

fn cli(repo: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(arguments)
        .arg("--repo")
        .arg(repo)
        .output()
        .unwrap()
}

fn serve(repo: &Path, requests: &str) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .arg("mcp")
        .arg("--repo")
        .arg(repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(requests.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("stdout must contain only JSON-RPC messages"))
        .collect()
}

fn initialized_requests(version: &str, calls: &[Value]) -> String {
    let mut messages = vec![
        json!({"jsonrpc":"2.0","id":"init","method":"initialize","params":{
            "protocolVersion":version,"capabilities":{},"clientInfo":{"name":"offline","version":"1"}
        }}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    ];
    messages.extend_from_slice(calls);
    messages.iter().map(|value| format!("{value}\n")).collect()
}

fn call(id: u32, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}})
}

fn report(response: &Value) -> Value {
    let result = &response["result"];
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    if let Some(structured) = result.get("structuredContent") {
        assert_eq!(&text, structured);
    }
    text
}

fn git(repo: &Path, arguments: &[&str]) {
    let output = Command::new("git")
        .current_dir(repo)
        .args([
            "-c",
            "user.name=MCP Fixture",
            "-c",
            "user.email=mcp@example.invalid",
        ])
        .args(arguments)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn project(repo: &Path) {
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    std::fs::write(
        repo.join("calc.py"),
        "def value():\n    return 1\n\nif __name__ == '__main__':\n    print(value())\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("pyproject.toml"),
        "[project]\nname = 'mcp-fixture'\nversion = '0.1.0'\ndependencies = ['widget>=1,<2']\n",
    )
    .unwrap();
    std::fs::write(repo.join("tests/test_calc.py"), "import unittest\nfrom calc import value\n\nclass Calc(unittest.TestCase):\n    def test_value(self):\n        self.assertEqual(value(), 1)\n").unwrap();
    git(repo, &["init", "-q"]);
    git(repo, &["add", "."]);
    git(repo, &["commit", "-qm", "baseline"]);
    let cache = repo.join(".upgrade/cache/python/package");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(
        cache.join("widget.json"),
        json!({
            "schema":"upgrade-anything/versions@1",
            "query":{"ecosystem":"python","kind":"package","name":"widget"},
            "versions":["1.0.0","2.0.0"],"dependencies":[],"release_notes_url":null,"lts_majors":[]
        })
        .to_string(),
    )
    .unwrap();
}

#[test]
fn recorded_session_returns_the_existing_reports_without_protocol_noise_or_agents() {
    let temp = tempfile::tempdir().unwrap();
    project(temp.path());
    let responses = serve(temp.path(), include_str!("fixtures/mcp/session.jsonl"));
    assert_eq!(responses.len(), 8);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(responses[0]["result"]["capabilities"], json!({"tools":{}}));
    let names: Vec<_> = responses[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["freeze", "gate", "plan", "status"]);
    assert_eq!(responses[1]["id"], "catalog");
    let paths = [".upgrade/plan.json", ".upgrade/baseline/baseline.json"];
    for (response, path) in responses[2..4].iter().zip(paths) {
        let saved: Value =
            serde_json::from_slice(&std::fs::read(temp.path().join(path)).unwrap()).unwrap();
        assert_eq!(report(response), saved);
        assert_eq!(response["result"]["isError"], false);
    }
    for (response, command) in [(&responses[4], "gate"), (&responses[5], "status")] {
        let output = cli(temp.path(), &[command, "--json"]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            report(response),
            serde_json::from_slice::<Value>(&output.stdout).unwrap()
        );
        assert_eq!(response["result"]["isError"], false);
    }
    assert_eq!(report(&responses[4])["verdict"], "verified");
    assert_eq!(report(&responses[5])["rungs"][0]["state"], "pending");
    assert_eq!(responses[6]["result"]["isError"], true);
    assert!(
        report(&responses[6])["error"]
            .as_str()
            .unwrap()
            .contains("baseline already exists")
    );
    assert_eq!(responses[7], json!({"jsonrpc":"2.0","id":7,"result":{}}));
    assert!(!temp.path().join(".upgrade/worktrees").exists());
    assert!(!temp.path().join(".upgrade/runs").exists());
}

#[test]
fn recorded_invalid_requests_recover_and_notifications_cannot_execute_tools() {
    let temp = tempfile::tempdir().unwrap();
    let responses = serve(temp.path(), include_str!("fixtures/mcp/errors.jsonl"));
    assert_eq!(responses.len(), 21);
    for (index, code) in [
        (0, -32700),
        (1, -32600),
        (2, -32600),
        (3, -32600),
        (4, -32600),
        (5, -32600),
        (6, -32000),
        (7, -32601),
        (8, -32602),
        (10, -32000),
        (11, -32602),
        (12, -32602),
        (13, -32602),
        (14, -32602),
        (15, -32602),
    ] {
        assert_eq!(responses[index]["error"]["code"], code, "response {index}");
    }
    assert_eq!(responses[9]["result"]["protocolVersion"], "2025-11-25");
    for response in &responses[16..20] {
        assert_eq!(response["result"]["isError"], true);
        assert_eq!(report(response)["schema"], "upgrade-anything/mcp-error@1");
    }
    assert_eq!(responses[20]["result"], json!({}));
    assert!(!temp.path().join(".upgrade").exists());
}

#[test]
fn gate_failures_keep_their_verdict_and_resolve_worktrees_relative_to_repo() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    project(repo);
    let frozen = serve(
        repo,
        &initialized_requests("2025-11-25", &[call(1, "freeze", json!({}))]),
    );
    assert_eq!(frozen[1]["result"]["isError"], false);
    let target = repo.join(".upgrade/worktrees/fixture");
    std::fs::create_dir_all(target.join("tests")).unwrap();
    std::fs::copy(
        repo.join("tests/test_calc.py"),
        target.join("tests/test_calc.py"),
    )
    .unwrap();
    std::fs::copy(repo.join("pyproject.toml"), target.join("pyproject.toml")).unwrap();
    std::fs::write(target.join("calc.py"), "def value():\n    return 2\n").unwrap();
    let requests = initialized_requests(
        "2025-11-25",
        &[call(
            1,
            "gate",
            json!({"worktree":".upgrade/worktrees/fixture"}),
        )],
    );
    let responses = serve(repo, &requests);
    assert_eq!(responses[1]["result"]["isError"], true);
    assert_eq!(report(&responses[1])["verdict"], "regression");
    std::fs::write(target.join("tests/test_calc.py"), "").unwrap();
    let responses = serve(repo, &requests);
    assert_eq!(responses[1]["result"]["isError"], true);
    assert_eq!(report(&responses[1])["verdict"], "cheated");
    let findings = report(&responses[1])["anti_cheat"]["findings"]
        .as_array()
        .unwrap()
        .clone();
    assert!(
        findings
            .iter()
            .any(|finding| finding["rule"] == "test-count-decreased"
                || finding["rule"] == "test-deleted")
    );
}

#[test]
fn older_protocol_versions_get_text_reports_and_newer_versions_get_structured_reports() {
    let temp = tempfile::tempdir().unwrap();
    for version in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"] {
        let responses = serve(
            temp.path(),
            &initialized_requests(version, &[call(1, "status", json!({}))]),
        );
        assert_eq!(responses[0]["result"]["protocolVersion"], version);
        assert_eq!(
            responses[1]["result"].get("structuredContent").is_some(),
            version >= "2025-06-18"
        );
        assert_eq!(responses[1]["result"]["isError"], true);
        assert_eq!(
            report(&responses[1])["schema"],
            "upgrade-anything/mcp-error@1"
        );
    }
}

#[test]
fn failed_freezes_report_the_failed_baseline_and_force_replacement_is_explicit() {
    let temp = tempfile::tempdir().unwrap();
    project(temp.path());
    let responses = serve(
        temp.path(),
        &initialized_requests(
            "2025-11-25",
            &[
                call(1, "freeze", json!({"test_cmd":"exit 7"})),
                call(2, "freeze", json!({"test_cmd":"exit 0"})),
                call(3, "freeze", json!({"test_cmd":"exit 0","force":true})),
            ],
        ),
    );
    assert_eq!(responses[1]["result"]["isError"], true);
    assert_eq!(report(&responses[1])["test"]["exit_code"], 7);
    assert_eq!(responses[2]["result"]["isError"], true);
    assert!(
        report(&responses[2])["error"]
            .as_str()
            .unwrap()
            .contains("baseline already exists")
    );
    assert_eq!(responses[3]["result"]["isError"], false);
    assert_eq!(report(&responses[3])["test"]["exit_code"], 0);
}

#[test]
fn missing_repo_is_a_startup_error_and_eof_needs_no_shutdown_request() {
    let temp = tempfile::tempdir().unwrap();
    let output = cli(&temp.path().join("missing"), &["mcp"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("resolving MCP repository"));
    assert!(serve(temp.path(), "").is_empty());
}

#[test]
fn cli_oracle_recording_and_replay_keep_stdout_as_json_rpc_only() {
    let temp = tempfile::tempdir().unwrap();
    project(temp.path());
    let responses = serve(
        temp.path(),
        &initialized_requests(
            "2025-11-25",
            &[
                call(1, "freeze", json!({"cli":["python3 calc.py"]})),
                call(2, "gate", json!({})),
            ],
        ),
    );
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[1]["result"]["isError"], false);
    let baseline = report(&responses[1]);
    assert_eq!(
        baseline["oracle"]["schema"],
        "upgrade-anything/oracle-recording@1"
    );
    assert!(baseline["oracle"]["targets"][0]["cases"].as_u64().unwrap() > 0);
    assert_eq!(responses[2]["result"]["isError"], false);
    assert_eq!(report(&responses[2])["verdict"], "verified");
}

#[test]
fn legacy_batches_preserve_ids_and_omit_notification_responses() {
    let temp = tempfile::tempdir().unwrap();
    for version in ["2024-11-05", "2025-03-26"] {
        let batch = json!([
            {"jsonrpc":"2.0","id":"batch-ping","method":"ping"},
            {"jsonrpc":"2.0","method":"notifications/unknown"},
            call(1, "status", json!({})),
            17
        ]);
        let requests = initialized_requests(
            version,
            &[
                batch,
                json!([{"jsonrpc":"2.0","method":"notifications/unknown"}]),
                json!({"jsonrpc":"2.0","id":"after-batch","method":"ping"}),
            ],
        );
        let responses = serve(temp.path(), &requests);
        assert_eq!(responses.len(), 3);
        let batch = responses[1].as_array().unwrap();
        assert_eq!(batch.len(), 3);
        assert_eq!(
            batch[0],
            json!({"jsonrpc":"2.0","id":"batch-ping","result":{}})
        );
        assert_eq!(batch[1]["id"], 1);
        assert_eq!(batch[1]["result"]["isError"], true);
        assert_eq!(batch[2]["error"]["code"], -32600);
        assert_eq!(responses[2]["id"], "after-batch");
    }
}

#[test]
fn modern_protocol_batches_are_rejected_without_executing_tools() {
    let temp = tempfile::tempdir().unwrap();
    for version in ["2025-06-18", "2025-11-25"] {
        let requests = initialized_requests(
            version,
            &[
                json!([call(1, "freeze", json!({"test_cmd":"exit 0"}))]),
                json!({"jsonrpc":"2.0","id":"after-batch","method":"ping"}),
            ],
        );
        let responses = serve(temp.path(), &requests);
        assert_eq!(responses.len(), 3);
        assert_eq!(responses[1]["error"]["code"], -32600);
        assert_eq!(responses[2]["id"], "after-batch");
        assert!(!temp.path().join(".upgrade").exists());
    }
}
