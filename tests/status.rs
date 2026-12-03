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

fn git(repo: &Path, arguments: &[&str]) {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn project() -> (tempfile::TempDir, Value) {
    // Windows canonical paths carry a `\\?\` prefix that Git cannot use.
    let temporary = std::env::temp_dir().canonicalize().unwrap();
    let temporary = std::path::PathBuf::from(
        temporary
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_owned(),
    );
    let directory = tempfile::tempdir_in(temporary).unwrap();
    let repo = directory.path();
    std::fs::write(
        repo.join("package.json"),
        r#"{"dependencies":{"react":"^18"}}"#,
    )
    .unwrap();
    std::fs::write(repo.join(".gitignore"), ".upgrade/\n").unwrap();
    git(repo, &["init", "-q"]);
    git(repo, &["add", "-A"]);
    git(
        repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.org",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    let rungs: Vec<_> = [
        ("node@20", "node", "runtime", "18.20.0", "20.10.0"),
        (
            "@scope/widget@2",
            "@scope/widget",
            "package",
            "1.0.0",
            "2.0.0",
        ),
        ("react@19", "react", "package", "18.3.1", "19.1.0"),
    ]
    .into_iter()
    .map(|(id, name, kind, from, to)| {
        json!({
            "id":id, "query":{"ecosystem":"node", "kind":kind, "name":name},
            "from":from, "to":to, "release_notes_url":null
        })
    })
    .collect();
    let plan = json!({
        "schema":"upgrade-anything/plan@1",
        "inventory":{"schema":"upgrade-anything/inventory@1", "ecosystems":[]},
        "starting_versions":[], "rungs":rungs
    });
    std::fs::create_dir(repo.join(".upgrade")).unwrap();
    std::fs::write(repo.join(".upgrade/plan.json"), plan.to_string()).unwrap();
    (directory, plan)
}

fn report(repo: &Path) -> Value {
    let output = run(repo, &["status", "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn pending_status_shows_the_plan_in_order_and_never_writes_state() {
    let (directory, plan) = project();
    let repo = directory.path();
    let status = report(repo);
    assert_eq!(status["schema"], "upgrade-anything/status@1");
    assert_eq!(status["plan"], plan);
    let ids: Vec<_> = status["rungs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rung| rung["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["node@20", "@scope/widget@2", "react@19"]);
    for rung in status["rungs"].as_array().unwrap() {
        assert_eq!(rung["state"], "pending");
        assert!(rung["branch"].is_null());
        assert!(rung["worktree"].is_null());
    }
    let output = run(repo, &["status"]);
    assert!(output.status.success());
    let human = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "RUNG", "FROM", "TO", "STATE", "BRANCH", "pending", "node@20", "18.20.0", "20.10.0",
    ] {
        assert!(human.contains(expected), "{expected}");
    }
    assert_eq!(
        run(repo, &["status", "--json"]).stdout,
        run(repo, &["status", "--json"]).stdout
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(repo.join(".upgrade/plan.json")).unwrap())
            .unwrap(),
        plan
    );
    assert_eq!(std::fs::read_dir(repo.join(".upgrade")).unwrap().count(), 1);
}

#[test]
fn status_recognizes_existing_branches_and_scoped_worktrees_without_run_records() {
    let (directory, _) = project();
    let repo = directory.path();
    git(repo, &["branch", "upgrade-anything/node@20"]);
    let worktree = repo
        .join(".upgrade")
        .join("worktrees")
        .join("@scope")
        .join("widget@2");
    std::fs::create_dir_all(worktree.parent().unwrap()).unwrap();
    git(
        repo,
        &[
            "worktree",
            "add",
            "-b",
            "upgrade-anything/@scope/widget@2",
            worktree.to_str().unwrap(),
            "HEAD",
        ],
    );
    let status = report(repo);
    assert_eq!(status["rungs"][0]["state"], "in-progress");
    assert_eq!(status["rungs"][0]["branch"], "upgrade-anything/node@20");
    assert!(status["rungs"][0]["worktree"].is_null());
    assert_eq!(status["rungs"][1]["state"], "in-progress");
    assert_eq!(
        status["rungs"][1]["branch"],
        "upgrade-anything/@scope/widget@2"
    );
    assert_eq!(status["rungs"][1]["worktree"], worktree.to_str().unwrap());
    assert_eq!(status["rungs"][2]["state"], "pending");
    assert!(!repo.join(".upgrade/runs").exists());
}

#[test]
fn errors_after_worktree_creation_are_recorded_as_failed_unverified() {
    let (directory, _) = project();
    let repo = directory.path();
    let output = run(repo, &["go", "--rung", "node@20", "--rounds", "0"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("rung ecosystem is not in the plan inventory")
    );
    let status = report(repo);
    assert_eq!(status["rungs"][0]["state"], "failed:unverified");
    assert_eq!(status["rungs"][0]["branch"], "upgrade-anything/node@20");
    assert!(repo.join(".upgrade/runs/node@20.json").is_file());
}

fn save_record(repo: &Path, plan: &Value, state: &str) -> Value {
    let record = json!({
        "schema":"upgrade-anything/run@1", "rung":plan["rungs"][1], "state":state,
        "branch":"upgrade-anything/@scope/widget@2",
        "worktree":repo.join(".upgrade/worktrees/@scope/widget@2")
    });
    std::fs::create_dir_all(repo.join(".upgrade/runs/@scope")).unwrap();
    std::fs::write(
        repo.join(".upgrade/runs/@scope/widget@2.json"),
        record.to_string(),
    )
    .unwrap();
    record
}

#[test]
fn status_reads_all_recorded_rung_states_and_validates_saved_identity() {
    let (directory, plan) = project();
    let repo = directory.path();
    for state in [
        "in-progress",
        "verified",
        "failed:cheated",
        "failed:regression",
        "failed:needs-review",
        "failed:unverified",
        "failed:pre-existing-failure",
    ] {
        save_record(repo, &plan, state);
        assert_eq!(report(repo)["rungs"][1]["state"], state);
    }
    let valid = save_record(repo, &plan, "verified");
    for (field, value) in [
        ("schema", json!("unsupported")),
        ("state", json!("success")),
        (
            "rung",
            json!({"id":"@scope/widget@2", "query":plan["rungs"][1]["query"], "from":"1.0.0", "to":"3.0.0", "release_notes_url":null}),
        ),
        ("branch", json!("other-branch")),
        ("worktree", json!(repo.join("other-worktree"))),
    ] {
        let mut invalid = valid.clone();
        invalid[field] = value;
        let path = repo.join(".upgrade/runs/@scope/widget@2.json");
        std::fs::write(&path, invalid.to_string()).unwrap();
        let output = run(repo, &["status", "--json"]);
        assert_eq!(output.status.code(), Some(1), "{field}");
        assert!(output.stdout.is_empty(), "{field}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), invalid.to_string());
    }
}

#[test]
fn status_handles_empty_plans_and_reports_missing_or_invalid_plans() {
    let (directory, mut plan) = project();
    let repo = directory.path();
    let path = repo.join(".upgrade/plan.json");
    plan["rungs"] = json!([]);
    std::fs::write(&path, plan.to_string()).unwrap();
    assert_eq!(report(repo)["rungs"], json!([]));
    let output = run(repo, &["status"]);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("No upgrades planned.")
    );
    plan["schema"] = json!("unsupported");
    for contents in [plan.to_string(), "{".to_owned()] {
        std::fs::write(&path, contents).unwrap();
        let output = run(repo, &["status", "--json"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
    std::fs::remove_file(path).unwrap();
    let output = run(repo, &["status", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("run `plan` first")
    );
    assert_eq!(std::fs::read_dir(repo.join(".upgrade")).unwrap().count(), 0);
}

#[test]
fn unsafe_rung_ids_are_rejected_without_reading_outside_upgrade() {
    let (directory, mut plan) = project();
    let repo = directory.path();
    plan["rungs"][0]["id"] = json!("../../outside");
    std::fs::write(repo.join(".upgrade/plan.json"), plan.to_string()).unwrap();
    let output = run(repo, &["status", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("unsafe path component")
    );
    assert_eq!(std::fs::read_dir(repo.join(".upgrade")).unwrap().count(), 1);
}
