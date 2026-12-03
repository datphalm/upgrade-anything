"""Verify the saved Rich evidence offline, without installing Rich."""

import hashlib
import json
from collections import Counter
from pathlib import Path


def read(root, name):
    return json.loads((root / name).read_text())


def verify_checksums(root):
    manifest = read(root, "checksums.json")
    assert manifest["schema"] == "upgrade-anything/field-checksums@1"
    actual = {path.relative_to(root).as_posix() for path in root.rglob("*")
              if path.is_file() and path.name != "checksums.json"}
    assert actual == set(manifest["files"]), "Evidence file set changed"
    for name, digest in sorted(manifest["files"].items()):
        assert hashlib.sha256((root / name).read_bytes()).hexdigest() == digest, name


def verify_calls(root, baseline):
    records = [json.loads(line) for line in (root / "calls.jsonl").read_text().splitlines()]
    validation = baseline["calls"]["validation"]
    results = validation["results"]
    assert validation["errors"] == []
    assert len(records) == len(results) == baseline["calls"]["recorded"] == 6000
    assert all(record["function"] == result["function"] for record, result in zip(records, results))
    failures = [dict(index=index, **result) for index, result in enumerate(results)
                if not result["passed"]]
    summary = read(root, "call-validation-summary.json")
    assert summary["original_version_failures"] == failures
    assert summary["reproducible"] == sum(result["passed"] for result in results) == 5989
    assert len(failures) == 11 and all(result["function"] == "rich.pretty:pretty_repr" for result in failures)
    assert not baseline["calls"]["truncated"]


def verify_gates(root):
    for name in ["control-gate.json", "gate.json"]:
        gate = read(root, name)
        assert gate["verdict"] == "unverified"
        assert gate["tests"]["status"] == "passed" and gate["tests"]["changed_tests"] == []
        assert gate["tests"]["errors"] == []
        assert "772 passed, 25 skipped" in "\n".join(gate["tests"]["output_tail"])
        assert gate["oracle"]["status"] == "clean" and gate["oracle"]["errors"] == []
        assert len(gate["oracle"]["targets"]) == 5
        assert all(target["passed"] == target["total"] == 1 for target in gate["oracle"]["targets"])
        assert gate["calls"]["status"] == "unverified" and gate["calls"]["failing_calls"] == []
        assert gate["calls"]["recorded"] == gate["calls"]["replayed"] == 6000
        assert "11 of 6000" in gate["calls"]["errors"][0]
        assert gate["anti_cheat"] == {"status": "clean", "findings": [], "errors": []}
    initial = read(root, "control-gate-before-fix.json")
    assert initial["calls"]["replayed"] == 0
    assert "parsing Python call replay results" in initial["calls"]["errors"][0]
    run = read(root, "run.json")
    assert run["state"] == "failed:unverified" and run["rounds_started"] == 0
    assert run["evaluations"][0]["report"]["tests"]["status"] == "unverified"
    assert run["evaluations"][-1]["report"]["tests"]["status"] == "passed"


def verify_behavior(root):
    before = read(root, "behavior-baseline.json")
    assert before == read(root, "behavior-upgraded.json")
    names = ["blocks", "lists", "links", "code", "table"]
    assert set(before["cases"]) == set(names)
    for index, name in enumerate(names, 1):
        directory = f"recordings/cli-{index:03}"
        assert read(root, f"{directory}/exact-command.stdout") == before["cases"][name]
        assert (root / directory / "exact-command.stderr").read_bytes() == b""
    packages = [read(root, f"environment-{name}.json") for name in ["baseline", "upgraded"]]
    assert packages[0]["python"] == packages[1]["python"] == "3.10.19"
    before, after = (package["packages"] for package in packages)
    changes = {name: [before.get(name), after.get(name)] for name in sorted(before.keys() | after.keys())
               if before.get(name) != after.get(name)}
    assert changes == {"markdown-it-py": ["2.2.0", "3.0.0"]}


def main():
    root = Path(__file__).resolve().parent
    verify_checksums(root)
    baseline = read(root, "baseline.json")
    assert Counter(test["outcome"] for test in baseline["test"]["outcomes"]) == {"passed": 772, "skipped": 25}
    verify_calls(root, baseline)
    verify_gates(root)
    verify_behavior(root)
    assert read(root, "scan-before-fix.json")["coverage"]["uses"] == 0
    assert read(root, "scan-before.json")["coverage"] == {"uses": 2, "resolved": 0, "unresolved": 2, "parse_errors": 0}
    assert read(root, "scan-after.json")["coverage"] == {"uses": 2, "resolved": 2, "unresolved": 0, "parse_errors": 0}
    metadata = read(root, "metadata.json")
    assert metadata["original_tracked_files_unchanged"] and metadata["non_target_packages_unchanged"]
    assert metadata["changed_files"] == ["pyproject.toml"] and not metadata["upgrade_committed"]
    assert metadata["original_commit"] == metadata["upgraded_head"] == read(root, "original-source.json")["head"]
    print("Rich evidence verified: 772 tests, 25 existing skips; five exact cases; 5,989 reproducible/11 unverified calls; unverified.")


if __name__ == "__main__":
    main()
