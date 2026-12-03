use std::path::Path;
use std::process::Command;

use super::support::{RuntimeProject, assert_success, python_version};

const RUNNER: &str = "import unittest\nresult = unittest.TextTestRunner().run(unittest.defaultTestLoader.discover('.'))\nraise SystemExit(not result.wasSuccessful())\n";
const INSTALL_RUNNER: &str = "import pathlib, sys, sysconfig; pathlib.Path(sysconfig.get_path('purelib'), 'fixture_runner.py').write_text(sys.argv[1])";

#[test]
fn runtime_resume_preserves_dependencies_provisioned_in_the_target_environment() {
    let project = RuntimeProject::new(&python_version());
    project.fake_uv(false);
    freeze_with_runner(&project);
    let initial = project.run(&["go", "--next", "--rounds", "0"]);
    assert_eq!(initial.status.code(), Some(1));
    let (_, missing) = project.gate();
    assert_eq!(missing["verdict"], "regression");
    assert_eq!(missing["tests"]["current_exit_code"], 1);
    install_runner(&project.worktree());
    assert_success(&project.gate().0);

    assert_success(&project.run(&["go", "--rung", &project.rung, "--resume", "--rounds", "0"]));
    assert_success(&project.gate().0);
    let record = project.json(&format!(".upgrade/runs/{}.json", project.rung));
    assert_eq!(record["state"], "verified");
    assert_eq!(record["rounds_started"], 0);
}

#[test]
fn runtime_agent_dependencies_survive_the_next_evaluation() {
    let project = RuntimeProject::new(&python_version());
    project.fake_uv(false);
    freeze_with_runner(&project);
    let agent = format!(
        ".venv/bin/python -c '{}' '{}' {{task}}",
        INSTALL_RUNNER.replace('\'', "'\\''"),
        RUNNER.replace('\'', "'\\''")
    );
    assert_success(&project.run(&["go", "--next", "--rounds", "1", "--agent", &agent]));
    assert_success(&project.gate().0);
    let record = project.json(&format!(".upgrade/runs/{}.json", project.rung));
    assert_eq!(record["state"], "verified");
    assert_eq!(record["rounds_started"], 1);
    let evaluations = record["evaluations"].as_array().unwrap();
    assert_eq!(evaluations.len(), 2);
    assert_eq!(evaluations[0]["report"]["verdict"], "regression");
    assert_eq!(evaluations[1]["report"]["verdict"], "verified");
}

fn freeze_with_runner(project: &RuntimeProject) {
    install_runner(&project.repo);
    let output = project
        .command(&[
            "freeze",
            "--force",
            "--test-cmd",
            "python3 -m fixture_runner",
        ])
        .env(
            "PATH",
            std::env::join_paths([project.repo.join(".venv/bin"), project.tools.clone()]).unwrap(),
        )
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        project.json(".upgrade/baseline/baseline.json")["test"]["exit_code"],
        0
    );
}

fn install_runner(repo: &Path) {
    let output = Command::new(repo.join(".venv/bin/python"))
        .args(["-I", "-c", INSTALL_RUNNER, RUNNER])
        .output()
        .unwrap();
    assert_success(&output);
}
