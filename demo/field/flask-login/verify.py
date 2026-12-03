"""Check saved field evidence without network access or Flask installed."""

import hashlib
import json
from collections import Counter
from pathlib import Path


def read(root, name):
    return json.loads((root / name).read_text())


def verify_checksums(root):
    manifest = read(root, "checksums.json")
    assert manifest["schema"] == "upgrade-anything/field-checksums@1"
    actual = {path.name for path in root.iterdir() if path.is_file() and path.name != "checksums.json"}
    assert actual == set(manifest["files"]), "Evidence file set changed"
    for name, digest in sorted(manifest["files"].items()):
        assert hashlib.sha256((root / name).read_bytes()).hexdigest() == digest, name


def verify_replay(root):
    baseline = read(root, "baseline.json")
    assert len(baseline["test"]["outcomes"]) == 113
    assert all(test["outcome"] == "passed" for test in baseline["test"]["outcomes"])
    validation = baseline["calls"]["validation"]
    assert validation["schema"] == "upgrade-anything/call-replay@1"
    assert len(validation["results"]) == 114 and validation["errors"] == []
    assert sum(result["passed"] for result in validation["results"]) == 35
    assert len((root / "calls.jsonl").read_text().splitlines()) == 114
    for name, verdict in [("control-gate.json", "unverified"), ("gate.json", "needs-review")]:
        gate = read(root, name)
        assert gate["verdict"] == verdict
        assert gate["tests"]["status"] == "passed" and gate["tests"]["changed_tests"] == []
        assert gate["oracle"]["status"] == "clean"
        assert sum(target["passed"] for target in gate["oracle"]["targets"]) == 5
        assert gate["calls"]["status"] == "unverified"
        assert gate["calls"]["recorded"] == gate["calls"]["replayed"] == 114
        assert gate["calls"]["failing_calls"] == []
        assert "79 of 114" in gate["calls"]["errors"][0]
        assert gate["anti_cheat"]["errors"] == []
    gate = read(root, "gate.json")
    assert "116 passed" in "\n".join(gate["tests"]["output_tail"])
    assert Counter(finding["rule"] for finding in gate["anti_cheat"]["findings"]) == {
        "expected-test-value-edited": 4, "test-api-rewritten": 7,
    }
    assert all(finding["severity"] == "soft" for finding in gate["anti_cheat"]["findings"])
    assert read(root, "control-gate-before-fix.json")["verdict"] == "regression"


def main():
    root = Path(__file__).resolve().parent
    verify_checksums(root)
    verify_replay(root)
    before = read(root, "environment-baseline.json")
    after = read(root, "environment-upgraded.json")
    assert before["python"] == after["python"] == "3.10.19"
    changes = {name: [before["packages"].get(name), after["packages"].get(name)]
               for name in sorted(before["packages"].keys() | after["packages"].keys())
               if before["packages"].get(name) != after["packages"].get(name)}
    assert changes == {"flask": ["2.2.5", "3.0.3"], "werkzeug": ["2.2.3", "3.0.6"]}
    assert read(root, "behavior-baseline.json") == read(root, "behavior-upgraded.json")
    assert read(root, "scan-after.json")["coverage"] == {
        "uses": 22, "resolved": 22, "unresolved": 0, "parse_errors": 0,
    }
    assert read(root, "metadata.json")["original_tracked_files_unchanged"]
    assert read(root, "agent-exit.json")["exit"] == 124
    assert read(root, "run.json")["state"] == "failed:needs-review"
    print("Flask-Login evidence verified: 113 -> 116 tests; five exact cases; 35 reproducible/79 unverified calls; needs-review.")


if __name__ == "__main__":
    main()
