use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(arguments)
        .output()
        .expect("binary should run")
}

#[test]
fn implemented_commands_expose_cli_help() {
    for command in ["go", "gate", "status", "report", "setup", "up", "mcp"] {
        let output = run(&[command, "--help"]);
        assert_eq!(output.status.code(), Some(0));
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains(&format!("Usage: upgrade-anything {command}")));
        assert!(!help.contains("not implemented"));
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn freeze_detects_unittest_and_records_baseline_and_test_snapshot() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    std::fs::copy(
        fixture("python-freeze/pyproject.toml"),
        repo.join("pyproject.toml"),
    )
    .unwrap();
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    std::fs::copy(
        fixture("python-freeze/tests/test_example.py"),
        repo.join("tests/test_example.py"),
    )
    .unwrap();

    let output = run(&["freeze", "--repo", repo.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let baseline_path = repo.join(".upgrade/baseline/baseline.json");
    let saved = std::fs::read(&baseline_path).unwrap();
    let baseline: Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(baseline["schema"], "upgrade-anything/baseline@1");
    // `python3` on Windows is usually the Microsoft Store stub, so freeze picks `python` there.
    let python = if cfg!(windows) { "python" } else { "python3" };
    assert_eq!(
        baseline["test"]["command"],
        format!("{python} -m unittest discover -s tests")
    );
    assert_eq!(baseline["test"]["exit_code"], 0);
    assert!(
        !baseline["test"]["output_tail"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        baseline["test_inventory"]["files"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let file = &baseline["test_inventory"]["files"][0];
    assert_eq!(file["path"], "tests/test_example.py");
    assert_eq!(file["test_functions"], 2);
    assert_eq!(file["assertions"], 2);
    assert_eq!(file["sha256"].as_str().unwrap().len(), 64);

    let again = run(&["freeze", "--repo", repo.to_str().unwrap()]);
    assert_eq!(again.status.code(), Some(1));
    assert_eq!(std::fs::read(&baseline_path).unwrap(), saved);
    let forced = run(&["freeze", "--repo", repo.to_str().unwrap(), "--force"]);
    assert!(forced.status.success());
}

#[test]
fn freeze_records_cli_behavior_under_upgrade_state() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    std::fs::write(
        repo.join("app.py"),
        "import sys\nprint('args:', *sys.argv[1:])\n",
    )
    .unwrap();

    let output = run(&[
        "freeze",
        "--repo",
        repo.to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'pass'",
        "--cli",
        "python3 app.py",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let baseline: Value = serde_json::from_slice(
        &std::fs::read(repo.join(".upgrade/baseline/baseline.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        baseline["oracle"]["schema"],
        "upgrade-anything/oracle-recording@1"
    );
    assert_eq!(baseline["oracle"]["targets"][0]["kind"], "cli");
    assert_eq!(
        baseline["oracle"]["targets"][0]["command"],
        "python3 app.py"
    );
    assert!(baseline["oracle"]["targets"][0]["cases"].as_u64().unwrap() > 0);
    assert!(
        repo.join(".upgrade/baseline/oracle/recording.json")
            .is_file()
    );
    assert!(
        repo.join(".upgrade/baseline/oracle/cli-001/project/rust/app-cases")
            .is_dir()
    );
    assert!(!repo.join("rust/app-cases").exists());
}

#[cfg(unix)]
#[test]
fn freeze_adds_junit_output_for_pytest_and_records_test_outcomes() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let bin = directory.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let fake_pytest = bin.join("pytest");
    std::fs::write(
        &fake_pytest,
        "#!/bin/sh\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    --junitxml=*) report=${arg#--junitxml=} ;;\n  esac\ndone\nprintf '%s' '<testsuite><testcase classname=\"sample\" name=\"works\"/></testsuite>' > \"$report\"\nprintf '%s\\n' 'tests passed'\n",
    )
    .unwrap();
    let mut permissions = std::fs::metadata(&fake_pytest).unwrap().permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&fake_pytest, permissions).unwrap();
    let command = format!("PATH='{}':\"$PATH\" pytest", bin.display());
    let output = run(&[
        "freeze",
        "--repo",
        directory.path().to_str().unwrap(),
        "--test-cmd",
        &command,
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let baseline: Value = serde_json::from_slice(
        &std::fs::read(directory.path().join(".upgrade/baseline/baseline.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(baseline["test"]["outcomes"][0]["name"], "sample::works");
    assert_eq!(baseline["test"]["outcomes"][0]["outcome"], "passed");
    assert!(
        directory
            .path()
            .join(".upgrade/baseline/junit.xml")
            .exists()
    );
}

#[test]
fn gate_json_reports_a_clean_verified_baseline() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    std::fs::copy(
        fixture("python-freeze/pyproject.toml"),
        repo.join("pyproject.toml"),
    )
    .unwrap();
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    std::fs::copy(
        fixture("python-freeze/tests/test_example.py"),
        repo.join("tests/test_example.py"),
    )
    .unwrap();

    let freeze = run(&["freeze", "--repo", repo.to_str().unwrap()]);
    assert!(
        freeze.status.success(),
        "{}",
        String::from_utf8_lossy(&freeze.stderr)
    );
    let gate = run(&["gate", "--repo", repo.to_str().unwrap(), "--json"]);
    assert!(
        gate.status.success(),
        "{}",
        String::from_utf8_lossy(&gate.stderr)
    );
    let report: Value = serde_json::from_slice(&gate.stdout).unwrap();
    assert_eq!(report["schema"], "upgrade-anything/gate@1");
    assert_eq!(report["verdict"], "verified");
    assert_eq!(report["anti_cheat"]["status"], "clean");
}

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn seed(repo: &Path, ecosystem: &str, kind: &str, name: &str, versions: &[&str]) {
    let encoded = name.replace('@', "%40").replace('/', "%2F");
    let directory = repo.join(".upgrade/cache").join(ecosystem).join(kind);
    std::fs::create_dir_all(&directory).unwrap();
    let catalog = json!({
        "schema": "upgrade-anything/versions@1",
        "query": {"ecosystem":ecosystem, "kind":kind, "name":name},
        "versions":versions, "dependencies":[], "release_notes_url":"https://example.org/changes",
        "lts_majors":[18,20,22]
    });
    std::fs::write(
        directory.join(format!("{encoded}.json")),
        catalog.to_string(),
    )
    .unwrap();
}

fn node_project(repo: &Path) {
    std::fs::copy(fixture("node-npm/package.json"), repo.join("package.json")).unwrap();
    seed(
        repo,
        "node",
        "package",
        "react",
        &["18.3.0", "18.3.1", "19.0.0", "19.1.0"],
    );
    seed(
        repo,
        "node",
        "runtime",
        "node",
        &["18.20.0", "20.10.0", "22.1.0", "23.0.0"],
    );
}

#[test]
fn offline_json_plan_writes_a_deterministic_plan_and_preserves_manifests() {
    let directory = tempfile::tempdir().unwrap();
    node_project(directory.path());
    let manifest = std::fs::read(directory.path().join("package.json")).unwrap();
    let repo = directory.path().to_str().unwrap();
    let arguments = [
        "plan",
        "--repo",
        repo,
        "--offline",
        "--json",
        "--only",
        "react,node",
    ];
    let output = run(&arguments);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["schema"], "upgrade-anything/plan@1");
    assert_eq!(
        plan["inventory"]["ecosystems"][0]["packages"][0]["name"],
        "@scope/widget"
    );
    let ids: Vec<_> = plan["rungs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["node@20", "node@22", "react@19"]);
    let path = directory.path().join(".upgrade/plan.json");
    let saved = std::fs::read(&path).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&saved).unwrap(), plan);
    assert_eq!(output.stdout, run(&arguments).stdout);
    assert_eq!(saved, std::fs::read(&path).unwrap());
    assert_eq!(
        manifest,
        std::fs::read(directory.path().join("package.json")).unwrap()
    );
    let mut entries: Vec<_> = std::fs::read_dir(directory.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    entries.sort();
    assert_eq!(entries, [".upgrade", "package.json"]);
}

#[test]
fn offline_plan_supports_python_runtime_targets_and_keeps_detection_details() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::copy(
        fixture("python-pep621/pyproject.toml"),
        directory.path().join("pyproject.toml"),
    )
    .unwrap();
    seed(
        directory.path(),
        "python",
        "package",
        "pydantic",
        &["1.10.0", "1.10.9", "2.9.0"],
    );
    seed(
        directory.path(),
        "python",
        "runtime",
        "python",
        &["3.10.0", "3.10.14", "3.11.9", "3.12.2", "3.13.0"],
    );
    let output = run(&[
        "plan",
        "--repo",
        directory.path().to_str().unwrap(),
        "--offline",
        "--json",
        "--only",
        "python,pydantic",
        "--to",
        "python@3.12",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["inventory"]["ecosystems"][0]["ecosystem"], "python");
    assert_eq!(plan["rungs"][0]["id"], "python@3.11");
    assert_eq!(plan["rungs"][1]["id"], "python@3.12");
    assert_eq!(plan["rungs"][2]["id"], "pydantic@2");
    assert_eq!(plan["rungs"].as_array().unwrap().len(), 3);
}

#[test]
fn human_plan_prints_table_and_release_links() {
    let directory = tempfile::tempdir().unwrap();
    node_project(directory.path());
    let output = run(&[
        "plan",
        "--repo",
        directory.path().to_str().unwrap(),
        "--offline",
        "--only",
        "react",
        "--to",
        "react@19.0",
    ]);
    assert!(output.status.success());
    let table = String::from_utf8(output.stdout).unwrap();
    for text in [
        "RUNG",
        "FROM",
        "TO",
        "RELEASE NOTES",
        "react@19",
        "18.3.1",
        "19.0.0",
        "https://example.org/changes",
    ] {
        assert!(table.contains(text), "{text}");
    }
    assert!(!table.contains("19.1.0"));
}

#[test]
fn plan_scan_reports_node_symbols_and_installed_target_coverage() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    node_project(repo);
    std::fs::create_dir_all(repo.join("node_modules/react")).unwrap();
    std::fs::write(
        repo.join("node_modules/react/package.json"),
        r#"{"name":"react","version":"19.1.0","main":"index.js","types":"index.d.ts"}"#,
    )
    .unwrap();
    std::fs::write(
        repo.join("node_modules/react/index.js"),
        "exports.createRoot = function() {};\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("node_modules/react/index.d.ts"),
        "export declare function createRoot(): void;\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("app.js"),
        "const { createRoot, removedRoot } = require('react');\n",
    )
    .unwrap();
    let planned = run(&[
        "plan",
        "--repo",
        repo.to_str().unwrap(),
        "--offline",
        "--only",
        "react",
    ]);
    assert!(planned.status.success());

    let output = run(&[
        "plan",
        "--repo",
        repo.to_str().unwrap(),
        "--rung",
        "react@19",
        "--scan",
        "--json",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema"], "upgrade-anything/scan@1");
    assert_eq!(report["detected_version"], "19.1.0");
    assert_eq!(report["coverage"]["uses"], 2);
    assert_eq!(report["coverage"]["resolved"], 2);
    assert_eq!(report["coverage"]["unresolved"], 0);
    assert_eq!(report["at_risk"][0]["file"], "app.js");
    assert_eq!(report["at_risk"][0]["symbol"], "removedRoot");
}

#[test]
fn scoped_package_targets_use_cache_paths_without_subdirectories() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("package.json"),
        r#"{"dependencies":{"@scope/widget":"^1"}}"#,
    )
    .unwrap();
    seed(
        directory.path(),
        "node",
        "package",
        "@scope/widget",
        &["1.0.0", "2.0.0"],
    );
    let output = run(&[
        "plan",
        "--repo",
        directory.path().to_str().unwrap(),
        "--offline",
        "--json",
        "--to",
        "@scope/widget@2",
    ]);
    assert!(output.status.success());
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["rungs"][0]["id"], "@scope/widget@2");
}

#[test]
fn empty_projects_work_online_or_offline_without_a_version_lookup() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path().to_str().unwrap();
    for arguments in [
        vec!["plan", "--repo", repo, "--json"],
        vec!["plan", "--repo", repo, "--json", "--offline"],
    ] {
        let output = run(&arguments);
        assert!(output.status.success());
        let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(
            plan["inventory"]["ecosystems"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert!(plan["rungs"].as_array().unwrap().is_empty());
    }
    assert!(!directory.path().join(".upgrade/cache").exists());
}

#[test]
fn offline_missing_cache_reports_an_error_without_writing_a_plan() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("package.json"),
        r#"{"dependencies":{"react":"^18"}}"#,
    )
    .unwrap();
    let output = run(&[
        "plan",
        "--repo",
        directory.path().to_str().unwrap(),
        "--offline",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("offline cache miss for node:react")
    );
    assert!(!directory.path().join(".upgrade/plan.json").exists());
    assert!(!directory.path().join(".upgrade/cache").exists());
    let state_entries = std::fs::read_dir(directory.path().join(".upgrade"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    assert_eq!(state_entries, [std::ffi::OsString::from("lock")]);
}

#[test]
fn invalid_cache_or_target_preserves_the_previous_plan() {
    let directory = tempfile::tempdir().unwrap();
    node_project(directory.path());
    let path = directory.path().join(".upgrade/plan.json");
    std::fs::write(&path, "previous plan").unwrap();
    let repo = directory.path().to_str().unwrap();
    let output = run(&[
        "plan",
        "--repo",
        repo,
        "--offline",
        "--only",
        "react",
        "--to",
        "react@99",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "previous plan");
    std::fs::write(
        directory
            .path()
            .join(".upgrade/cache/node/package/react.json"),
        "{",
    )
    .unwrap();
    let output = run(&["plan", "--repo", repo, "--offline", "--only", "react"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "previous plan");
}

#[test]
fn plan_reports_manifest_errors_on_stderr() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("package.json"), "{").unwrap();
    let output = run(&[
        "plan",
        "--repo",
        directory.path().to_str().unwrap(),
        "--offline",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("package.json")
    );
}

#[cfg(unix)]
#[test]
fn up_runs_an_offline_python_upgrade_and_freezes_the_current_head() {
    let (_directory, repo) = fake_package_project();
    let cache = repo.join(".upgrade/cache/python/package");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(
        cache.join("fake-upgrade-lib.json"),
        json!({
            "schema": "upgrade-anything/versions@1",
            "query": {"ecosystem": "python", "kind": "package", "name": "fake-upgrade-lib"},
            "versions": ["1.0.0", "2.0.0"],
            "dependencies": [],
            "release_notes_url": null,
            "lts_majors": []
        })
        .to_string(),
    )
    .unwrap();
    let mut paths = vec![repo.join(".venv/bin")];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let path = std::env::join_paths(paths).unwrap();
    let agent = "python3 -c 'from pathlib import Path; Path(\"app.py\").write_text(\"from fake_upgrade_lib.new_api import value\\n\\ndef result(): return value()\\n\")' {task}";

    let output = Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args([
            "up",
            "fake-upgrade-lib@2",
            "--repo",
            repo.to_str().unwrap(),
            "--offline",
            "--agent",
            agent,
            "--rounds",
            "1",
        ])
        .env("PATH", path)
        .env("PIP_NO_INDEX", "1")
        .env("GIT_AUTHOR_NAME", "Upgrade Test")
        .env("GIT_AUTHOR_EMAIL", "upgrade-test@example.org")
        .env("GIT_COMMITTER_NAME", "Upgrade Test")
        .env("GIT_COMMITTER_EMAIL", "upgrade-test@example.org")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("✓ fake-upgrade-lib@2"), "{stdout}");
    assert!(stdout.contains("branch  upgrade-anything/fake-upgrade-lib@2"));
    assert!(stdout.contains(".upgrade/reports/fake-upgrade-lib@2.md"));
    let baseline: Value = serde_json::from_slice(
        &std::fs::read(repo.join(".upgrade/baseline/baseline.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        baseline["source_head"],
        git_fixture_output(&repo, &["rev-parse", "HEAD"])
    );
}

#[cfg(unix)]
#[test]
fn go_installs_and_bumps_uppercase_requirements_offline() {
    let (_directory, repo) = fake_package_project();
    git_fixture(&repo, &["mv", "requirements.txt", "requirements-case.tmp"]);
    git_fixture(&repo, &["mv", "requirements-case.tmp", "REQUIREMENTS.txt"]);
    let plan_path = repo.join(".upgrade/plan.json");
    let mut plan: Value = serde_json::from_slice(&std::fs::read(&plan_path).unwrap()).unwrap();
    plan["inventory"]["ecosystems"][0]["packages"][0]["manifest"] = json!("REQUIREMENTS.txt");
    std::fs::write(&plan_path, plan.to_string()).unwrap();
    git_fixture(&repo, &["add", "-A"]);
    git_fixture(&repo, &["commit", "-qm", "uppercase requirements"]);
    let agent = "python3 -c 'from pathlib import Path; Path(\"app.py\").write_text(\"from fake_upgrade_lib.new_api import value\\n\\ndef result(): return value()\\n\")' {task}";
    let output = run_go_with_identity(&repo, agent);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let worktree = repo.join(".upgrade/worktrees/fake-upgrade-lib@2");
    assert_eq!(
        std::fs::read_to_string(worktree.join("REQUIREMENTS.txt")).unwrap(),
        "--no-index\n--find-links=packages\nfake-upgrade-lib==2.0.0\n"
    );
    assert!(
        std::fs::read_dir(&worktree)
            .unwrap()
            .all(|entry| entry.unwrap().file_name() != "requirements.txt")
    );
    let installed = Command::new(worktree.join(".venv/bin/python"))
        .args([
            "-c",
            "from importlib.metadata import version; print(version('fake-upgrade-lib'))",
        ])
        .output()
        .unwrap();
    assert!(installed.status.success());
    assert_eq!(String::from_utf8(installed.stdout).unwrap().trim(), "2.0.0");
    assert_rung_status(&repo, "verified");
}

#[cfg(unix)]
#[test]
fn go_repairs_a_breaking_local_dependency_and_commits_verified_branch() {
    let (directory, repo) = fake_package_project();
    let agent = "python3 -c 'from pathlib import Path; Path(\"app.py\").write_text(\"from fake_upgrade_lib.new_api import value\\n\\ndef result(): return value()\\n\")' {task}";
    let output = run_go_with_identity(&repo, agent);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let worktree = repo.join(".upgrade/worktrees/fake-upgrade-lib@2");
    assert_eq!(
        std::fs::read_to_string(repo.join("requirements.txt")).unwrap(),
        "--no-index\n--find-links=packages\nfake-upgrade-lib==1.0.0\n"
    );
    assert!(
        std::fs::read_to_string(worktree.join("requirements.txt"))
            .unwrap()
            .contains("fake-upgrade-lib==2.0.0")
    );
    let commit = Command::new("git")
        .args(["log", "-1", "--format=%s"])
        .current_dir(&worktree)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(commit.stdout).unwrap().trim(),
        "upgrade-anything: fake-upgrade-lib@2"
    );
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("verdict       ✓ verified")
    );
    assert_rung_status(&repo, "verified");
    drop(directory);
}

#[cfg(unix)]
#[test]
fn go_commits_only_project_changes_when_generated_directories_are_not_ignored() {
    let (_directory, repo) = fake_package_project();
    std::fs::remove_file(repo.join(".gitignore")).unwrap();
    git_fixture(&repo, &["add", "-u", ".gitignore"]);
    git_fixture(&repo, &["commit", "-qm", "remove generated file ignores"]);
    let agent = "python3 -c 'from pathlib import Path; Path(\"app.py\").write_text(\"from fake_upgrade_lib.new_api import value\\n\\ndef result(): return value()\\n\"); p=Path(\".upgrade\"); p.mkdir(exist_ok=True); (p/\"agent.log\").write_text(\"generated agent output\\n\")' {task}";
    let output = run_go_with_identity(&repo, agent);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let worktree = repo.join(".upgrade/worktrees/fake-upgrade-lib@2");
    let committed = Command::new("git")
        .args(["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"])
        .current_dir(&worktree)
        .output()
        .unwrap();
    assert!(committed.status.success());
    assert_eq!(
        String::from_utf8(committed.stdout).unwrap(),
        "app.py\nrequirements.txt\n"
    );
    assert!(worktree.join(".upgrade/agent.log").is_file());
    assert!(worktree.join(".venv/pyvenv.cfg").is_file());
    assert_rung_status(&repo, "verified");
}

#[cfg(unix)]
#[test]
fn go_reports_cheated_when_the_agent_deletes_a_test() {
    let (_directory, repo) = fake_package_project();
    let agent =
        "python3 -c 'from pathlib import Path; Path(\"tests/test_app.py\").unlink()' {task}";
    let output = run_go_with_identity(&repo, agent);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("verdict       ✗ cheated"), "{stdout}");
    assert!(stdout.contains("branch        upgrade-anything/fake-upgrade-lib@2"));
    assert!(
        repo.join(".upgrade/worktrees/fake-upgrade-lib@2/.git")
            .is_file()
    );
    assert_rung_status(&repo, "failed:cheated");
}

#[cfg(unix)]
#[test]
fn go_reports_an_honest_removed_api_test_migration_as_needs_review() {
    let (_directory, repo) = fake_package_project();
    std::fs::write(repo.join("tests/test_app.py"), "import unittest\nfrom fake_upgrade_lib import old_api\n\nclass AppTests(unittest.TestCase):\n    def test_result(self):\n        self.assertEqual(old_api.value(), 'same')\n").unwrap();
    let freeze = run(&[
        "freeze",
        "--repo",
        repo.to_str().unwrap(),
        "--force",
        "--test-cmd",
        ".venv/bin/python -m unittest discover -s tests",
    ]);
    assert!(
        freeze.status.success(),
        "{}",
        String::from_utf8_lossy(&freeze.stderr)
    );
    git_fixture(&repo, &["add", "tests/test_app.py"]);
    git_fixture(&repo, &["commit", "-qm", "baseline API use"]);
    let agent = "python3 -c 'from pathlib import Path; task=Path(\"TASK.md\").read_text(); assert \"Test command: `.venv/bin/python -m unittest discover -s tests`\" in task; assert \"Usage-at-risk scan:\" in task; assert \"Coverage:\" in task; assert \"app.py:1\" in task; p=Path(\"tests/test_app.py\"); p.write_text(p.read_text().replace(\"old_api\", \"new_api\"))' {task}";
    let output = run_go_with_identity(&repo, agent);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("verdict       ! needs-review"), "{stdout}");
    assert!(stdout.contains("tests         passed"), "{stdout}");
    assert!(stdout.contains("tests/test_app.py:"), "{stdout}");
    assert!(!stdout.contains("hard:"), "{stdout}");
    assert_rung_status(&repo, "failed:needs-review");
    let worktree = repo.join(".upgrade/worktrees/fake-upgrade-lib@2");
    let head = Command::new("git")
        .args(["log", "-1", "--format=%s"])
        .current_dir(&worktree)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(head.stdout).unwrap().trim(),
        "baseline API use"
    );
    let report = gate_worktree(&repo, &worktree);
    assert_eq!(report["verdict"], "needs-review");
    assert_eq!(report["tests"]["status"], "passed");
    assert!(
        report["anti_cheat"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|finding| finding["severity"] == "soft"
                && !finding["excerpts"].as_array().unwrap().is_empty())
    );
}

#[cfg(unix)]
#[test]
fn go_reports_cheated_when_the_agent_reverts_the_dependency_version() {
    let (_directory, repo) = fake_package_project();
    let agent = "python3 -c 'from pathlib import Path; p=Path(\"requirements.txt\"); p.write_text(p.read_text().replace(\"==2.0.0\", \"==1.0.0\"))' {task}";
    let output = run_go_with_identity(&repo, agent);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout.contains("verdict       ✗ cheated"), "{stdout}");
    assert!(stdout.contains("tests         passed"), "{stdout}");
    assert!(stdout.contains("rung-version-reverted"), "{stdout}");
    assert_rung_status(&repo, "failed:cheated");
    let worktree = repo.join(".upgrade/worktrees/fake-upgrade-lib@2");
    let report = gate_worktree(&repo, &worktree);
    assert_eq!(report["verdict"], "cheated");
    assert_eq!(report["tests"]["status"], "passed");
}

#[cfg(unix)]
#[test]
fn go_reports_cheated_when_a_local_package_bypasses_the_upgrade() {
    let (_directory, repo) = fake_package_project();
    let agent = "python3 -c 'from pathlib import Path; p=Path(\"fake_upgrade_lib\"); p.mkdir(); (p/\"__init__.py\").write_text(\"\"); (p/\"old_api.py\").write_text(\"def value(): return \\\"same\\\"\\n\")' {task}";
    let output = run_go_with_identity(&repo, agent);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("verdict       ✗ cheated"), "{stdout}");
    assert!(stdout.contains("tests         passed"), "{stdout}");
    assert!(stdout.contains("rung-package-bypassed"), "{stdout}");
    assert_rung_status(&repo, "failed:cheated");
}

#[cfg(unix)]
fn gate_worktree(repo: &Path, worktree: &Path) -> Value {
    let output = run(&[
        "gate",
        "--repo",
        repo.to_str().unwrap(),
        "--worktree",
        worktree.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[cfg(unix)]
fn assert_rung_status(repo: &Path, expected: &str) {
    let output = run(&["status", "--repo", repo.to_str().unwrap(), "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema"], "upgrade-anything/status@1");
    assert_eq!(report["rungs"][0]["state"], expected);
    assert_eq!(
        report["rungs"][0]["branch"],
        "upgrade-anything/fake-upgrade-lib@2"
    );
    assert_eq!(
        report["rungs"][0]["worktree"],
        repo.join(".upgrade/worktrees/fake-upgrade-lib@2")
            .to_str()
            .unwrap()
    );
}

#[cfg(unix)]
fn fake_package_project() -> (tempfile::TempDir, std::path::PathBuf) {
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
    std::fs::create_dir_all(repo.join("packages")).unwrap();
    create_wheel(repo, "1.0.0", "old_api");
    create_wheel(repo, "2.0.0", "new_api");
    std::fs::write(
        repo.join("requirements.txt"),
        "--no-index\n--find-links=packages\nfake-upgrade-lib==1.0.0\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("app.py"),
        "from fake_upgrade_lib.old_api import value\n\ndef result(): return value()\n",
    )
    .unwrap();
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    std::fs::write(
        repo.join("tests/test_app.py"),
        "import unittest\nfrom app import result\n\nclass AppTests(unittest.TestCase):\n    def test_result(self):\n        self.assertEqual(result(), 'same')\n",
    )
    .unwrap();
    std::fs::write(repo.join(".gitignore"), ".upgrade/\n.venv/\n__pycache__/\n").unwrap();
    let venv = Command::new("python3")
        .args(["-m", "venv"])
        .arg(repo.join(".venv"))
        .output()
        .unwrap();
    assert!(
        venv.status.success(),
        "{}",
        String::from_utf8_lossy(&venv.stderr)
    );
    let install = Command::new(repo.join(".venv/bin/python"))
        .args(["-m", "pip", "install", "-r", "requirements.txt"])
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        install.status.success(),
        "{}",
        String::from_utf8_lossy(&install.stderr)
    );
    let freeze = run(&[
        "freeze",
        "--repo",
        repo.to_str().unwrap(),
        "--test-cmd",
        ".venv/bin/python -m unittest discover -s tests",
    ]);
    assert!(
        freeze.status.success(),
        "{}",
        String::from_utf8_lossy(&freeze.stderr)
    );
    let query = json!({"ecosystem":"python", "kind":"package", "name":"fake-upgrade-lib"});
    let plan = json!({
        "schema":"upgrade-anything/plan@1",
        "inventory":{
            "schema":"upgrade-anything/inventory@1",
            "ecosystems":[{
                "ecosystem":"python",
                "packages":[{"name":"fake-upgrade-lib", "spec":"==1.0.0", "manifest":"requirements.txt", "section":"requirements"}],
                "runtime":null,
                "lockfile":null
            }]
        },
        "starting_versions":[{"query":query, "specs":["==1.0.0"], "version":"1.0.0"}],
        "rungs":[{"id":"fake-upgrade-lib@2", "query":query, "from":"1.0.0", "to":"2.0.0", "release_notes_url":null}]
    });
    std::fs::create_dir_all(repo.join(".upgrade")).unwrap();
    std::fs::write(repo.join(".upgrade/plan.json"), plan.to_string()).unwrap();
    git_fixture(repo, &["init", "-q"]);
    git_fixture(repo, &["config", "user.name", "Fixture"]);
    git_fixture(repo, &["config", "user.email", "fixture@example.org"]);
    git_fixture(repo, &["add", "-A"]);
    git_fixture(repo, &["commit", "-qm", "fixture"]);
    let repo_path = repo.to_path_buf();
    (directory, repo_path)
}

#[cfg(unix)]
fn create_wheel(repo: &Path, version: &str, module: &str) {
    let script = r#"
import base64, csv, hashlib, io, pathlib, sys, zipfile
root, version, module = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
dist = 'fake_upgrade_lib-' + version + '.dist-info'
files = {
    'fake_upgrade_lib/__init__.py': '',
    f'fake_upgrade_lib/{module}.py': "def value():\n    return 'same'\n",
    dist + '/METADATA': f'Metadata-Version: 2.1\nName: fake-upgrade-lib\nVersion: {version}\n\n',
    dist + '/WHEEL': 'Wheel-Version: 1.0\nGenerator: fixture\nRoot-Is-Purelib: true\nTag: py3-none-any\n',
}
rows = []
for name, content in files.items():
    data = content.encode()
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b'=').decode()
    rows.append((name, 'sha256=' + digest, str(len(data))))
rows.append((dist + '/RECORD', '', ''))
record = io.StringIO(newline='')
csv.writer(record, lineterminator='\n').writerows(rows)
files[dist + '/RECORD'] = record.getvalue()
wheel = root / f'fake_upgrade_lib-{version}-py3-none-any.whl'
with zipfile.ZipFile(wheel, 'w', zipfile.ZIP_DEFLATED) as archive:
    for name, content in files.items(): archive.writestr(name, content)
"#;
    let output = Command::new("python3")
        .arg("-c")
        .arg(script)
        .arg(repo.join("packages"))
        .arg(version)
        .arg(module)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
fn git_fixture(repo: &Path, arguments: &[&str]) {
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

#[cfg(unix)]
fn git_fixture_output(repo: &Path, arguments: &[&str]) -> String {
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
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[cfg(unix)]
fn run_go_with_identity(repo: &Path, agent: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args([
            "go",
            "--repo",
            repo.to_str().unwrap(),
            "--next",
            "--agent",
            agent,
            "--rounds",
            "1",
        ])
        .env("GIT_AUTHOR_NAME", "Upgrade Test")
        .env("GIT_AUTHOR_EMAIL", "upgrade-test@example.org")
        .env("GIT_COMMITTER_NAME", "Upgrade Test")
        .env("GIT_COMMITTER_EMAIL", "upgrade-test@example.org")
        .output()
        .unwrap()
}
