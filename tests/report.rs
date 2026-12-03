use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

fn run(repo: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(arguments)
        .arg("--repo")
        .arg(repo)
        .output()
        .unwrap()
}

fn project() -> tempfile::TempDir {
    // The saved run must name the canonical worktree: temp paths are symlinked on macOS
    // (/var) and may use 8.3 short names on Windows. Canonical Windows paths carry `\\?\`.
    let temporary = std::env::temp_dir().canonicalize().unwrap();
    let temporary = std::path::PathBuf::from(
        temporary
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_owned(),
    );
    let directory = tempfile::tempdir_in(temporary).unwrap();
    let repo = directory.path();
    let selected = rung("react@19", "react", "18.3.1", "19.1.0");
    let other = rung("python@3.12", "python", "3.11.0", "3.12.0");
    let plan = json!({
        "schema":"upgrade-anything/plan@1",
        "inventory":{"schema":"upgrade-anything/inventory@1", "ecosystems":[]},
        "starting_versions":[], "rungs":[selected.clone(), other]
    });
    let baseline = json!({
        "schema":"upgrade-anything/baseline@1",
        "test":{"command":"npm test", "exit_code":0,
            "outcomes":[{"name":"works", "outcome":"passed"}],
            "output_tail":["1 test passed"]},
        "test_inventory":{"files":[]},
        "oracle":{"schema":"upgrade-anything/oracle-recording@1", "targets":[]}
    });
    let run_record = json!({
        "schema":"upgrade-anything/run@1", "rung":selected,
        "state":"failed:needs-review", "branch":"upgrade-anything/react@19",
        "worktree":repo.join(".upgrade/worktrees/react@19"),
        "rounds_started":1,
        "evaluations":[
            evaluation(0, "regression", "regression", "old API mismatch"),
            evaluation(1, "needs-review", "passed", "migration inspected")
        ]
    });
    write_json(repo, ".upgrade/plan.json", &plan);
    write_json(repo, ".upgrade/baseline/baseline.json", &baseline);
    write_json(repo, ".upgrade/runs/react@19.json", &run_record);
    directory
}

fn rung(id: &str, name: &str, from: &str, to: &str) -> Value {
    json!({
        "id":id,
        "query":{"ecosystem":"node", "kind":"package", "name":name},
        "from":from, "to":to, "release_notes_url":null
    })
}

fn evaluation(round: u32, verdict: &str, test_status: &str, line: &str) -> Value {
    json!({
        "agent_round":round,
        "report":{
        "schema":"upgrade-anything/gate@1", "verdict":verdict,
        "tests":{"status":test_status, "baseline_exit_code":0,
            "current_exit_code":if test_status == "passed" { 0 } else { 1 },
            "changed_tests":["tests/app.test.js"], "output_tail":[line], "errors":[]},
        "calls":{"status":"drifted", "recorded":1, "replayed":1,
            "truncated":false, "failing_calls":["app:compute: return value changed"], "errors":[]},
        "oracle":{"status":"drifted", "drifted":true,
            "targets":[{"id":"cli-001", "passed":1, "total":2,
                "failing_cases":["case <unsafe>"]}], "errors":[]},
        "anti_cheat":{"status":"needs-review", "errors":[], "findings":[{
            "rule":"test-api-rewritten", "severity":"soft",
            "paths":["tests/app.test.js"], "details":["updated for API change"],
            "excerpts":[{"path":"tests/app.test.js", "before_line":4, "line":4,
                "before":["assert(old())"], "after":["assert(new()) <script>"]}]
        }]},
        "advisory":{"redhanded":{"status":"unavailable", "finding_count":0,
            "exit_code":null, "findings":[], "errors":[]}}
        }
    })
}

fn write_json(repo: &Path, relative: &str, value: &Value) {
    let path = repo.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

#[test]
fn markdown_report_contains_plan_baseline_rounds_drift_and_diff() {
    let directory = project();
    let output = run(
        directory.path(),
        &["report", "--rung", "react@19", "--pr-body"],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let markdown = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "## Plan overview",
        "react@19",
        "18.3.1",
        "19.1.0",
        "Tests before upgrade",
        "npm test",
        "Tests after upgrade",
        "Agent repair rounds started: 1",
        "at agent round 1",
        "Behavior drift",
        "Python call replay",
        "app:compute: return value changed",
        "cli-001",
        "test-api-rewritten",
        "assert(old())",
        "assert(new()) <script>",
        "needs-review",
    ] {
        assert!(
            markdown.contains(expected),
            "missing {expected}: {markdown}"
        );
    }
    assert!(!markdown.contains("<html>"));
}

#[test]
fn html_report_is_self_contained_and_escapes_repository_content() {
    let directory = project();
    let output = run(
        directory.path(),
        &["report", "--rung", "react@19", "--format", "html"],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let html = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "<!doctype html>",
        "<style>",
        "Tests before upgrade",
        "Tests after upgrade",
        "Python call replay",
        "app:compute: return value changed",
        "test-api-rewritten",
        "assert(new()) &lt;script&gt;",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("<link"));
    assert!(!html.contains("<img"));
}

#[test]
fn report_defaults_to_all_rungs_and_rejects_unknown_rungs() {
    let directory = project();
    let all = run(directory.path(), &["report"]);
    assert!(all.status.success());
    let markdown = String::from_utf8(all.stdout).unwrap();
    assert!(markdown.contains("## react@19"));
    assert!(markdown.contains("## python@3.12"));
    let missing = run(directory.path(), &["report", "--rung", "missing@1"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("not in the plan"));
}
