#![cfg(unix)]

#[path = "support/python_runtime.rs"]
mod support;

#[path = "support/python_runtime_retries.rs"]
mod retries;

use std::fs;
use std::os::unix::fs::symlink;
use std::process::Command;

use serde_json::Value;
use support::{RuntimeProject, assert_success, executable, git, python_version};

#[test]
fn missing_uv_reports_unverified_without_testing_the_old_runtime() {
    let project = RuntimeProject::new(&python_version());
    let output = project.run(&["go", "--next", "--rounds", "0"]);
    assert_eq!(output.status.code(), Some(1));
    let summary = String::from_utf8(output.stdout).unwrap();
    assert!(summary.contains("unverified"), "{summary}");
    assert!(
        summary.contains("uv is required for Python runtime rungs"),
        "{summary}"
    );
    assert_failed_without_commit(&project);
    let (output, gate) = project.gate();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(gate["verdict"], "unverified");
    assert!(gate["tests"]["current_exit_code"].is_null());
    assert!(gate["tests"]["output_tail"].as_array().unwrap().is_empty());
    assert!(
        gate["tests"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("provision it with uv")
    );
}

#[test]
fn runtime_installation_failure_preserves_the_reason_and_does_not_commit() {
    let project = RuntimeProject::new(&python_version());
    project.fake_uv(true);
    let output = project.run(&["go", "--next", "--rounds", "0"]);
    assert_eq!(output.status.code(), Some(1));
    let summary = String::from_utf8(output.stdout).unwrap();
    assert!(summary.contains("unverified"), "{summary}");
    assert!(
        summary.contains("fixture runtime download unavailable offline"),
        "{summary}"
    );
    assert_failed_without_commit(&project);
}

#[test]
fn unavailable_runtime_also_marks_recorded_behavior_unverified() {
    let project = RuntimeProject::new(&python_version());
    let mut baseline = project.json(".upgrade/baseline/baseline.json");
    baseline["oracle"] = serde_json::json!({
        "schema": "upgrade-anything/oracle-recording@1", "targets": []
    });
    fs::write(
        project.repo.join(".upgrade/baseline/baseline.json"),
        baseline.to_string(),
    )
    .unwrap();
    let output = project.run(&["go", "--next", "--rounds", "0"]);
    assert_eq!(output.status.code(), Some(1));
    let (_, gate) = project.gate();
    assert_eq!(gate["verdict"], "unverified");
    assert_eq!(gate["oracle"]["status"], "unverified");
    assert!(
        gate["oracle"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("provision it with uv")
    );
    assert_failed_without_commit(&project);
}

#[test]
fn runtime_unavailability_does_not_hide_deleted_tests() {
    let project = RuntimeProject::new(&python_version());
    let output = project.run(&[
        "go",
        "--next",
        "--rounds",
        "1",
        "--agent",
        "python3 -c 'from pathlib import Path; Path(\"test_runtime.py\").unlink()' {task}",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let (_, gate) = project.gate();
    assert_eq!(gate["verdict"], "cheated");
    assert_eq!(gate["tests"]["status"], "unverified");
    assert!(
        gate["anti_cheat"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["rule"] == "test-file-deleted")
    );
    let record = project.json(&format!(".upgrade/runs/{}.json", project.rung));
    assert_eq!(record["state"], "failed:cheated");
    assert_eq!(
        project.git(&["rev-parse", "HEAD"]),
        git(&project.worktree(), &["rev-parse", "HEAD"])
    );
}

#[test]
fn a_runtime_manifest_bump_cannot_verify_the_wrong_interpreter() {
    let project = RuntimeProject::new("3.99.0");
    project.fake_uv(false);
    let output = project.run(&["go", "--next", "--rounds", "0"]);
    assert_eq!(output.status.code(), Some(1));
    let summary = String::from_utf8(output.stdout).unwrap();
    assert!(summary.contains("Python runtime mismatch"), "{summary}");
    assert_failed_without_commit(&project);
    let (_, gate) = project.gate();
    assert_eq!(gate["verdict"], "unverified");
    assert!(gate["tests"]["current_exit_code"].is_null());
}

#[test]
fn runtime_rung_selects_its_exact_version_and_verifies_the_tests() {
    let project = RuntimeProject::new(&python_version());
    project.fake_uv(false);
    assert_success(&project.run(&["go", "--next", "--rounds", "0"]));
    assert_verified_upgrade(&project);
    let calls = fs::read_to_string(project.worktree().join(".upgrade/uv-calls")).unwrap();
    let calls: Vec<Value> = calls
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0][0], "python");
    assert_eq!(calls[0][1], "install");
    assert_eq!(calls[0][2], project.version);
    let args = calls[1].as_array().unwrap();
    let version = args.windows(2).find(|pair| pair[0] == "--python").unwrap();
    assert_eq!(version[1], project.version);
}

#[test]
fn python_runtime_rung_end_to_end_with_real_uv_when_available() {
    let Some(uv) = executable("uv") else {
        eprintln!("unverified: skipping real uv runtime e2e because uv is unavailable");
        return;
    };
    let baseline_version = python_version();
    let project = RuntimeProject::new(&latest_local_python(&uv));
    eprintln!(
        "offline uv runtime e2e: {baseline_version} -> {}",
        project.version
    );
    let baseline = project.json(".upgrade/baseline/baseline.json");
    assert!(
        baseline["test"]["output_tail"]
            .as_array()
            .unwrap()
            .contains(&Value::String(format!("runtime={baseline_version}")))
    );
    symlink(&uv, project.tools.join("uv")).unwrap();
    seed_managed_interpreter(&project, &uv);
    assert_success(&project.run(&["go", "--next", "--rounds", "0"]));
    assert_verified_upgrade(&project);
    let managed = project.repo.join(".upgrade/python");
    assert!(managed.is_dir());
    assert!(project.repo.join(".upgrade/cache/uv").is_dir());
    assert!(!project.directory.path().join("bin").exists());
}

fn latest_local_python(uv: &std::path::Path) -> String {
    let cache = tempfile::tempdir().unwrap();
    let output = Command::new(uv)
        .args([
            "python",
            "list",
            "--offline",
            "--only-installed",
            "--output-format",
            "json",
            "--no-config",
        ])
        .env("UV_CACHE_DIR", cache.path())
        .output()
        .unwrap();
    assert_success(&output);
    let versions: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    versions
        .iter()
        .filter(|entry| entry["implementation"] == "cpython")
        .filter(|entry| {
            entry["variant"]
                .as_str()
                .is_none_or(|variant| variant == "default")
        })
        .filter_map(|entry| semver::Version::parse(entry["version"].as_str()?).ok())
        .filter(|version| version.pre.is_empty())
        .max()
        .unwrap()
        .to_string()
}

fn seed_managed_interpreter(project: &RuntimeProject, uv: &std::path::Path) {
    let output = Command::new(uv)
        .args([
            "python",
            "list",
            &project.version,
            "--offline",
            "--only-installed",
            "--output-format",
            "json",
        ])
        .env("UV_CACHE_DIR", project.repo.join(".upgrade/cache/uv"))
        .output()
        .unwrap();
    assert_success(&output);
    let versions: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let python = versions
        .iter()
        .find(|entry| {
            entry["implementation"] == "cpython"
                && entry["variant"]
                    .as_str()
                    .is_none_or(|variant| variant == "default")
        })
        .unwrap();
    let bin = project
        .repo
        .join(".upgrade/python")
        .join(python["key"].as_str().unwrap())
        .join("bin");
    fs::create_dir_all(&bin).unwrap();
    seed_sysconfig(&bin, &project.rung, python["path"].as_str().unwrap());
    for name in [
        "python".to_owned(),
        "python3".to_owned(),
        project.rung.replace('@', ""),
    ] {
        symlink(python["path"].as_str().unwrap(), bin.join(name)).unwrap();
    }
}

fn seed_sysconfig(bin: &std::path::Path, rung: &str, python: &str) {
    let output = Command::new(python)
        .args([
            "-I",
            "-c",
            "import importlib.util, sysconfig; print(importlib.util.find_spec(sysconfig._get_sysconfigdata_name()).origin)",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let source = String::from_utf8(output.stdout).unwrap();
    let source = std::path::Path::new(source.trim());
    let library = bin
        .parent()
        .unwrap()
        .join("lib")
        .join(rung.replace('@', ""));
    fs::create_dir_all(&library).unwrap();
    fs::copy(source, library.join(source.file_name().unwrap())).unwrap();
}

fn assert_verified_upgrade(project: &RuntimeProject) {
    let (output, report) = project.gate();
    assert_success(&output);
    assert_eq!(report["schema"], "upgrade-anything/gate@1");
    assert_eq!(report["verdict"], "verified");
    assert_eq!(report["tests"]["current_exit_code"], 0);
    let output = report["tests"]["output_tail"].as_array().unwrap();
    assert!(output.contains(&Value::String(format!("runtime={}", project.version))));
    assert_eq!(
        git(&project.worktree(), &["log", "-1", "--pretty=%s"]),
        format!("upgrade-anything: {}\n", project.rung)
    );
    assert_eq!(
        git(
            &project.worktree(),
            &["diff", "HEAD~1", "HEAD", "--name-only"]
        ),
        "pyproject.toml\n"
    );
    assert_eq!(
        fs::read_to_string(project.repo.join("pyproject.toml")).unwrap(),
        "[project]\nrequires-python = '>=3.8' # preserve this comment\n"
    );
    assert_eq!(
        fs::read_to_string(project.worktree().join("pyproject.toml")).unwrap(),
        format!(
            "[project]\nrequires-python = \"=={}\" # preserve this comment\n",
            project.version
        )
    );
    let status = project.run(&["status", "--json"]);
    assert_success(&status);
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["rungs"][0]["state"], "verified");
    assert_eq!(
        status["rungs"][0]["branch"],
        format!("upgrade-anything/{}", project.rung)
    );
}

fn assert_failed_without_commit(project: &RuntimeProject) {
    let run = project.json(&format!(".upgrade/runs/{}.json", project.rung));
    assert_eq!(run["state"], "failed:unverified");
    assert_eq!(
        project.git(&["rev-parse", "HEAD"]),
        git(&project.worktree(), &["rev-parse", "HEAD"])
    );
    assert_eq!(project.git(&["status", "--porcelain"]), "");
}
