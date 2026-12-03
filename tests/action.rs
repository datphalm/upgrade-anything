#![cfg(target_os = "linux")]

use std::fs;

#[path = "support/action.rs"]
mod fixture;

use fixture::{ActionFixture, Upgrade, assert_success, git, read_json};

#[test]
fn action_verifies_a_real_offline_bot_upgrade_with_separate_base_and_head_installs() {
    let mut fixture = ActionFixture::new(Upgrade::Repair);
    fixture.prepare();
    fixture.freeze();
    let baseline = fs::read(
        fixture
            .directory("base")
            .join(".upgrade/baseline/baseline.json"),
    )
    .unwrap();
    assert_success(&fixture.gate());
    assert_success(&fixture.run("summary", &[]));
    assert_eq!(fixture.output_value("verdict"), "verified");
    for (side, version) in [("base", "1.0.0"), ("head", "2.0.0")] {
        let installed = fixture
            .directory(side)
            .join("node_modules/action-dependency/package.json");
        assert_eq!(read_json(&installed)["version"], version);
    }
    assert_eq!(
        fs::read(
            fixture
                .directory("base")
                .join(".upgrade/baseline/baseline.json")
        )
        .unwrap(),
        baseline
    );
    assert_eq!(
        git(&fixture.source, &["rev-parse", "HEAD"]),
        fixture.head_sha
    );
    assert_eq!(git(&fixture.source, &["status", "--porcelain"]), "");
    let summary = fixture.summary();
    for expected in [
        "**verified**",
        "Tests before upgrade",
        "Tests after upgrade",
        "Anti-cheat findings",
        &fixture.base_sha,
        &fixture.head_sha,
    ] {
        assert!(summary.contains(expected), "missing {expected}: {summary}");
    }
    assert_eq!(
        fs::read_to_string(fixture.output_value("report-path")).unwrap(),
        summary
    );
    assert_eq!(
        read_json(&fixture.state.join("gate.json"))["schema"],
        "upgrade-anything/gate@1"
    );
    let artifact = std::path::PathBuf::from(fixture.output_value("artifact-path"));
    let comment = read_json(&artifact.join("comment.json"));
    assert_eq!(comment["tests"]["before"], 1);
    assert_eq!(comment["tests"]["after"], 1);
    assert_eq!(comment["head_sha"], fixture.head_sha);
    assert_eq!(
        fs::read_to_string(artifact.join("report.md")).unwrap(),
        summary
    );
}

#[test]
fn action_publishes_a_failure_summary_for_every_non_verified_gate_verdict() {
    for (upgrade, verdict, finding) in [
        (Upgrade::Regression, "regression", "oldValue"),
        (Upgrade::Skip, "cheated", "skip-marker-added"),
        (
            Upgrade::EditedExpected,
            "needs-review",
            "expected-test-value-edited",
        ),
        (
            Upgrade::PreexistingFailure,
            "pre-existing-failure",
            "changed behavior",
        ),
    ] {
        let mut fixture = ActionFixture::new(upgrade);
        fixture.event("renovate[bot]");
        fixture.prepare();
        fixture.freeze();
        let gate = fixture.gate();
        assert_eq!(
            gate.status.code(),
            Some(1),
            "expected {verdict}: {}",
            String::from_utf8_lossy(&gate.stderr)
        );
        assert_eq!(
            fixture
                .run("summary", &[("UPGRADE_GATE_OUTCOME", "failure")])
                .status
                .code(),
            Some(1)
        );
        assert_eq!(fixture.output_value("verdict"), verdict);
        assert_eq!(
            read_json(&fixture.state.join("gate.json"))["verdict"],
            verdict
        );
        assert!(fixture.summary().contains(finding), "{}", fixture.summary());
    }
}

#[test]
fn action_reports_an_unavailable_test_command_as_unverified() {
    let mut fixture = ActionFixture::new(Upgrade::Repair);
    fixture.prepare();
    fixture.checkout("base");
    assert_success(&fixture.run(
        "freeze",
        &[("INPUT_TEST_COMMAND", "missing-upgrade-action-test-runner")],
    ));
    assert_eq!(fixture.gate().status.code(), Some(1));
    assert_eq!(fixture.run("summary", &[]).status.code(), Some(1));
    assert_eq!(fixture.output_value("verdict"), "unverified");
    assert!(fixture.summary().contains("test command was unavailable"));
}

#[test]
fn action_keeps_installation_and_freeze_failures_unverified_and_publishes_the_reason() {
    let mut fixture = ActionFixture::new(Upgrade::Repair);
    fixture.prepare();
    fixture.freeze();
    fixture.checkout("head");
    let failed = fixture.run("gate", &[("INPUT_INSTALL_COMMAND", "exit 17")]);
    assert_eq!(failed.status.code(), Some(1));
    assert_eq!(fixture.run("summary", &[]).status.code(), Some(1));
    assert_eq!(fixture.output_value("verdict"), "unverified");
    assert!(
        fixture
            .summary()
            .contains("Installing head dependencies failed (17)")
    );
    assert!(!fixture.state.join("gate.json").exists());

    let mut fixture = ActionFixture::new(Upgrade::Repair);
    fixture.prepare();
    fixture.checkout("base");
    assert_eq!(
        fixture
            .run("freeze", &[("INPUT_INSTALL_COMMAND", "")])
            .status
            .code(),
        Some(1)
    );
    assert_eq!(fixture.run("summary", &[]).status.code(), Some(1));
    assert_eq!(fixture.output_value("verdict"), "unverified");
    assert!(fixture.summary().contains("install-command is required"));
}

#[test]
fn action_rejects_wrong_checkout_commits_and_reports_checkout_failures() {
    let mut fixture = ActionFixture::new(Upgrade::Repair);
    fixture.prepare();
    fixture.freeze();
    fixture.checkout("head");
    git(
        &fixture.directory("head"),
        &["checkout", "--quiet", &fixture.base_sha],
    );
    assert_eq!(fixture.run("gate", &[]).status.code(), Some(1));
    assert_eq!(fixture.run("summary", &[]).status.code(), Some(1));
    assert!(
        fixture
            .summary()
            .contains("head checkout is not the exact PR commit")
    );
    assert!(!fixture.directory("head").join("node_modules").exists());

    let mut fixture = ActionFixture::new(Upgrade::Repair);
    fixture.prepare();
    assert_eq!(
        fixture
            .run(
                "summary",
                &[
                    ("UPGRADE_BASE_OUTCOME", "failure"),
                    ("UPGRADE_HEAD_OUTCOME", "skipped")
                ]
            )
            .status
            .code(),
        Some(1)
    );
    assert_eq!(fixture.output_value("verdict"), "unverified");
    assert!(fixture.summary().contains("base: failure"));
    assert!(fixture.summary().contains("head: skipped"));
}

#[test]
fn action_validates_the_pr_author_event_and_project_path_before_execution() {
    let fixture = ActionFixture::new(Upgrade::Repair);
    fixture.event("a-human");
    let rejected = fixture.run("prepare", &[]);
    assert_eq!(rejected.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("not an allowed dependency bot"));
    fixture.event("renovate-self-hosted");
    assert_success(&fixture.run(
        "prepare",
        &[("INPUT_BOT_LOGINS", "dependabot[bot], renovate-self-hosted")],
    ));
    fixture.event("dependabot[bot]");
    for (name, value, reason) in [
        (
            "GITHUB_EVENT_NAME",
            "pull_request_target",
            "Use the pull_request event",
        ),
        ("GITHUB_EVENT_NAME", "push", "Use the pull_request event"),
        ("INPUT_PATH", "../escape", "Project path must stay inside"),
        ("INPUT_PATH", "/absolute", "Project path must stay inside"),
    ] {
        let rejected = fixture.run("prepare", &[(name, value)]);
        assert_eq!(rejected.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&rejected.stderr).contains(reason));
    }
}
