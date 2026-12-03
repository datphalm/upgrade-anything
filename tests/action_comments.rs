#![cfg(target_os = "linux")]

use std::process::Command;

#[test]
fn pr_comment_scripts_pass_recorded_events_and_fake_github_api_tests_offline() {
    let output = Command::new("node")
        .args([
            "--test",
            "scripts/test/action-pr.test.cjs",
            "scripts/test/action-security.test.cjs",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
