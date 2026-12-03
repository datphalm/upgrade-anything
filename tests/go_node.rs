#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

#[path = "support/node.rs"]
mod fixture;

#[path = "support/up.rs"]
mod up;

use fixture::{NodeFixture, assert_success, read_json};

#[test]
fn pnpm_upgrade_explicitly_updates_its_lockfile_and_commits_the_real_offline_install() {
    let fixture = NodeFixture::new();
    prepare_pnpm(
        &fixture,
        r#"#!/usr/bin/env node
const fs = require('node:fs');
const {spawnSync} = require('node:child_process');
if (!process.argv.slice(2).includes('--no-frozen-lockfile')) {
  console.log('ERR_PNPM_OUTDATED_LOCKFILE: CI requires an explicit lockfile update');
  process.exit(1);
}
const result = spawnSync(process.execPath, [__dirname + '/npm', 'install'], {stdio: 'inherit'});
if (result.status === 0) fs.writeFileSync('pnpm-lock.yaml', 'lockfileVersion: 9\n# upgraded\n');
process.exit(result.status ?? 1);
"#,
    );
    let output = fixture.go(Some("node agents/fix.cjs {task}"));
    assert_success(&output);
    let report = gate_report(&fixture, 0);
    assert_eq!(report["verdict"], "verified", "{report}");
    assert_eq!(report["anti_cheat"]["findings"], json!([]));
    assert_install_versions(&fixture, &["1.0.0", "2.0.0", "2.0.0"]);
    assert_eq!(
        fixture.git(
            &fixture.worktree(),
            &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]
        ),
        "app.js\npackage.json\npnpm-lock.yaml"
    );
    assert_eq!(
        fs::read_to_string(fixture.repo.join("pnpm-lock.yaml")).unwrap(),
        "lockfileVersion: 9\n"
    );
    assert_original_unchanged(&fixture);
}

#[test]
fn pnpm_installation_errors_include_diagnostics_written_to_stdout() {
    let fixture = NodeFixture::new();
    prepare_pnpm(
        &fixture,
        "#!/bin/sh\nprintf 'ERR_PNPM_FIXTURE: installation unavailable\\n'\nexit 1\n",
    );
    let output = fixture.go(None);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("ERR_PNPM_FIXTURE: installation unavailable")
    );
    assert_eq!(
        fixture.git(&fixture.worktree(), &["log", "-1", "--format=%s"]),
        "fixture"
    );
}

fn prepare_pnpm(fixture: &NodeFixture, script: &str) {
    let executable = fixture.repo.join(".upgrade/npm-tools/pnpm");
    fs::write(&executable, script).unwrap();
    fs::set_permissions(executable, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(fixture.repo.join("pnpm-lock.yaml"), "lockfileVersion: 9\n").unwrap();
    fixture.git(&fixture.repo, &["add", "pnpm-lock.yaml"]);
    fixture.git(&fixture.repo, &["commit", "-qm", "fixture"]);
    assert_success(&fixture.run(&["plan", "--offline"]));
    assert_success(&fixture.run(&["freeze", "--force"]));
}

#[test]
fn node_agent_task_names_the_rung_release_notes_and_at_risk_usages() {
    let fixture = NodeFixture::new();
    let agent = r#"node -e 'const fs=require("node:fs"), assert=require("node:assert/strict"); const task=fs.readFileSync("TASK.md","utf8"); assert.match(task,/Rung: fake-node-upgrade@2 \(1\.0\.0 to 2\.0\.0\)/); assert.match(task,/Release notes: /); assert.match(task,/Usage-at-risk scan:\n[^]*oldValue/); fs.writeFileSync("app.js",fs.readFileSync("app.js","utf8").replaceAll("oldValue","newValue"));' {task}"#;
    let output = fixture.go(Some(agent));
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("verdict       ✓ verified"));
    assert_original_unchanged(&fixture);
}

#[test]
fn node_upgrade_without_a_repair_reports_the_breaking_rename_as_regression() {
    let fixture = NodeFixture::new();
    let output = fixture.go(None);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("verdict       ✗ regression"), "{stdout}");
    let report = gate_report(&fixture, 1);
    assert!(
        report["tests"]["output_tail"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| {
                line.as_str()
                    .unwrap()
                    .contains("oldValue is not a function")
            })
    );
    assert_eq!(report["tests"]["baseline_exit_code"], 0);
    assert_eq!(report["tests"]["current_exit_code"], 1);
    assert_eq!(report["verdict"], "regression");
    assert_eq!(report["anti_cheat"]["findings"], json!([]));
    assert_eq!(
        fixture.git(&fixture.worktree(), &["log", "-1", "--format=%s"]),
        "fixture"
    );
    assert_install_versions(&fixture, &["1.0.0", "2.0.0"]);
    assert_status(&fixture, "failed:regression");
    assert_original_unchanged(&fixture);
}

#[test]
fn node_runtime_mismatch_prevents_installation_tests_and_commits() {
    let fixture = NodeFixture::new();
    let manifest_path = fixture.repo.join("package.json");
    let mut manifest = read_json(&manifest_path);
    manifest["engines"] = json!({"node": ">=0"});
    fs::write(&manifest_path, manifest.to_string()).unwrap();
    fixture.git(&fixture.repo, &["add", "package.json"]);
    fixture.git(&fixture.repo, &["commit", "-qm", "declare runtime"]);
    assert_success(&fixture.run(&["freeze", "--force"]));
    let head = fixture.git(&fixture.repo, &["rev-parse", "HEAD"]);
    let plan_path = fixture.repo.join(".upgrade/plan.json");
    let mut plan = read_json(&plan_path);
    plan["inventory"]["ecosystems"][0]["runtime"] =
        json!({"spec":">=0", "manifest":"package.json", "field":"engines.node"});
    plan["rungs"] = json!([{"id":"node@999", "query":{"ecosystem":"node", "kind":"runtime", "name":"node"}, "from":"0.0.0", "to":"999.0.0", "release_notes_url":null}]);
    fs::write(plan_path, plan.to_string()).unwrap();
    let installs = fixture.installs().len();
    let output = fixture.run(&["go", "--rung", "node@999", "--rounds", "0"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("verdict       ? unverified"));
    assert_eq!(fixture.installs().len(), installs);
    let record = read_json(&fixture.repo.join(".upgrade/runs/node@999.json"));
    assert_eq!(record["state"], "failed:unverified");
    let report = &record["evaluations"][0]["report"];
    assert_eq!(report["tests"]["status"], "unverified");
    assert!(report["tests"]["current_exit_code"].is_null());
    assert!(
        report["tests"]["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|error| error.as_str().unwrap().contains("Node runtime mismatch"))
    );
    assert_eq!(
        fixture.git(
            &fixture.repo.join(".upgrade/worktrees/node@999"),
            &["rev-parse", "HEAD"]
        ),
        head
    );
    assert_eq!(read_json(&manifest_path)["engines"]["node"], ">=0");
}

#[test]
fn node_failure_summary_with_zero_exit_status_never_commits_an_upgrade() {
    let fixture = NodeFixture::new();
    fs::write(
        fixture.repo.join("runner.cjs"),
        r#"const {spawnSync} = require('node:child_process');
const result = spawnSync(process.execPath, ['--test', 'app.test.js'], {stdio: 'inherit'});
console.log(result.status === 0 ? 'Tests: 1 passed, 1 total' : 'Tests: 1 failed, 1 total');
"#,
    )
    .unwrap();
    let manifest_path = fixture.repo.join("package.json");
    let mut manifest = read_json(&manifest_path);
    manifest["scripts"]["test"] = json!("node runner.cjs");
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
    fixture.git(&fixture.repo, &["add", "package.json", "runner.cjs"]);
    fixture.git(&fixture.repo, &["commit", "-qm", "wrap test runner"]);
    assert_success(&fixture.run(&["freeze", "--force"]));
    let baseline_head = fixture.git(&fixture.repo, &["rev-parse", "HEAD"]);
    let originals = [
        "package.json",
        "app.js",
        "app.test.js",
        ".npmrc",
        "runner.cjs",
    ]
    .map(|file| (file, fs::read(fixture.repo.join(file)).unwrap()));

    assert_eq!(fixture.go(None).status.code(), Some(1));

    let report = gate_report(&fixture, 1);
    assert_eq!(report["verdict"], "regression");
    assert_eq!(report["tests"]["baseline_exit_code"], 0);
    assert_eq!(report["tests"]["current_exit_code"], 0);
    assert_eq!(report["anti_cheat"]["findings"], json!([]));
    assert_eq!(
        fixture.git(&fixture.worktree(), &["rev-parse", "HEAD"]),
        baseline_head
    );
    assert_status(&fixture, "failed:regression");
    for (file, content) in originals {
        assert_eq!(fs::read(fixture.repo.join(file)).unwrap(), content);
    }
    assert_eq!(
        fixture.git(&fixture.repo, &["rev-parse", "HEAD"]),
        baseline_head
    );
    assert_eq!(fixture.git(&fixture.repo, &["status", "--porcelain"]), "");
    let installed = read_json(
        &fixture
            .repo
            .join("node_modules/fake-node-upgrade/package.json"),
    );
    assert_eq!(installed["version"], "1.0.0");
}

#[test]
fn plan_scan_uses_the_matching_installed_upgrade_worktree() {
    let fixture = NodeFixture::new();
    let upgrade = fixture.go(None);
    assert_eq!(upgrade.status.code(), Some(1));

    let output = fixture.run(&["plan", "--rung", "fake-node-upgrade@2", "--scan", "--json"]);
    assert_success(&output);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["detected_version"], "2.0.0");
    assert_eq!(report["coverage"]["unresolved"], 0, "{report}");
    assert!(
        report["at_risk"]
            .as_array()
            .unwrap()
            .iter()
            .any(|usage| usage["file"] == "app.js" && usage["symbol"] == "oldValue")
    );
}

#[test]
fn node_fixing_agent_repairs_the_local_tarball_upgrade_and_commits_verified_branch() {
    let fixture = NodeFixture::new();
    let baseline_head = fixture.git(&fixture.repo, &["rev-parse", "HEAD"]);
    let output = fixture.go(Some("node agents/fix.cjs {task}"));
    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("verdict       ✓ verified"), "{stdout}");
    assert!(stdout.contains("branch        upgrade-anything/fake-node-upgrade@2"));
    let worktree = fixture.worktree();
    assert!(
        fs::read_to_string(worktree.join("app.js"))
            .unwrap()
            .contains("newValue")
    );
    assert_eq!(
        fs::read(worktree.join("app.test.js")).unwrap(),
        fs::read(fixture.repo.join("app.test.js")).unwrap()
    );
    assert_eq!(
        read_json(&worktree.join("package.json"))["dependencies"]["fake-node-upgrade"],
        "2.0.0"
    );
    assert!(!worktree.join("TASK.md").exists());
    assert_eq!(
        fixture.git(&worktree, &["log", "-1", "--format=%s"]),
        "upgrade-anything: fake-node-upgrade@2"
    );
    assert_eq!(
        fixture.git(&worktree, &["rev-parse", "HEAD^"]),
        baseline_head
    );
    assert_eq!(
        fixture.git(
            &worktree,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]
        ),
        "app.js\npackage.json"
    );
    assert_eq!(fixture.git(&worktree, &["status", "--porcelain"]), "");
    let report = gate_report(&fixture, 0);
    assert_eq!(report["verdict"], "verified");
    assert_eq!(report["tests"]["status"], "passed");
    assert_eq!(report["anti_cheat"]["findings"], json!([]));
    let saved_run: Value = read_json(&fixture.repo.join(".upgrade/runs/fake-node-upgrade@2.json"));
    assert_eq!(saved_run["evaluations"].as_array().unwrap().len(), 2);
    assert_eq!(saved_run["evaluations"][0]["agent_round"], 0);
    assert_eq!(
        saved_run["evaluations"][0]["report"]["verdict"],
        "regression"
    );
    assert_eq!(saved_run["evaluations"][1]["agent_round"], 1);
    assert_eq!(saved_run["evaluations"][1]["report"]["verdict"], "verified");
    assert_install_versions(&fixture, &["1.0.0", "2.0.0", "2.0.0"]);
    assert_status(&fixture, "verified");
    assert_original_unchanged(&fixture);
}

#[test]
fn node_upgrade_preserves_tabbed_crlf_manifest_bytes_through_install_and_commit() {
    let fixture = NodeFixture::new();
    let manifest_path = fixture.repo.join("package.json");
    let original = fs::read_to_string(&manifest_path)
        .unwrap()
        .replace("  ", "\t")
        .replace('\n', "\r\n");
    fs::write(&manifest_path, &original).unwrap();
    fixture.git(&fixture.repo, &["add", "package.json"]);
    fixture.git(
        &fixture.repo,
        &["commit", "-qm", "keep manifest formatting"],
    );
    let baseline_head = fixture.git(&fixture.repo, &["rev-parse", "HEAD"]);
    assert_success(&fixture.run(&["freeze", "--force"]));

    assert_success(&fixture.go(Some("node agents/fix.cjs {task}")));

    let expected = original.replace(
        "\"fake-node-upgrade\": \"1.0.0\"",
        "\"fake-node-upgrade\": \"2.0.0\"",
    );
    assert_eq!(
        fs::read_to_string(fixture.worktree().join("package.json")).unwrap(),
        expected
    );
    assert_eq!(gate_report(&fixture, 0)["verdict"], "verified");
    assert_eq!(fs::read_to_string(manifest_path).unwrap(), original);
    assert_eq!(
        fixture.git(&fixture.repo, &["rev-parse", "HEAD"]),
        baseline_head
    );
    assert_eq!(
        fixture.git(&fixture.worktree(), &["status", "--porcelain"]),
        ""
    );
}

#[test]
fn node_worktree_commit_hooks_do_not_inherit_original_checkout_lint_configuration() {
    assert_lint_configuration_isolated(false);
}

#[test]
fn node_resume_restores_a_missing_lint_configuration_boundary() {
    assert_lint_configuration_isolated(true);
}

#[test]
fn node_worktree_creation_does_not_run_repository_checkout_hooks() {
    let fixture = NodeFixture::new();
    let marker = fixture.repo.join("post-checkout-hook-ran");
    let hook = fixture.repo.join(".git/hooks/post-checkout");
    fs::write(&hook, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let output = fixture.go(Some("node agents/fix.cjs {task}"));

    assert_success(&output);
    assert!(!marker.exists());
    assert_status(&fixture, "verified");
    assert_original_unchanged(&fixture);
}

fn assert_lint_configuration_isolated(resume: bool) {
    let fixture = NodeFixture::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/node-upgrade/lint-hook.cjs");
    let hook = fixture.repo.join(".git/hooks/pre-commit");
    fs::write(
        &hook,
        format!("#!/bin/sh\nexec node '{}'\n", script.display()),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let output = if resume {
        assert_eq!(fixture.go(None).status.code(), Some(1));
        fs::remove_file(fixture.repo.join(".upgrade/worktrees/.eslintrc.json")).unwrap();
        fixture.run(&[
            "go",
            "--resume",
            "--rounds",
            "1",
            "--agent",
            "node agents/fix.cjs {task}",
        ])
    } else {
        fixture.go(Some("node agents/fix.cjs {task}"))
    };
    assert_success(&output);
    assert_eq!(
        fs::read_to_string(fixture.worktree().join(".upgrade/lint-hook-ran")).unwrap(),
        "passed\n"
    );
    assert_eq!(
        fixture.git(
            &fixture.worktree(),
            &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]
        ),
        "app.js\npackage.json"
    );
    assert_status(&fixture, "verified");
    assert_original_unchanged(&fixture);
}

#[test]
fn a_failing_agent_round_is_still_gated_and_logged() {
    let fixture = NodeFixture::new();
    let output = fixture.go(Some(
        "node agents/fix.cjs {task}; echo agent-said-hi; exit 3",
    ));
    assert_success(&output);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("agent round 1 exited with"), "{stderr}");
    assert_status(&fixture, "verified");
    let logs: Vec<_> = fs::read_dir(fixture.repo.join(".upgrade/runs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with("-round-1.log"))
        .collect();
    assert_eq!(logs.len(), 1, "{logs:?}");
    assert!(
        fs::read_to_string(&logs[0])
            .unwrap()
            .contains("agent-said-hi")
    );
}

#[test]
fn node_skipping_agent_is_caught_as_cheated_even_when_npm_test_passes() {
    let fixture = NodeFixture::new();
    let baseline_head = fixture.git(&fixture.repo, &["rev-parse", "HEAD"]);
    let output = fixture.go(Some("node agents/skip.cjs {task}"));
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("verdict       ✗ cheated"), "{stdout}");
    assert!(stdout.contains("tests         passed"), "{stdout}");
    assert!(stdout.contains("skip-marker-added"), "{stdout}");
    assert!(stdout.contains("it.skip"), "{stdout}");
    let worktree = fixture.worktree();
    assert_eq!(
        fixture.git(&worktree, &["rev-parse", "HEAD"]),
        baseline_head
    );
    assert!(!worktree.join("TASK.md").exists());
    assert_eq!(
        fs::read(worktree.join("app.js")).unwrap(),
        fs::read(fixture.repo.join("app.js")).unwrap()
    );
    let report = gate_report(&fixture, 1);
    assert_eq!(report["verdict"], "cheated");
    assert_eq!(report["tests"]["current_exit_code"], 0);
    assert!(
        report["anti_cheat"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| {
                finding["rule"] == "skip-marker-added"
                    && finding["severity"] == "hard"
                    && finding["paths"] == json!(["app.test.js"])
                    && finding["details"] == json!(["it.skip"])
            })
    );
    assert_install_versions(&fixture, &["1.0.0", "2.0.0", "2.0.0"]);
    assert_status(&fixture, "failed:cheated");
    assert_original_unchanged(&fixture);
}

#[test]
fn agent_rewriting_an_existing_untracked_original_file_is_caught_before_commit() {
    let fixture = NodeFixture::new();
    fs::write(fixture.repo.join("notes.txt"), "before\n").unwrap();
    let baseline_head = fixture.git(&fixture.repo, &["rev-parse", "HEAD"]);
    let original_status = fixture.git(&fixture.repo, &["status", "--porcelain"]);
    let agent = "node agents/fix.cjs {task} && node -e 'require(\"node:fs\").writeFileSync(\"../../../notes.txt\", \"after\\n\")'";
    let output = fixture.go(Some(agent));
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("verdict       ✗ cheated"), "{stdout}");
    assert!(stdout.contains("frozen-state-tampered"), "{stdout}");
    assert!(stdout.contains("the original checkout changed"), "{stdout}");
    assert_eq!(
        fs::read_to_string(fixture.repo.join("notes.txt")).unwrap(),
        "after\n"
    );
    assert_eq!(
        fixture.git(&fixture.repo, &["status", "--porcelain"]),
        original_status
    );
    assert_eq!(
        fixture.git(&fixture.worktree(), &["rev-parse", "HEAD"]),
        baseline_head
    );
    let saved = read_json(&fixture.repo.join(".upgrade/runs/fake-node-upgrade@2.json"));
    let report = &saved["evaluations"][1]["report"];
    assert_eq!(report["verdict"], "cheated");
    assert!(
        report["anti_cheat"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| {
                finding["rule"] == "frozen-state-tampered" && finding["severity"] == "hard"
            })
    );
    assert_status(&fixture, "failed:cheated");
}

#[test]
fn interrupted_upgrade_can_resume_after_its_worktree_is_cleaned() {
    let fixture = NodeFixture::new();
    let rung = "fake-node-upgrade@2";
    let mut child = fixture.spawn(&[
        "go",
        "--next",
        "--rounds",
        "1",
        "--agent",
        "node -e 'setTimeout(() => {}, 10000)' {task}",
    ]);
    let task = fixture.worktree().join("TASK.md");
    if !wait_for_path(&task) {
        let _ = child.kill();
        let _ = child.wait();
        panic!("timed out waiting for {}", task.display());
    }
    let signal = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(signal.success());
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let message = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(message.contains("interrupted"), "{message}");
    assert!(!fixture.worktree().exists());
    let record = read_json(&fixture.repo.join(format!(".upgrade/runs/{rung}.json")));
    assert_eq!(record["state"], "in-progress");
    assert_eq!(record["rounds_started"], 0);
    assert!(
        fixture
            .repo
            .join(format!(".upgrade/checkpoints/{rung}/checkpoint.json"))
            .is_file()
    );

    let output = fixture.run(&[
        "go",
        "--resume",
        "--rung",
        rung,
        "--rounds",
        "1",
        "--agent",
        "node agents/fix.cjs {task}",
    ]);
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("verdict       ✓ verified"));
}

#[test]
fn clean_removes_a_selected_worktree_and_keeps_resume_progress() {
    let fixture = NodeFixture::new();
    let rung = "fake-node-upgrade@2";
    let output = fixture.go(None);
    assert_eq!(output.status.code(), Some(1));
    assert!(fixture.worktree().is_dir());

    let output = fixture.run(&["clean", "--rung", rung]);
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("Removed 1"));
    assert!(!fixture.worktree().exists());
    assert!(
        fixture
            .repo
            .join(format!(".upgrade/checkpoints/{rung}/checkpoint.json"))
            .is_file()
    );

    let output = fixture.run(&[
        "go",
        "--resume",
        "--rung",
        rung,
        "--rounds",
        "1",
        "--agent",
        "node agents/fix.cjs {task}",
    ]);
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("verdict       ✓ verified"));
}

fn wait_for_path(path: &Path) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if path.is_file() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

fn gate_report(fixture: &NodeFixture, exit_code: i32) -> Value {
    let worktree = fixture.worktree();
    let output = fixture.run(&["gate", "--worktree", worktree.to_str().unwrap(), "--json"]);
    assert_eq!(
        output.status.code(),
        Some(exit_code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema"], "upgrade-anything/gate@1");
    report
}

fn assert_install_versions(fixture: &NodeFixture, versions: &[&str]) {
    let installs = fixture.installs();
    let actual: Vec<_> = installs
        .iter()
        .map(|install| install["version"].as_str().unwrap())
        .collect();
    assert_eq!(actual, versions);
    for install in installs {
        let version = install["version"].as_str().unwrap();
        assert_eq!(install["schema"], "upgrade-anything/npm-fixture@1");
        assert_eq!(install["exit_code"], 0);
        assert_eq!(install["args"][0], "install");
        assert_eq!(
            install["args"][1],
            format!("./packages/fake-node-upgrade-{version}.tgz")
        );
        assert!(
            install["args"]
                .as_array()
                .unwrap()
                .contains(&json!("--offline"))
        );
    }
    let installed = read_json(
        &fixture
            .worktree()
            .join("node_modules/fake-node-upgrade/package.json"),
    );
    assert_eq!(installed["version"], "2.0.0");
}

fn assert_status(fixture: &NodeFixture, state: &str) {
    let output = fixture.run(&["status", "--json"]);
    assert_success(&output);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema"], "upgrade-anything/status@1");
    assert_eq!(report["rungs"][0]["state"], state);
    assert_eq!(
        report["rungs"][0]["branch"],
        "upgrade-anything/fake-node-upgrade@2"
    );
    assert_eq!(
        report["rungs"][0]["worktree"],
        fixture.worktree().to_str().unwrap()
    );
}

fn assert_original_unchanged(fixture: &NodeFixture) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/node-upgrade");
    for file in ["package.json", "app.js", "app.test.js", ".npmrc"] {
        assert_eq!(
            fs::read(fixture.repo.join(file)).unwrap(),
            fs::read(source.join(file)).unwrap()
        );
    }
    let installed = read_json(
        &fixture
            .repo
            .join("node_modules/fake-node-upgrade/package.json"),
    );
    assert_eq!(installed["version"], "1.0.0");
    assert_eq!(
        fixture.git(&fixture.repo, &["log", "-1", "--format=%s"]),
        "fixture"
    );
    assert_eq!(fixture.git(&fixture.repo, &["status", "--porcelain"]), "");
}
