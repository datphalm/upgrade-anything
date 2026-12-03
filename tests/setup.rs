use std::path::Path;
use std::process::{Command, Output};

const TARGETS: [&str; 3] = [
    ".claude/skills/upgrade-anything/SKILL.md",
    ".codex/skills/upgrade-anything/SKILL.md",
    ".config/opencode/skills/upgrade-anything/SKILL.md",
];

fn setup(home: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(["setup", "--home"])
        .arg(home)
        .args(arguments)
        .output()
        .unwrap()
}

fn expected_paths(home: &Path, targets: &[&str]) -> String {
    let mut paths: Vec<_> = targets
        .iter()
        .map(|target| {
            target
                .split('/')
                .fold(home.to_path_buf(), |path, part| path.join(part))
        })
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| format!("{}\n", path.display()))
        .collect()
}

#[test]
fn setup_installs_the_workflow_skill_for_all_agents_under_the_given_home() {
    let directory = tempfile::tempdir().unwrap();
    let home = directory.path().join("custom home");
    let output = setup(&home, &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        expected_paths(&home, &TARGETS)
    );
    let contents = include_str!("../src/setup/SKILL.md");
    for target in TARGETS {
        assert_eq!(
            std::fs::read_to_string(home.join(target)).unwrap(),
            contents
        );
    }
    for required in [
        "name: upgrade-anything",
        "upgrade-anything up <package>@<version> --rounds 0",
        "If you were given TASK.md",
        "repair only inside that worktree",
        "upgrade-anything go --resume --rung <id>",
        "upgrade-anything plan",
        "upgrade-anything freeze",
        "upgrade-anything go",
        "upgrade-anything status",
        "upgrade-anything gate",
        "{task}",
        ".upgrade/RULES.md",
        "Anti-cheat",
        "pre-existing-failure",
        "needs-review",
        "advisory only",
        "upgrade-anything mcp",
    ] {
        assert!(
            contents.to_lowercase().contains(&required.to_lowercase()),
            "{required}"
        );
    }
}

#[test]
fn dry_run_prints_only_sorted_unique_paths_and_creates_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let home = directory.path().join("not created");
    let output = setup(
        &home,
        &["--dry-run", "--agents", "opencode,claude,opencode"],
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        expected_paths(&home, &[TARGETS[0], TARGETS[2]])
    );
    assert!(!home.exists());
}

#[test]
fn selected_agent_installation_is_repeatable_and_preserves_other_files() {
    let directory = tempfile::tempdir().unwrap();
    let home = directory.path();
    std::fs::write(home.join("keep.txt"), "leave this file alone").unwrap();
    let first = setup(home, &["--agents", "codex,codex"]);
    assert!(first.status.success());
    assert_eq!(
        String::from_utf8(first.stdout).unwrap(),
        expected_paths(home, &[TARGETS[1]])
    );
    let saved = std::fs::read(home.join(TARGETS[1])).unwrap();
    assert!(!home.join(".claude").exists());
    assert!(!home.join(".config").exists());
    let dry_run = setup(home, &["--dry-run"]);
    assert!(dry_run.status.success());
    let again = setup(home, &["--agents", "codex"]);
    assert!(again.status.success());
    assert_eq!(std::fs::read(home.join(TARGETS[1])).unwrap(), saved);
    assert_eq!(
        std::fs::read_to_string(home.join("keep.txt")).unwrap(),
        "leave this file alone"
    );
    assert!(!home.join(".claude").exists());
    assert!(!home.join(".config").exists());
}

#[test]
fn invalid_agent_selection_is_rejected_before_any_installation() {
    let directory = tempfile::tempdir().unwrap();
    let home = directory.path().join("not created");
    for agents in ["claude,unknown", ""] {
        let output = setup(&home, &["--agents", agents]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!home.exists());
    }
}

#[test]
fn setup_reports_filesystem_failures_without_claiming_installation() {
    let directory = tempfile::tempdir().unwrap();
    let home = directory.path().join("file");
    std::fs::write(&home, "not a directory").unwrap();
    let output = setup(&home, &["--agents", "claude"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("creating skill directory")
    );
    assert_eq!(std::fs::read_to_string(home).unwrap(), "not a directory");
}
