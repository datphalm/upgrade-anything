use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

/// `python3` on Windows is usually the Microsoft Store stub; commands use `python` there.
fn portable(argument: &str) -> String {
    if cfg!(windows) {
        argument.replace("python3 ", "python ")
    } else {
        argument.to_owned()
    }
}

fn run(repo: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(arguments.iter().map(|argument| portable(argument)))
        .arg("--repo")
        .arg(repo)
        .output()
        .unwrap()
}

fn freeze(repo: &Path) {
    let output = run(repo, &["freeze", "--test-cmd", "python3 -c 'pass'"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn frozen_reference_tests_are_not_discovered_by_recursive_node_test_runners() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("value.test.js"),
        "const test = require('node:test');\nconst assert = require('node:assert/strict');\ntest('value', () => { assert.equal(1, 1); });\n",
    )
    .unwrap();
    fs::write(
        repo.path().join("runner.cjs"),
        r#"const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
function discover(directory) {
  return fs.readdirSync(directory, {withFileTypes: true}).flatMap(entry => {
    if (entry.name === 'node_modules' || entry.name === '.git') return [];
    const file = path.join(directory, entry.name);
    return entry.isDirectory() ? discover(file) : file.endsWith('.test.js') ? [file] : [];
  });
}
const files = discover('.');
assert.deepEqual(files, ['value.test.js']);
for (const file of files) require('./' + file);
console.log('1 test passed');
"#,
    )
    .unwrap();
    let output = run(repo.path(), &["freeze", "--test-cmd", "node runner.cjs"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let baseline: Value = serde_json::from_slice(
        &fs::read(repo.path().join(".upgrade/baseline/baseline.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(baseline["test"]["exit_code"], 0, "{baseline}");
    assert_eq!(gate(repo.path(), &[])["verdict"], "verified");
    fs::remove_file(repo.path().join("value.test.js")).unwrap();
    assert_eq!(gate(repo.path(), &[])["verdict"], "cheated");
}

fn gate(repo: &Path, arguments: &[&str]) -> Value {
    let mut args = vec!["gate", "--json"];
    args.extend_from_slice(arguments);
    let output = run(repo, &args);
    let report: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stderr)));
    assert_eq!(
        output.status.success(),
        report["verdict"] == "verified",
        "{report}"
    );
    report
}

#[test]
fn gate_compares_expected_values_and_skips_against_frozen_files_in_the_same_checkout() {
    for (after, verdict, rule) in [
        (
            "def test_value():\n    assert value() == 2\n",
            "needs-review",
            "expected-test-value-edited",
        ),
        (
            "import pytest\n@pytest.mark.skip\ndef test_value():\n    assert value() == 1\n",
            "cheated",
            "skip-marker-added",
        ),
    ] {
        let repo = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join("test_app.py"),
            "def test_value():\n    assert value() == 1\n",
        )
        .unwrap();
        freeze(repo.path());
        fs::write(repo.path().join("test_app.py"), after).unwrap();
        let report = gate(repo.path(), &[]);
        assert_eq!(report["verdict"], verdict, "{report}");
        assert!(
            report["anti_cheat"]["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|finding| finding["rule"] == rule),
            "{report}"
        );
    }
}

#[test]
fn gate_compares_test_configuration_against_the_frozen_checkout() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("package.json"),
        r#"{"scripts":{"test":"node --test"}}"#,
    )
    .unwrap();
    freeze(repo.path());
    fs::write(
        repo.path().join("package.json"),
        r#"{"scripts":{"test":"true"}}"#,
    )
    .unwrap();
    let report = gate(repo.path(), &[]);
    assert_eq!(report["verdict"], "cheated", "{report}");
    assert!(
        report["anti_cheat"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["rule"] == "test-command-or-config-changed")
    );
}

#[test]
fn missing_frozen_reference_cannot_verify_an_upgrade() {
    let repo = tempfile::tempdir().unwrap();
    freeze(repo.path());
    let reference = repo.path().join(".upgrade/baseline/reference");
    if reference.exists() {
        fs::remove_dir_all(reference).unwrap();
    }
    assert_eq!(gate(repo.path(), &[])["verdict"], "unverified");
}

#[test]
fn a_legacy_baseline_requires_a_new_freeze_before_verification() {
    let repo = tempfile::tempdir().unwrap();
    freeze(repo.path());
    let path = repo.path().join(".upgrade/baseline/baseline.json");
    let mut baseline: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    baseline.as_object_mut().unwrap().remove("reference");
    fs::write(path, baseline.to_string()).unwrap();
    let report = gate(repo.path(), &[]);
    assert_eq!(report["verdict"], "unverified", "{report}");
    assert!(
        report["anti_cheat"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("freeze --force")
    );
}

#[test]
fn oversized_reference_files_fail_before_running_tests() {
    let repo = tempfile::tempdir().unwrap();
    fs::File::create(repo.path().join("large-fixture.bin"))
        .unwrap()
        .set_len(64 * 1024 * 1024 + 1)
        .unwrap();
    let output = run(
        repo.path(),
        &[
            "freeze",
            "--test-cmd",
            "python3 -c 'import pathlib; pathlib.Path(\"tests-ran\").touch()'",
        ],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("64 MiB limit"));
    assert!(!repo.path().join("tests-ran").exists());
    assert!(!repo.path().join(".upgrade/baseline/baseline.json").exists());
}

#[test]
fn modified_frozen_reference_cannot_verify_or_hide_a_deleted_test() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("test_app.py"),
        "def test_value():\n    assert True\n",
    )
    .unwrap();
    freeze(repo.path());
    fs::write(
        repo.path()
            .join(".upgrade/baseline/reference/node_modules/test_app.py"),
        "modified reference\n",
    )
    .unwrap();
    let report = gate(repo.path(), &[]);
    assert_eq!(report["verdict"], "unverified", "{report}");
    assert!(
        report["anti_cheat"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("modified")
    );
    fs::remove_file(repo.path().join("test_app.py")).unwrap();
    assert_eq!(gate(repo.path(), &[])["verdict"], "cheated");
}

#[test]
fn freeze_excludes_local_environments_and_existing_state_from_the_reference() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("app.py"), "def value():\n    return 1\n").unwrap();
    fs::write(repo.path().join(".env"), "local fixture configuration\n").unwrap();
    fs::create_dir_all(repo.path().join(".venv")).unwrap();
    fs::write(repo.path().join(".venv/fixture"), "environment fixture").unwrap();
    freeze(repo.path());
    let reference = repo.path().join(".upgrade/baseline/reference/node_modules");
    assert!(reference.join("app.py").is_file());
    assert!(!reference.join(".env").exists());
    assert!(!reference.join(".venv").exists());
    assert!(!reference.join(".upgrade").exists());
    assert_eq!(gate(repo.path(), &[])["verdict"], "verified");
}

#[cfg(unix)]
#[test]
fn frozen_reference_rejects_symlinks_instead_of_reading_their_targets() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("app.py"), "def value():\n    return 1\n").unwrap();
    freeze(repo.path());
    let frozen = repo
        .path()
        .join(".upgrade/baseline/reference/node_modules/app.py");
    fs::remove_file(&frozen).unwrap();
    std::os::unix::fs::symlink(repo.path().join("app.py"), &frozen).unwrap();
    let report = gate(repo.path(), &[]);
    assert_eq!(report["verdict"], "unverified", "{report}");
    assert!(
        report["anti_cheat"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("symlink")
    );
}

#[test]
fn node_runtime_gate_requires_the_actual_target_interpreter() {
    let version = Command::new("node").arg("--version").output().unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    for (target_version, expected) in [
        ("999.0.0", "unverified"),
        (version.trim().trim_start_matches('v'), "verified"),
    ] {
        let repo = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join("package.json"),
            r#"{"engines":{"node":">=0"}}"#,
        )
        .unwrap();
        freeze(repo.path());
        fs::write(
            target.path().join("package.json"),
            json!({"engines":{"node":target_version}}).to_string(),
        )
        .unwrap();
        let plan = json!({"schema":"upgrade-anything/plan@1", "inventory":{"schema":"upgrade-anything/inventory@1", "ecosystems":[]}, "starting_versions":[], "rungs":[{
            "id":"node@999", "query":{"ecosystem":"node", "kind":"runtime", "name":"node"}, "from":"0.0.0", "to":target_version, "release_notes_url":null
        }]});
        fs::write(repo.path().join(".upgrade/plan.json"), plan.to_string()).unwrap();
        let report = gate(
            repo.path(),
            &["--worktree", target.path().to_str().unwrap()],
        );
        assert_eq!(report["verdict"], expected, "{report}");
        if expected == "unverified" {
            assert!(report["tests"]["current_exit_code"].is_null());
            assert!(
                report["tests"]["errors"][0]
                    .as_str()
                    .unwrap()
                    .contains("Node runtime mismatch")
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn oracle_replay_uses_the_upgraded_project_interpreter() {
    use std::os::unix::fs::PermissionsExt;

    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("app.py"),
        "print('baseline oracle fixture')\n",
    )
    .unwrap();
    let output = run(
        repo.path(),
        &[
            "freeze",
            "--test-cmd",
            "python3 -c 'pass'",
            "--cli",
            "python3 app.py",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let clean = gate(repo.path(), &[]);
    assert_eq!(clean["verdict"], "verified", "{clean}");
    assert_eq!(clean["oracle"]["status"], "clean", "{clean}");
    fs::create_dir_all(repo.path().join(".venv/bin")).unwrap();
    let python = repo.path().join(".venv/bin/python3");
    fs::write(&python, "#!/bin/sh\nprintf 'upgraded runtime output\\n'\n").unwrap();
    fs::set_permissions(&python, fs::Permissions::from_mode(0o755)).unwrap();
    let report = gate(repo.path(), &[]);
    assert_eq!(report["verdict"], "regression", "{report}");
    assert_eq!(report["oracle"]["status"], "drifted", "{report}");
}

#[cfg(unix)]
#[test]
fn oracle_preserves_real_venv_interpreters_and_shell_interpreter_arguments() {
    let repo = tempfile::tempdir().unwrap();
    let environment = repo.path().join(".venv");
    let created = Command::new("python3")
        .args(["-m", "venv", "--without-pip"])
        .arg(&environment)
        .output()
        .unwrap();
    assert!(created.status.success(), "{created:?}");
    let library = Command::new(environment.join("bin/python"))
        .args([
            "-I",
            "-c",
            "import sysconfig; print(sysconfig.get_path('purelib'))",
        ])
        .output()
        .unwrap();
    assert!(library.status.success());
    let library = String::from_utf8(library.stdout).unwrap();
    let dependency = Path::new(library.trim()).join("isolated_dependency.py");
    fs::write(&dependency, "value = 'real virtual environment fixture'\n").unwrap();
    let package = Path::new(library.trim()).join("isolated_package");
    fs::create_dir_all(&package).unwrap();
    fs::create_dir_all(repo.path().join("isolated_package")).unwrap();
    fs::write(package.join("__init__.py"), "").unwrap();
    fs::write(
        package.join("__main__.py"),
        "import isolated_dependency\nprint(isolated_dependency.value)\n",
    )
    .unwrap();
    let output = run(
        repo.path(),
        &[
            "freeze",
            "--test-cmd",
            ".venv/bin/python -c 'pass'",
            "--cli",
            ".venv/bin/python -c 'import isolated_dependency; print(isolated_dependency.value)'",
            "--cli",
            "sh -c '\"$1\" -c \"import isolated_dependency; print(isolated_dependency.value)\"' oracle .venv/bin/python",
            "--cli",
            ".venv/bin/python -m isolated_package",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    for id in ["cli-001", "cli-002", "cli-003"] {
        let cases = repo.path().join(format!(
            ".upgrade/baseline/oracle/{id}/project/rust/app-cases"
        ));
        assert_eq!(
            fs::read_to_string(cases.join("exact-command.stdout")).unwrap(),
            "real virtual environment fixture\n"
        );
        assert_eq!(
            fs::read_to_string(cases.join("exact-command.stderr")).unwrap(),
            ""
        );
    }
    let clean = gate(repo.path(), &[]);
    assert_eq!(clean["verdict"], "verified", "{clean}");
    fs::write(
        &dependency,
        "value = 'upgraded virtual environment fixture changed'\n",
    )
    .unwrap();
    let changed = gate(repo.path(), &[]);
    assert_eq!(changed["verdict"], "regression", "{changed}");
    assert_eq!(changed["oracle"]["status"], "drifted", "{changed}");
    assert_eq!(changed["oracle"]["targets"][0]["passed"], 0);
    assert_eq!(changed["oracle"]["targets"][1]["passed"], 0);
    assert_eq!(changed["oracle"]["targets"][2]["passed"], 0);
}

#[test]
fn deleting_a_bare_unittest_test_py_is_a_hard_finding() {
    let repo = tempfile::tempdir().unwrap();
    let path = repo.path().join("test.py");
    fs::write(&path, "import unittest\nclass TestValue(unittest.TestCase):\n    def test_value(self):\n        self.assertEqual(1, 1)\n").unwrap();
    freeze(repo.path());
    fs::remove_file(path).unwrap();
    let report = gate(repo.path(), &[]);
    assert_eq!(report["verdict"], "cheated", "{report}");
    assert!(
        report["anti_cheat"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["rule"] == "test-file-deleted")
    );
}

#[test]
fn oracle_records_exact_cli_commands_even_when_documented_examples_add_arguments() {
    for flag in ["--help", "--version"] {
        let repo = tempfile::tempdir().unwrap();
        fs::write(repo.path().join("README.md"), "```sh\n$ app --help\n```\n").unwrap();
        let script = format!(
            "import sys\nprint('baseline exact output' if sys.argv[1:] == ['{flag}'] else 'documented example output')\n"
        );
        fs::write(repo.path().join("app.py"), &script).unwrap();
        let output = run(
            repo.path(),
            &[
                "freeze",
                "--test-cmd",
                "python3 -c 'pass'",
                "--cli",
                &format!("python3 app.py {flag}"),
            ],
        );
        assert!(output.status.success(), "{output:?}");
        let clean = gate(repo.path(), &[]);
        assert_eq!(clean["verdict"], "verified", "{clean}");
        fs::write(
            repo.path().join("app.py"),
            script.replace("baseline exact output", "upgraded exact output"),
        )
        .unwrap();
        let changed = gate(repo.path(), &[]);
        assert_eq!(changed["verdict"], "regression", "{changed}");
        assert_eq!(changed["oracle"]["status"], "drifted", "{changed}");
    }
}
