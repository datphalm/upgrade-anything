use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

fn plan(repo: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(["plan", "--offline", "--json", "--only", "bare-package"])
        .args(["--repo", "."])
        .current_dir(repo)
        .output()
        .unwrap()
}

fn project(repo: &Path, requirement: &str) {
    std::fs::write(repo.join("requirements.txt"), requirement).unwrap();
    let cache = repo.join(".upgrade/cache/python/package");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(
        cache.join("bare-package.json"),
        json!({
            "schema": "upgrade-anything/versions@1",
            "query": {"ecosystem": "python", "kind": "package", "name": "bare-package"},
            "versions": ["1.9.0", "2.3.3", "3.2.1", "3.3.2"],
            "dependencies": [], "lts_majors": [], "release_notes_url": null
        })
        .to_string(),
    )
    .unwrap();
}

fn virtual_environment(repo: &Path, version: Option<&str>) {
    let python = if cfg!(windows) { "python" } else { "python3" };
    assert!(
        Command::new(python)
            .args(["-m", "venv", "--without-pip"])
            .arg(repo.join(".venv"))
            .status()
            .unwrap()
            .success()
    );
    let interpreter = repo.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    });
    let output = Command::new(interpreter)
        .args([
            "-I",
            "-c",
            "import sysconfig; print(sysconfig.get_path('purelib'))",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    if let Some(version) = version {
        let site = String::from_utf8(output.stdout).unwrap();
        let metadata = Path::new(site.trim()).join(format!("bare_package-{version}.dist-info"));
        std::fs::create_dir_all(&metadata).unwrap();
        std::fs::write(
            metadata.join("METADATA"),
            format!("Metadata-Version: 2.1\nName: bare-package\nVersion: {version}\n"),
        )
        .unwrap();
    }
}

#[test]
fn bare_python_requirement_uses_exact_local_installed_version_offline() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(repo, "bare-package\n");
    virtual_environment(repo, Some("2.3.3"));
    let output = plan(repo);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["starting_versions"][0]["version"], "2.3.3");
    assert_eq!(result["starting_versions"][0]["specs"], json!(["*"]));
    assert_eq!(
        result["inventory"]["ecosystems"][0]["packages"][0]["spec"],
        "*"
    );
    assert_eq!(result["rungs"][0]["id"], "bare-package@3");
    assert_eq!(result["rungs"][0]["from"], "2.3.3");
    assert_eq!(result["rungs"][0]["to"], "3.3.2");
    assert_eq!(
        std::fs::read_to_string(repo.join("requirements.txt")).unwrap(),
        "bare-package\n"
    );
    assert_eq!(plan(repo).stdout, output.stdout);
    let targeted = Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args([
            "plan",
            "--offline",
            "--json",
            "--only",
            "bare-package",
            "--to",
            "bare-package@3.2.1",
        ])
        .arg("--repo")
        .arg(repo)
        .output()
        .unwrap();
    assert!(
        targeted.status.success(),
        "{}",
        String::from_utf8_lossy(&targeted.stderr)
    );
    let result: Value = serde_json::from_slice(&targeted.stdout).unwrap();
    assert_eq!(result["rungs"][0]["from"], "2.3.3");
    assert_eq!(result["rungs"][0]["to"], "3.2.1");
}

#[test]
fn absent_local_installation_preserves_bare_requirement_inference() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(repo, "bare-package\n");
    for has_environment in [false, true] {
        if has_environment {
            virtual_environment(repo, None);
        }
        let output = plan(repo);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["starting_versions"][0]["version"], "3.3.2");
        assert_eq!(result["rungs"], json!([]));
    }
}

#[test]
fn unpublished_local_version_fails_without_replacing_saved_plan() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(repo, "bare-package\n");
    virtual_environment(repo, Some("9.0.0"));
    std::fs::write(repo.join(".upgrade/plan.json"), "previous plan").unwrap();
    let output = plan(repo);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("not in the published stable versions")
    );
    assert_eq!(
        std::fs::read_to_string(repo.join(".upgrade/plan.json")).unwrap(),
        "previous plan"
    );
}

#[test]
fn constrained_requirements_keep_manifest_inference_with_local_installation() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(repo, "bare-package>=1,<2\n");
    virtual_environment(repo, Some("2.3.3"));
    let output = plan(repo);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["starting_versions"][0]["version"], "1.9.0");
    assert_eq!(result["rungs"][0]["id"], "bare-package@2");
}

#[test]
fn range_requirement_starts_from_the_installed_version_it_allows() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(
        repo,
        "bare-package>=1.9,<4
",
    );
    virtual_environment(repo, Some("2.3.3"));
    let output = plan(repo);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["starting_versions"][0]["version"], "2.3.3");
    assert_eq!(result["rungs"][0]["id"], "bare-package@3");
    assert_eq!(result["rungs"][0]["from"], "2.3.3");
}

#[test]
fn unpublished_installed_version_falls_back_to_a_constrained_manifest() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(
        repo,
        "bare-package>=1,<2
",
    );
    virtual_environment(repo, Some("1.9.1.dev0"));
    let output = plan(repo);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["starting_versions"][0]["version"], "1.9.0");
}

#[cfg(unix)]
#[test]
fn failed_local_interpreter_preserves_saved_plan_and_reports_failure() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    project(repo, "bare-package\n");
    let bin = repo.join(".venv/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let python = bin.join("python");
    std::fs::write(&python, "#!/bin/sh\nexit 19\n").unwrap();
    std::fs::set_permissions(&python, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(repo.join(".upgrade/plan.json"), "previous plan").unwrap();
    let output = plan(repo);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("reading installed Python package versions failed")
    );
    assert_eq!(
        std::fs::read_to_string(repo.join(".upgrade/plan.json")).unwrap(),
        "previous plan"
    );
}
