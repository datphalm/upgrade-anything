//! `upgrade-anything demo` must keep producing the output the README shows.

use std::process::Command;

const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

fn python_with_venv() -> bool {
    Command::new(PYTHON)
        .args(["-c", "import ensurepip, venv"])
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn demo_reports_the_calls_that_changed_while_tests_pass() {
    if !python_with_venv() {
        eprintln!("skipped: {PYTHON} with venv and ensurepip is unavailable");
        return;
    }
    let temporary = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .arg("demo")
        .env("TMPDIR", temporary.path())
        .env("TEMP", temporary.path())
        .env("TMP", temporary.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for expected in [
        "Ran 3 tests",
        "Python calls  recorded 4 calls to 2 functions · 4 replay on this version",
        "✗ tinyslug@2",
        "tests 3 → 3 · no findings",
        r#"call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/""#,
        r#"call drift: blog:tag_url(tag="Résumé tips"): "/tags/resume-tips/" → "/tags/r-sum-tips/""#,
        "All 3 tests passed on tinyslug 2.0.0",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in:\n{stdout}"
        );
    }
    let leftovers = std::fs::read_dir(temporary.path())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("upgrade-anything-demo-")
        })
        .count();
    assert_eq!(
        leftovers, 0,
        "the demo project should be removed without --keep"
    );
}
