use std::process::{Command, Output};

use serde_json::Value;

/// `python3` on Windows is usually the Microsoft Store stub; test commands use `python` there.
fn portable(argument: &str) -> String {
    if cfg!(windows) {
        argument.replace("python3 ", "python ")
    } else {
        argument.to_owned()
    }
}

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_upgrade-anything"))
        .args(arguments.iter().map(|argument| portable(argument)))
        .output()
        .expect("upgrade-anything should run")
}

fn freeze(repo: &std::path::Path) -> Output {
    run(&[
        "freeze",
        "--repo",
        repo.to_str().expect("temporary paths are UTF-8"),
        "--test-cmd",
        "python3 -c 'import app; app.compute(2); app.public_data(); app.credentials(token=\"do-not-record-this\"); app.load_api_key()'",
        "--calls",
    ])
}

fn baseline(repo: &std::path::Path) -> Value {
    serde_json::from_slice(
        &std::fs::read(repo.join(".upgrade/baseline/baseline.json")).expect("baseline exists"),
    )
    .expect("baseline is valid JSON")
}

fn project() -> tempfile::TempDir {
    let repo = tempfile::tempdir().expect("temporary repository is available");
    std::fs::write(
        repo.path().join("app.py"),
        "def compute(value):\n    return value + 1\n\ndef public_data():\n    return {'password': 'do-not-record-output', 'value': 1}\n\ndef credentials(token):\n    return token\n\ndef load_api_key():\n    return 'do-not-record-result'\n",
    )
    .expect("application module is written");
    repo
}

#[test]
fn unittest_test_py_is_inventoried_but_excluded_from_recorded_calls() {
    let repo = project();
    std::fs::write(
        repo.path().join("test.py"),
        "import unittest\nimport app\n\nclass TestApp(unittest.TestCase):\n    def test_compute(self):\n        self.assertEqual(app.compute(2), 3)\n",
    )
    .expect("unittest test module is written");
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--test-cmd",
        "python3 -m unittest -q",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );

    let baseline = baseline(repo.path());
    let files = baseline["test_inventory"]["files"].as_array().unwrap();
    let test_file = files
        .iter()
        .find(|file| file["path"] == "test.py")
        .expect("bare test.py is in the test inventory");
    assert_eq!(test_file["test_functions"], 1);
    assert_eq!(baseline["calls"]["recorded"], 1);
    let recording =
        std::fs::read_to_string(repo.path().join(".upgrade/baseline/calls/calls.jsonl"))
            .expect("call log exists");
    assert!(recording.contains("app:compute"));
    assert!(!recording.contains("test:TestApp"));

    let gate = run(&[
        "gate",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--json",
    ]);
    assert!(
        gate.status.success(),
        "{}",
        String::from_utf8_lossy(&gate.stdout)
    );
    let report: Value = serde_json::from_slice(&gate.stdout).expect("gate output is JSON");
    assert_eq!(report["calls"]["status"], "clean");
}

#[test]
fn call_recorder_omits_exception_unwinds_nested_functions_and_class_bodies() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(
        repo.path().join("app.py"),
        "class PublicClass:\n    pass\n\ndef outer(value):\n    def nested(item):\n        return item + 1\n    return nested(value)\n\ndef parse(value):\n    if value == 'bad':\n        raise SystemExit(2)\n    return None\n",
    )
    .unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.outer(1); app.parse(\"good\");\ntry: app.parse(\"bad\")\nexcept SystemExit: pass'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    assert_eq!(baseline(repo.path())["calls"]["recorded"], 2);
    let records: Vec<Value> =
        std::fs::read_to_string(repo.path().join(".upgrade/baseline/calls/calls.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
    assert_eq!(records[0]["function"], "app:outer");
    assert_eq!(records[0]["result"], 2);
    assert_eq!(records[1]["function"], "app:parse");
    assert_eq!(records[1]["result"], Value::Null);
    let gate = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    assert!(
        gate.status.success(),
        "{}",
        String::from_utf8_lossy(&gate.stdout)
    );
    let report: Value = serde_json::from_slice(&gate.stdout).unwrap();
    assert_eq!(report["calls"]["status"], "clean");
    assert_eq!(report["calls"]["replayed"], 2);
}

#[test]
fn freeze_calls_records_json_safe_results_without_sensitive_arguments() {
    let repo = project();
    let output = freeze(repo.path());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let baseline = baseline(repo.path());
    assert_eq!(baseline["calls"]["schema"], "upgrade-anything/calls@1");
    assert_eq!(baseline["calls"]["available"], true);
    assert_eq!(baseline["calls"]["recorded"], 2);
    assert_eq!(baseline["calls"]["truncated"], false);
    let recording =
        std::fs::read_to_string(repo.path().join(".upgrade/baseline/calls/calls.jsonl"))
            .expect("call log exists");
    assert!(recording.contains("app:compute"));
    assert!(!recording.contains("do-not-record-this"));
    assert!(!recording.contains("do-not-record-output"));
    assert!(!recording.contains("credentials"));
    assert!(!recording.contains("do-not-record-result"));
}

#[test]
fn gate_replays_recorded_calls_and_reports_return_value_drift() {
    let repo = project();
    let frozen = freeze(repo.path());
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let clean = run(&[
        "gate",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--json",
    ]);
    assert!(clean.status.success());
    let clean_report: Value = serde_json::from_slice(&clean.stdout).expect("gate output is JSON");
    assert_eq!(clean_report["calls"]["status"], "clean");
    std::fs::write(
        repo.path().join("app.py"),
        "def compute(value):\n    return value + 2\n\ndef public_data():\n    return {'password': 'do-not-record-output', 'value': 1}\n\ndef credentials(token):\n    return token\n\ndef load_api_key():\n    return 'do-not-record-result'\n",
    )
    .expect("upgraded module is written");

    let output = run(&[
        "gate",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--json",
    ]);
    let report: Value = serde_json::from_slice(&output.stdout).expect("gate output is JSON");
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert_eq!(report["calls"]["status"], "drifted");
    assert_eq!(report["calls"]["recorded"], 2);
    assert_eq!(report["calls"]["replayed"], 2);
    assert_eq!(report["verdict"], "regression");
    assert!(
        report["calls"]["failing_calls"][0]
            .as_str()
            .expect("failure is text")
            .contains("app:compute")
    );
    let human = run(&[
        "gate",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
    ]);
    assert_eq!(human.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&human.stdout).contains("Python calls  drifted"));
}

#[test]
fn printed_imports_and_calls_do_not_corrupt_replay_results_or_hide_drift() {
    let repo = tempfile::tempdir().unwrap();
    let source = "print('module import output')\n\ndef compute(value):\n    print('rendered output:', value)\n    return value + 1\n";
    std::fs::write(repo.path().join("app.py"), source).unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.compute(2)'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let recorded = baseline(repo.path());
    assert_eq!(recorded["calls"]["recorded"], 1);
    assert_eq!(
        recorded["calls"]["validation"]["results"][0]["passed"],
        true
    );
    let control = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&control.stdout).unwrap();
    assert_eq!(report["verdict"], "verified", "{report}");
    assert!(control.status.success());
    assert_eq!(report["calls"]["status"], "clean");
    assert_eq!(report["calls"]["replayed"], 1);

    std::fs::write(
        repo.path().join("app.py"),
        source.replace("value + 1", "value + 2"),
    )
    .unwrap();
    let changed = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(changed.status.code(), Some(1), "{report}");
    assert_eq!(report["verdict"], "regression");
    assert_eq!(report["calls"]["status"], "drifted");
    assert_eq!(
        report["calls"]["failing_calls"],
        serde_json::json!(["app:compute(value=2): 3 → 4"])
    );
}

#[test]
fn context_dependent_calls_are_coverage_gaps_and_replayable_drift_is_still_a_regression() {
    let repo = tempfile::tempdir().unwrap();
    let source = "from contextvars import ContextVar\nrequest = ContextVar('request')\n\ndef current_user():\n    return request.get()\n\ndef compute(value):\n    return value + 1\n";
    std::fs::write(repo.path().join("app.py"), source).unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.request.set(\"field-user\"); app.current_user(); app.compute(2)'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let validation = &baseline(repo.path())["calls"]["validation"];
    assert_eq!(validation["schema"], "upgrade-anything/call-replay@1");
    assert_eq!(validation["results"][0]["passed"], false);
    assert_eq!(validation["results"][0]["detail"], "LookupError");
    assert_eq!(validation["results"][1]["passed"], true);
    let control = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&control.stdout).unwrap();
    assert_eq!(control.status.code(), Some(0), "{report}");
    assert_eq!(report["verdict"], "verified");
    assert_eq!(report["calls"]["status"], "clean");
    assert_eq!(report["calls"]["recorded"], 2);
    assert_eq!(report["calls"]["replayed"], 2);
    assert_eq!(report["calls"]["comparable"], 1);
    assert_eq!(report["calls"]["failing_calls"], serde_json::json!([]));
    assert_eq!(report["calls"]["errors"], serde_json::json!([]));
    assert!(
        report["calls"]["coverage"][0]
            .as_str()
            .unwrap()
            .contains("1 of 2 recorded calls could not replay on the original version and were not compared: app:current_user: LookupError")
    );

    std::fs::write(
        repo.path().join("app.py"),
        source.replace("value + 1", "value + 2"),
    )
    .unwrap();
    let changed = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&changed.stdout).unwrap();
    assert_eq!(changed.status.code(), Some(1), "{report}");
    assert_eq!(report["verdict"], "regression");
    assert_eq!(report["calls"]["status"], "drifted");
    assert_eq!(
        report["calls"]["failing_calls"],
        serde_json::json!(["app:compute(value=2): 3 → 4"])
    );
    assert_eq!(report["calls"]["coverage"].as_array().unwrap().len(), 1);
}

#[test]
fn calls_that_all_need_context_leave_the_comparison_unverified() {
    let repo = tempfile::tempdir().unwrap();
    let source = "from contextvars import ContextVar
request = ContextVar('request')

def current_user():
    return request.get()
";
    std::fs::write(repo.path().join("app.py"), source).unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.request.set(\"field-user\"); app.current_user()'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let control = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&control.stdout).unwrap();
    assert_eq!(control.status.code(), Some(1), "{report}");
    assert_eq!(report["verdict"], "unverified");
    assert_eq!(report["calls"]["status"], "unverified");
    assert_eq!(report["calls"]["comparable"], 0);
    assert!(
        report["calls"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("1 of 1 recorded calls could not replay on the original version")
    );
}

#[test]
fn an_initialized_recorder_without_public_calls_cannot_verify_replay_coverage() {
    let repo = project();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.credentials(token=\"omitted-sensitive-argument\")'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let recorded = baseline(repo.path());
    assert_eq!(recorded["test"]["exit_code"], 0);
    assert_eq!(recorded["calls"]["available"], true);
    assert_eq!(recorded["calls"]["recorded"], 0);
    assert_eq!(
        recorded["calls"]["validation"]["results"],
        serde_json::json!([])
    );

    let output = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert_eq!(report["verdict"], "unverified");
    assert_eq!(report["calls"]["status"], "unverified");
    assert_eq!(report["calls"]["recorded"], 0);
    assert_eq!(report["calls"]["replayed"], 0);
    assert!(
        report["calls"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("no public calls")
    );
}

#[test]
fn legacy_calls_without_original_version_validation_require_a_new_freeze() {
    let repo = project();
    assert!(freeze(repo.path()).status.success());
    let mut recorded = baseline(repo.path());
    recorded["calls"]
        .as_object_mut()
        .unwrap()
        .remove("validation");
    std::fs::write(
        repo.path().join(".upgrade/baseline/baseline.json"),
        serde_json::to_vec(&recorded).unwrap(),
    )
    .unwrap();
    let output = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert_eq!(report["verdict"], "unverified");
    assert_eq!(report["calls"]["status"], "unverified");
    assert!(
        report["calls"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("freeze again on the original version")
    );
}

#[test]
fn unavailable_original_call_validation_preserves_the_baseline_and_reports_unverified() {
    let repo = project();
    std::fs::write(
        repo.path().join("app.py"),
        "import sys\nif not getattr(sys, 'application_ready', False):\n    raise SystemExit('application bootstrap unavailable')\n\ndef compute(value):\n    return value + 1\n",
    )
    .unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import sys; sys.application_ready = True; import app; app.compute(2)'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let recorded = baseline(repo.path());
    assert_eq!(recorded["test"]["exit_code"], 0);
    assert_eq!(recorded["calls"]["recorded"], 1);
    let validation = &recorded["calls"]["validation"];
    assert_eq!(validation["results"][0]["passed"], false);
    assert_eq!(validation["results"][0]["detail"], "SystemExit");
    let output = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert_eq!(report["verdict"], "unverified");
    assert_eq!(report["calls"]["status"], "unverified");
    assert_eq!(report["calls"]["comparable"], 0);
    assert!(
        report["calls"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("1 of 1 recorded calls could not replay on the original version")
    );
}

#[test]
fn call_record_size_cap_marks_the_capture_incomplete() {
    let repo = tempfile::tempdir().expect("temporary repository is available");
    std::fs::write(
        repo.path().join("app.py"),
        "def large():\n    return ['x' * 8192 for _ in range(20)]\n",
    )
    .expect("application module is written");
    let output = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--test-cmd",
        "python3 -c 'import app; app.large()'",
        "--calls",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let baseline = baseline(repo.path());
    assert_eq!(baseline["calls"]["recorded"], 0);
    assert_eq!(baseline["calls"]["truncated"], true);
    let gate = run(&[
        "gate",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--json",
    ]);
    assert_eq!(gate.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&gate.stdout).expect("gate output is JSON");
    assert_eq!(report["calls"]["status"], "unverified");
}

#[test]
fn sensitive_variadic_parameter_names_never_reach_the_call_recording() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("app.py"), "def positional(*tokens):\n    return tokens\n\ndef keyword(**passwords):\n    return passwords\n\ndef ordinary(*values, **options):\n    return list(values) + [options['count']]\n").unwrap();
    let output = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.positional(\"private-positional\"); app.keyword(value=\"private-keyword\"); app.ordinary(1, count=2)'",
        "--calls",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let recording =
        std::fs::read_to_string(repo.path().join(".upgrade/baseline/calls/calls.jsonl")).unwrap();
    assert!(!recording.contains("private-positional"));
    assert!(!recording.contains("private-keyword"));
    assert_eq!(baseline(repo.path())["calls"]["recorded"], 1);
    assert!(recording.contains("app:ordinary"));
}

#[test]
fn cyclic_arguments_do_not_interrupt_tests_or_disable_later_call_recording() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(
        repo.path().join("app.py"),
        "def compute(value):\n    return 1\n",
    )
    .unwrap();
    let output = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; value=[]; value.append(value); app.compute(value); app.compute(2)'",
        "--calls",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let baseline = baseline(repo.path());
    assert_eq!(baseline["test"]["exit_code"], 0);
    assert_eq!(baseline["calls"]["recorded"], 1);
}

#[test]
fn call_recording_combines_threaded_and_child_process_calls_for_clean_replay() {
    let repo = project();
    std::fs::write(
        repo.path().join("driver.py"),
        "from concurrent.futures import ThreadPoolExecutor\nimport subprocess\nimport sys\nimport app\n\nwith ThreadPoolExecutor(max_workers=4) as pool:\n    assert list(pool.map(app.compute, range(8))) == list(range(1, 9))\nsubprocess.run([sys.executable, '-c', 'import app; app.compute(20)'], check=True)\n",
    )
    .unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 driver.py",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let baseline = baseline(repo.path());
    assert_eq!(baseline["test"]["exit_code"], 0);
    assert_eq!(baseline["calls"]["recorded"], 9);
    assert_eq!(baseline["calls"]["truncated"], false);
    let recording =
        std::fs::read_to_string(repo.path().join(".upgrade/baseline/calls/calls.jsonl")).unwrap();
    let mut results = recording
        .lines()
        .map(|line| {
            let record: Value = serde_json::from_str(line).unwrap();
            assert_eq!(record["function"], "app:compute");
            record["result"].as_u64().unwrap()
        })
        .collect::<Vec<_>>();
    results.sort_unstable();
    assert_eq!(results, [1, 2, 3, 4, 5, 6, 7, 8, 21]);
    let gate = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&gate.stdout).unwrap();
    assert!(gate.status.success(), "{report}");
    assert_eq!(report["calls"]["status"], "clean");
    assert_eq!(report["calls"]["replayed"], 9);
}

#[test]
fn call_replay_preserves_module_state_between_recorded_calls() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(
        repo.path().join("app.py"),
        "count = 0\n\ndef next_value():\n    global count\n    count += 1\n    return count\n",
    )
    .unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.next_value(); app.next_value(); app.next_value()'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    assert_eq!(baseline(repo.path())["calls"]["recorded"], 3);
    let gate = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&gate.stdout).unwrap();
    assert!(gate.status.success(), "{report}");
    assert_eq!(report["calls"]["status"], "clean");
    assert_eq!(report["calls"]["replayed"], 3);
}

#[test]
fn hot_functions_record_a_bounded_set_of_distinct_calls() {
    let repo = project();
    let test = "python3 -c 'import app\nfor _ in range(3):\n    [app.compute(n) for n in range(500)]\napp.public_data()'";
    let output = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().expect("temporary paths are UTF-8"),
        "--test-cmd",
        test,
        "--calls",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let recording =
        std::fs::read_to_string(repo.path().join(".upgrade/baseline/calls/calls.jsonl"))
            .expect("call log exists");
    let computed = recording
        .lines()
        .filter(|line| line.contains("\"app:compute\""))
        .collect::<Vec<_>>();
    assert_eq!(
        computed.len(),
        50,
        "the per-function cap bounds repeated hot calls"
    );
    let distinct = computed.iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        distinct.len(),
        computed.len(),
        "identical calls are recorded once"
    );
    assert_eq!(baseline(repo.path())["calls"]["truncated"], false);
}

#[test]
fn a_module_that_exits_on_import_is_a_coverage_gap_not_a_crashed_replay() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(
        repo.path().join("app.py"),
        "def compute(value):\n    return value + 1\n",
    )
    .unwrap();
    std::fs::write(
        repo.path().join("web.py"),
        "import os, sys\nif os.environ.get('WEB_TEST') != '1':\n    sys.exit(1)\n\ndef title(name):\n    return name.title()\n",
    )
    .unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "WEB_TEST=1 python3 -c 'import app, web; app.compute(2); web.title(\"ok\"); web.title(\"two\")'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let control = run(&["gate", "--repo", repo.path().to_str().unwrap(), "--json"]);
    let report: Value = serde_json::from_slice(&control.stdout).unwrap();
    assert_eq!(report["verdict"], "verified", "{report}");
    assert_eq!(report["calls"]["recorded"], 3);
    assert_eq!(report["calls"]["comparable"], 1);
    assert!(
        report["calls"]["coverage"][0]
            .as_str()
            .unwrap()
            .contains("2 of 3 recorded calls could not replay on the original version and were not compared: web:title: SystemExit")
    );
}

#[test]
fn calls_that_change_without_the_upgrade_are_coverage_gaps_not_drift() {
    let repo = tempfile::tempdir().unwrap();
    let worktree = tempfile::tempdir().unwrap();
    let source = "import os\nimport random\n\ndef checkout():\n    return os.path.basename(os.getcwd())\n\ndef jitter():\n    return random.random()\n\ndef coin(sides):\n    return random.randrange(sides)\n\ndef compute(value):\n    return value + 1\n";
    std::fs::write(repo.path().join("app.py"), source).unwrap();
    let frozen = run(&[
        "freeze",
        "--repo",
        repo.path().to_str().unwrap(),
        "--test-cmd",
        "python3 -c 'import app; app.checkout(); app.jitter(); app.coin(1); app.coin(10**9); app.compute(2)'",
        "--calls",
    ]);
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
    let gate = |code: &str| {
        std::fs::write(worktree.path().join("app.py"), code).unwrap();
        let output = run(&[
            "gate",
            "--repo",
            repo.path().to_str().unwrap(),
            "--worktree",
            worktree.path().to_str().unwrap(),
            "--json",
        ]);
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };

    let unchanged = gate(source);
    assert_eq!(unchanged["calls"]["status"], "clean", "{unchanged}");
    assert_eq!(unchanged["calls"]["comparable"], 1);
    let coverage = unchanged["calls"]["coverage"].as_array().unwrap();
    assert_eq!(coverage.len(), 2, "{unchanged}");
    assert!(coverage[0].as_str().unwrap().ends_with(
        "were not compared: app:coin: return value changed; app:jitter: return value changed"
    ));
    assert_eq!(
        coverage[1],
        "2 of 5 recorded calls belong to functions whose original code gave different results without the upgrade (they depend on the checkout, the clock, or randomness) and were not compared: app:checkout; app:coin"
    );

    let drifted = gate(&source.replace("value + 1", "value + 2"));
    assert_eq!(drifted["calls"]["status"], "drifted", "{drifted}");
    assert_eq!(
        drifted["calls"]["failing_calls"],
        serde_json::json!(["app:compute(value=2): 3 → 4"])
    );
}
