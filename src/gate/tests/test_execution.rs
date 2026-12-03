use crate::freeze::{Baseline, TestInventory, TestRun};
use crate::gate::test_run::evaluate;
use crate::python_runtime::SYSTEM_PYTHON;

fn baseline(command: &str) -> Baseline {
    Baseline {
        source_head: None,
        source_outputs: None,
        schema: "upgrade-anything/baseline@1".to_owned(),
        test: TestRun {
            command: command.replacen("python3 ", &format!("{SYSTEM_PYTHON} "), 1),
            exit_code: Some(0),
            outcomes: Vec::new(),
            output_tail: Vec::new(),
            duration_ms: None,
        },
        test_inventory: TestInventory { files: Vec::new() },
        reference: None,
        oracle: None,
        calls: None,
    }
}

#[test]
fn unavailable_pytest_module_is_unverified_instead_of_a_regression() {
    let directory = tempfile::tempdir().unwrap();
    let report = evaluate(
        directory.path(),
        &baseline("python3 -S -m pytest"),
        None,
        &Default::default(),
    );
    assert_eq!(report.status, "unverified");
    assert_eq!(report.current_exit_code, Some(1));
    assert_eq!(
        report.errors,
        ["test runner module `pytest` was unavailable"]
    );
    assert!(
        report
            .output_tail
            .iter()
            .any(|line| line.ends_with(": No module named pytest"))
    );
}

#[test]
fn missing_application_dependency_remains_a_regression() {
    let directory = tempfile::tempdir().unwrap();
    let report = evaluate(
        directory.path(),
        &baseline("python3 -c 'import upgrade_anything_missing_application_dependency'"),
        None,
        &Default::default(),
    );
    assert_eq!(report.status, "regression");
    assert_eq!(report.current_exit_code, Some(1));
    assert!(report.errors.is_empty());
}

#[test]
fn test_runner_failure_summaries_override_a_zero_exit_status() {
    let directory = tempfile::tempdir().unwrap();
    for summary in [
        "Test Suites: 20 failed, 7 passed, 27 total",
        "Tests:       258 failed, 49 passed, 307 total",
        "Snapshots:   1 failed, 1 total",
        "\\x1b[31mTests: \\x1b[0m1 failed, 1 total",
    ] {
        let command = format!("python3 -c 'print(\"{summary}\")'");
        let report = evaluate(
            directory.path(),
            &baseline(&command),
            None,
            &Default::default(),
        );
        assert_eq!(report.status, "regression", "{summary}");
        assert_eq!(report.current_exit_code, Some(0));
        assert_eq!(
            report.errors,
            ["test runner reported failures despite exit code 0"]
        );
    }
}

#[test]
fn zero_exit_failure_summaries_preserve_preexisting_failure_classification() {
    let directory = tempfile::tempdir().unwrap();
    let mut baseline = baseline("python3 -c 'print(\"Tests: 1 failed, 1 total\")'");
    baseline.test.output_tail = vec!["Tests: 1 failed, 1 total".to_owned()];
    let report = evaluate(directory.path(), &baseline, None, &Default::default());
    assert_eq!(report.status, "pre-existing-failure");
    assert_eq!(report.baseline_exit_code, Some(0));
    assert_eq!(report.current_exit_code, Some(0));
}

#[test]
fn zero_failure_counts_and_failure_words_outside_runner_summaries_are_not_failures() {
    let directory = tempfile::tempdir().unwrap();
    for output in [
        "Tests: 0 failed, 3 passed, 3 total",
        "Tests: 3 passed, 3 total",
        "logged fixture: Tests: 2 failed",
        "failed request was handled",
    ] {
        let command = format!("python3 -c 'print(\"{output}\")'");
        let report = evaluate(
            directory.path(),
            &baseline(&command),
            None,
            &Default::default(),
        );
        assert_eq!(report.status, "passed", "{output}");
        assert_eq!(report.current_exit_code, Some(0));
        assert!(report.errors.is_empty());
    }
}

#[test]
fn a_preexisting_failure_does_not_hide_a_new_failure_or_skip() {
    use crate::freeze::junit::TestOutcome;

    for outcome in ["failure", "skipped"] {
        let directory = tempfile::tempdir().unwrap();
        let script = format!(
            "import pathlib,sys\np=next(a.split('=',1)[1] for a in sys.argv if a.startswith('--junitxml='))\npathlib.Path(p).write_text('<testsuite><testcase name=\"old\"><failure/></testcase><testcase name=\"new\"><{outcome}/></testcase></testsuite>')\nsys.exit(1)\n"
        );
        std::fs::write(directory.path().join("runner.py"), script).unwrap();
        let mut baseline = baseline("python3 runner.py pytest");
        baseline.test.exit_code = Some(1);
        baseline.test.outcomes = vec![
            TestOutcome {
                name: "old".into(),
                outcome: "failed".into(),
            },
            TestOutcome {
                name: "new".into(),
                outcome: "passed".into(),
            },
        ];
        let report = evaluate(directory.path(), &baseline, None, &Default::default());
        assert_eq!(report.status, "regression", "{report:?}");
        assert_eq!(report.changed_tests, ["new"]);
        assert_eq!(report.baseline_test_count, Some(2));
        assert_eq!(report.current_test_count, Some(2));
    }
}

#[test]
fn missing_previously_recorded_test_outcomes_are_unverified() {
    use crate::freeze::junit::TestOutcome;

    let directory = tempfile::tempdir().unwrap();
    let mut baseline = baseline("python3 -c 'pass'");
    baseline.test.outcomes.push(TestOutcome {
        name: "previously-ran".into(),
        outcome: "passed".into(),
    });
    let report = evaluate(directory.path(), &baseline, None, &Default::default());
    assert_eq!(report.status, "unverified", "{report:?}");
    assert_eq!(report.baseline_test_count, Some(1));
    assert_eq!(report.current_test_count, None);
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.contains("previously-ran"))
    );
}

#[test]
fn gate_counts_use_runner_totals_when_junit_is_unavailable() {
    let directory = tempfile::tempdir().unwrap();
    let mut baseline = baseline("python3 -c 'print(\"# tests 7\")'");
    baseline.test.output_tail = vec!["# tests 5".into()];
    let report = evaluate(directory.path(), &baseline, None, &Default::default());
    assert_eq!(report.baseline_test_count, Some(5));
    assert_eq!(report.current_test_count, Some(7));
    let mut json = serde_json::to_value(report).unwrap();
    json.as_object_mut().unwrap().remove("baseline_test_count");
    json.as_object_mut().unwrap().remove("current_test_count");
    let old: crate::gate::TestReport = serde_json::from_value(json).unwrap();
    assert_eq!(old.baseline_test_count, None);
    assert_eq!(old.current_test_count, None);
}

#[test]
fn ava_counts_reach_the_gate_without_junit() {
    let directory = tempfile::tempdir().unwrap();
    let mut baseline = baseline(
        "python3 -c 'print(\"84 tests passed\\n1 known failure\\n2 tests skipped\\n3 tests todo\")'",
    );
    baseline.test.output_tail = vec!["84 tests passed".into()];
    let report = evaluate(directory.path(), &baseline, None, &Default::default());
    assert_eq!(report.status, "passed");
    assert_eq!(report.baseline_test_count, Some(84));
    assert_eq!(report.current_test_count, Some(90));
    assert!(report.errors.is_empty());
}

#[test]
fn ava_failure_summaries_cannot_hide_behind_a_zero_exit_status() {
    let directory = tempfile::tempdir().unwrap();
    for summary in ["1 test failed", "3 tests failed", "1 hook failed"] {
        let mut baseline = baseline(&format!("python3 -c 'print(\"{summary}\")'"));
        baseline.test.output_tail = vec!["84 tests passed".into()];
        let report = evaluate(directory.path(), &baseline, None, &Default::default());
        assert_eq!(report.status, "regression", "{summary}");
        assert_eq!(report.current_test_count, None);
        assert_eq!(
            report.errors,
            ["test runner reported failures despite exit code 0"]
        );
    }
    for summary in ["0 tests failed", "1 known failure", "logged 3 tests failed"] {
        let command = format!("python3 -c 'print(\"{summary}\")'");
        let report = evaluate(
            directory.path(),
            &baseline(&command),
            None,
            &Default::default(),
        );
        assert_eq!(report.status, "passed", "{summary}");
        assert!(report.errors.is_empty());
    }
}

#[test]
fn tap_spec_failures_cannot_hide_behind_a_zero_exit_status() {
    let directory = tempfile::tempdir().unwrap();
    for (summary, expected) in [
        ("0 passing (555.884ms)\\n31 failing", 31),
        ("389 passing (13s)\\n6 failing", 395),
    ] {
        let mut baseline = baseline(&format!("python3 -c 'print(\"{summary}\")'"));
        baseline.test.output_tail = vec!["400 passing (12s)".into()];
        let report = evaluate(directory.path(), &baseline, None, &Default::default());
        assert_eq!(report.status, "regression", "{report:?}");
        assert_eq!(report.baseline_test_count, Some(400));
        assert_eq!(report.current_test_count, Some(expected));
        assert_eq!(report.current_exit_code, Some(0));
        assert_eq!(
            report.errors,
            ["test runner reported failures despite exit code 0"]
        );
    }
    for summary in ["400 passing (12.45s)\\n0 failing", "logged 31 failing"] {
        let command = format!("python3 -c 'print(\"{summary}\")'");
        let report = evaluate(
            directory.path(),
            &baseline(&command),
            None,
            &Default::default(),
        );
        assert_eq!(report.status, "passed", "{report:?}");
        assert!(report.errors.is_empty());
    }
}
