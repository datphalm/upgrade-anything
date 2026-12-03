use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use super::fixture::{NodeFixture, assert_success, read_json};

#[test]
fn inside_agent_workflow_repairs_the_reported_worktree_without_launching_an_agent() {
    let project = NodeFixture::new();
    let root_head = project.git(&project.repo, &["rev-parse", "HEAD"]);
    let baseline_path = project.repo.join(".upgrade/baseline/baseline.json");
    let baseline = fs::read(&baseline_path).unwrap();
    let agent = project.repo.join(".upgrade/npm-tools/claude");
    fs::write(&agent, "#!/bin/sh\nexit 99\n").unwrap();
    fs::set_permissions(&agent, fs::Permissions::from_mode(0o755)).unwrap();
    let arguments = ["up", "fake-node-upgrade@2", "--offline", "--rounds", "0"];

    assert_eq!(project.run(&arguments).status.code(), Some(1));
    let output = project.run(&["status", "--json"]);
    assert_success(&output);
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["rungs"][0]["state"], "failed:regression");
    let worktree = Path::new(status["rungs"][0]["worktree"].as_str().unwrap());
    assert_eq!(worktree, project.worktree());
    assert!(!worktree.join("TASK.md").exists());
    let source = fs::read_to_string(worktree.join("app.js")).unwrap();
    fs::write(
        worktree.join("app.js"),
        source.replace("oldValue", "newValue"),
    )
    .unwrap();
    assert_success(&project.run(&["gate", "--worktree", worktree.to_str().unwrap(), "--json"]));
    assert_success(&project.run(&["go", "--resume", "--rung", "fake-node-upgrade@2"]));
    assert_success(&project.run(&arguments));

    let record = read_json(&project.repo.join(".upgrade/runs/fake-node-upgrade@2.json"));
    assert_eq!(record["state"], "verified");
    assert_eq!(record["rounds_started"], 0);
    assert_eq!(fs::read(baseline_path).unwrap(), baseline);
    assert_eq!(
        project.git(&project.repo, &["rev-parse", "HEAD"]),
        root_head
    );
    assert_eq!(project.git(&project.repo, &["status", "--porcelain"]), "");
}

#[test]
fn up_chains_verified_rungs_preserves_repairs_and_rechecks_saved_results() {
    let project = multi_rung_project();
    let head = project.git(&project.repo, &["rev-parse", "HEAD"]);
    let arguments = [
        "up",
        "fake-node-upgrade@3",
        "--offline",
        "--agent",
        "node agents/ladder.cjs {task}",
        "--rounds",
        "1",
    ];

    let output = project.run(&arguments);

    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for major in [2, 3] {
        assert!(
            stdout.contains(&format!("✓ fake-node-upgrade@{major}")),
            "{stdout}"
        );
    }
    let first = read_json(&project.repo.join(".upgrade/runs/fake-node-upgrade@2.json"));
    let last = read_json(&project.repo.join(".upgrade/runs/fake-node-upgrade@3.json"));
    let first_head = project.git(
        &project.repo,
        &["rev-parse", "upgrade-anything/fake-node-upgrade@2"],
    );
    assert_eq!(first["base_head"], head);
    assert_eq!(last["base_head"], first_head);
    assert_eq!(last["rounds_started"], 1);
    let worktree = project.repo.join(".upgrade/worktrees/fake-node-upgrade@3");
    assert_eq!(project.git(&worktree, &["rev-parse", "HEAD^"]), first_head);
    assert!(
        fs::read_to_string(worktree.join("app.js"))
            .unwrap()
            .contains("finalValue")
    );
    assert_eq!(project.git(&project.repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(project.git(&project.repo, &["status", "--porcelain"]), "");
    let baseline = fs::read(project.repo.join(".upgrade/baseline/baseline.json")).unwrap();

    assert_success(&project.run(&arguments));
    assert_eq!(
        fs::read(project.repo.join(".upgrade/baseline/baseline.json")).unwrap(),
        baseline
    );
    let repeated = read_json(&project.repo.join(".upgrade/runs/fake-node-upgrade@3.json"));
    assert_eq!(repeated["rounds_started"], 1);
    assert!(
        repeated["evaluations"].as_array().unwrap().len()
            > last["evaluations"].as_array().unwrap().len()
    );
}

#[test]
fn up_stops_at_the_first_nonverified_rung_and_can_resume_with_an_agent() {
    let project = multi_rung_project();
    let output = project.run_without_agents(&["up", "fake-node-upgrade@3", "--offline"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("✗ fake-node-upgrade@2"));
    assert!(
        !project
            .repo
            .join(".upgrade/runs/fake-node-upgrade@3.json")
            .exists()
    );
    assert_eq!(
        project.git(
            &project.repo,
            &["branch", "--list", "upgrade-anything/fake-node-upgrade@3"]
        ),
        ""
    );

    assert_success(&project.run(&[
        "up",
        "fake-node-upgrade@3",
        "--offline",
        "--agent",
        "node agents/ladder.cjs {task}",
        "--rounds",
        "1",
    ]));
    let last = read_json(&project.repo.join(".upgrade/runs/fake-node-upgrade@3.json"));
    assert_eq!(last["state"], "verified");
}

#[test]
fn up_does_not_reuse_saved_upgrades_after_the_source_head_changes() {
    let project = NodeFixture::new();
    let arguments = [
        "up",
        "fake-node-upgrade@2",
        "--offline",
        "--agent",
        "node agents/fix.cjs {task}",
        "--rounds",
        "1",
    ];
    assert_success(&project.run(&arguments));
    fs::write(project.repo.join("new-source.txt"), "new HEAD\n").unwrap();
    project.git(&project.repo, &["add", "new-source.txt"]);
    project.git(&project.repo, &["commit", "-qm", "new source"]);

    let output = project.run(&arguments);

    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("different commit"), "{error}");
    assert!(error.contains("fresh clone"), "{error}");
    let baseline = read_json(&project.repo.join(".upgrade/baseline/baseline.json"));
    assert_eq!(
        baseline["source_head"],
        project.git(&project.repo, &["rev-parse", "HEAD"])
    );
}

#[test]
fn up_uses_the_first_installed_agent_and_passes_the_task_as_its_prompt() {
    let project = NodeFixture::new();
    let directory = project.repo.join(".upgrade/npm-tools");
    let script = r##"#!/usr/bin/env node
const fs = require('node:fs');
const assert = require('node:assert/strict');
assert.equal(process.argv[2], '-p');
assert.deepEqual(process.argv.slice(3, 5), ['--permission-mode', 'auto']);
assert.match(process.argv[5], /Rung: fake-node-upgrade@2/);
fs.writeFileSync('app.js', fs.readFileSync('app.js', 'utf8').replaceAll('oldValue', 'newValue'));
"##;
    fs::write(directory.join("claude"), script).unwrap();
    fs::set_permissions(directory.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
    for name in ["codex", "opencode"] {
        fs::write(directory.join(name), "#!/bin/sh\nexit 99\n").unwrap();
        fs::set_permissions(directory.join(name), fs::Permissions::from_mode(0o755)).unwrap();
    }

    let output = project.run(&["up", "fake-node-upgrade@2", "--offline", "--rounds", "1"]);

    assert_success(&output);
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("agent         claude (checked with Claude Code")
    );
}

#[test]
fn up_with_zero_rounds_says_repairs_are_disabled_instead_of_naming_an_agent() {
    let project = NodeFixture::new();

    let output = project.run(&["up", "fake-node-upgrade@2", "--offline", "--rounds", "0"]);

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("repairs       off (--rounds 0)"),
        "{stdout}"
    );
    assert!(!stdout.contains("agent  "), "{stdout}");
}

fn multi_rung_project() -> NodeFixture {
    let project = NodeFixture::new();
    let path = project
        .repo
        .join(".upgrade/cache/node/package/fake-node-upgrade.json");
    let mut catalog = read_json(&path);
    catalog["versions"]
        .as_array_mut()
        .unwrap()
        .push("3.0.0".into());
    fs::write(path, catalog.to_string()).unwrap();
    fs::write(
        project.repo.join("agents/ladder.cjs"),
        r#"
const fs = require('node:fs');
const assert = require('node:assert/strict');
const task = fs.readFileSync(process.argv[2], 'utf8');
const third = require('fake-node-upgrade/package.json').version === '3.0.0';
assert.match(task, third ? /fake-node-upgrade@3/ : /fake-node-upgrade@2/);
const source = fs.readFileSync('app.js', 'utf8');
const oldName = third ? 'newValue' : 'oldValue';
assert.ok(source.includes(oldName), 'previous rung repair must be present');
fs.writeFileSync('app.js', source.replaceAll(oldName, third ? 'finalValue' : 'newValue'));
"#,
    )
    .unwrap();
    project.git(&project.repo, &["add", "agents/ladder.cjs"]);
    project.git(&project.repo, &["commit", "-qm", "ladder repair agent"]);
    project
}

#[test]
fn up_runs_a_complete_offline_node_upgrade_and_writes_a_summary_report() {
    let project = NodeFixture::new();
    let baseline_path = project.repo.join(".upgrade/baseline/baseline.json");
    let baseline = fs::read(&baseline_path).unwrap();
    let output = project.run(&[
        "up",
        "fake-node-upgrade@2",
        "--offline",
        "--agent",
        "node agents/fix.cjs {task}",
        "--rounds",
        "1",
    ]);

    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("baseline      reused for HEAD"), "{stdout}");
    assert!(stdout.contains("✓ fake-node-upgrade@2"), "{stdout}");
    assert!(stdout.contains("branch  upgrade-anything/fake-node-upgrade@2"));
    assert!(stdout.contains(".upgrade/reports/fake-node-upgrade@2.md"));
    assert_eq!(fs::read(baseline_path).unwrap(), baseline);
    assert!(
        project
            .repo
            .join(".upgrade/reports/fake-node-upgrade@2.md")
            .is_file()
    );
    assert_eq!(
        project.git(&project.repo, &["show", "HEAD:package.json"]),
        fs::read_to_string(project.repo.join("package.json"))
            .unwrap()
            .trim()
    );
}

#[test]
fn up_replaces_a_baseline_frozen_from_a_dirty_checkout() {
    let project = NodeFixture::new();
    let source = fs::read_to_string(project.repo.join("app.js")).unwrap();
    fs::write(
        project.repo.join("app.js"),
        format!("{source}\n// not in HEAD\n"),
    )
    .unwrap();
    assert_success(&project.run(&["freeze", "--force"]));
    let baseline_path = project.repo.join(".upgrade/baseline/baseline.json");
    assert!(read_json(&baseline_path)["source_head"].is_null());
    fs::write(project.repo.join("app.js"), source).unwrap();

    let output = project.run(&[
        "up",
        "fake-node-upgrade@2",
        "--offline",
        "--agent",
        "node agents/fix.cjs {task}",
        "--rounds",
        "1",
    ]);

    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("baseline      recorded in"), "{stdout}");
    assert!(!stdout.contains("reused for HEAD"), "{stdout}");
    assert_eq!(
        read_json(&baseline_path)["source_head"],
        project.git(&project.repo, &["rev-parse", "HEAD"])
    );
}

#[test]
fn up_accepts_a_qualified_package_in_a_mixed_ecosystem_project() {
    let project = NodeFixture::new();
    fs::write(
        project.repo.join("requirements.txt"),
        "fake-node-upgrade==1.0.0\n",
    )
    .unwrap();
    project.git(&project.repo, &["add", "requirements.txt"]);
    project.git(&project.repo, &["commit", "-qm", "mixed project"]);

    let output = project.run(&[
        "up",
        "node:fake-node-upgrade@2",
        "--offline",
        "--agent",
        "node agents/fix.cjs {task}",
        "--rounds",
        "1",
    ]);

    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("tests 1 → 1 · no findings"));
}

#[test]
fn up_reports_a_commit_failure_as_unverified_with_a_recovery_step() {
    let project = NodeFixture::new();
    let hook = project.repo.join(".git/hooks/pre-commit");
    fs::write(
        &hook,
        "#!/bin/sh\nprintf 'fixture commit rejected\\n' >&2\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();

    let output = project.run(&[
        "up",
        "fake-node-upgrade@2",
        "--offline",
        "--agent",
        "node agents/fix.cjs {task}",
        "--rounds",
        "1",
    ]);

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("? fake-node-upgrade@2"), "{stdout}");
    assert!(!stdout.contains("✓ fake-node-upgrade@2"), "{stdout}");
    assert!(stdout.contains("go --resume --rung"), "{stdout}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("fixture commit rejected"));
    assert!(
        fs::read_to_string(project.repo.join(".upgrade/reports/fake-node-upgrade@2.md"))
            .unwrap()
            .contains("failed:unverified")
    );
}

#[test]
fn up_refuses_a_dirty_checkout_with_a_clear_next_step() {
    let project = NodeFixture::new();
    fs::write(project.repo.join("app.js"), "uncommitted change\n").unwrap();

    let output = project.run(&["up", "fake-node-upgrade@2", "--offline"]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("working tree has uncommitted or untracked changes"));
    assert!(stderr.contains("commit or stash them"));
    assert!(!project.repo.join(".upgrade/reports").exists());
}

#[test]
fn up_without_an_installed_agent_evaluates_once_and_explains_how_to_continue() {
    let project = NodeFixture::new();

    let output = project.run_without_agents(&["up", "fake-node-upgrade@2", "--offline"]);

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("none found; each rung is evaluated once"),
        "{stdout}"
    );
    assert!(stdout.contains("✗ fake-node-upgrade@2"), "{stdout}");
    assert!(stdout.contains("pass --agent"), "{stdout}");
    assert_eq!(
        project.git(
            &project.repo,
            &[
                "log",
                "-1",
                "--format=%s",
                "upgrade-anything/fake-node-upgrade@2"
            ]
        ),
        "fixture"
    );
    let saved_run =
        fs::read_to_string(project.repo.join(".upgrade/runs/fake-node-upgrade@2.json")).unwrap();
    assert!(saved_run.contains("\"rounds_started\": 0"));
}

#[test]
fn npx_runs_up_from_an_offline_npm_pack_tarball() {
    let project = NodeFixture::new();
    let temporary = tempfile::tempdir().unwrap();
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("npm");
    let packed = Command::new("npm")
        .args(["pack", "--pack-destination"])
        .arg(temporary.path())
        .current_dir(package)
        .env("npm_config_offline", "true")
        .output()
        .unwrap();
    assert_success(&packed);
    let tarball = temporary.path().join("upgrade-anything-0.1.0.tgz");
    assert!(tarball.is_file());

    let output = run_npx_up(&project, &tarball, temporary.path());

    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("✓ fake-node-upgrade@2"), "{stdout}");
    assert!(
        project
            .repo
            .join(".upgrade/reports/fake-node-upgrade@2.md")
            .is_file()
    );
}

fn run_npx_up(project: &NodeFixture, tarball: &Path, temporary: &Path) -> Output {
    Command::new("npx")
        .args(["--yes", "--offline", "--package"])
        .arg(tarball)
        .args([
            "--",
            "upgrade-anything",
            "up",
            "fake-node-upgrade@2",
            "--repo",
        ])
        .arg(&project.repo)
        .args([
            "--offline",
            "--agent",
            "node agents/fix.cjs {task}",
            "--rounds",
            "1",
        ])
        .current_dir(&project.repo)
        .env("PATH", project.fixture_path())
        .env("npm_config_cache", temporary.join("npm-cache"))
        .env(
            "UPGRADE_ANYTHING_BINARY",
            env!("CARGO_BIN_EXE_upgrade-anything"),
        )
        .env("GIT_AUTHOR_NAME", "Upgrade Test")
        .env("GIT_AUTHOR_EMAIL", "upgrade-test@example.org")
        .env("GIT_COMMITTER_NAME", "Upgrade Test")
        .env("GIT_COMMITTER_EMAIL", "upgrade-test@example.org")
        .output()
        .unwrap()
}
