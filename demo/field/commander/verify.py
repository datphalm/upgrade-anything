"""Verify the saved Commander Node runtime evidence without network or Node."""

import hashlib
import json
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


def verify_gate(root, name):
    gate = read(root, name)
    assert gate["schema"] == "upgrade-anything/gate@1"
    assert gate["verdict"] == "verified"
    assert gate["tests"]["status"] == "passed"
    assert gate["tests"]["baseline_exit_code"] == gate["tests"]["current_exit_code"] == 0
    assert gate["tests"]["changed_tests"] == gate["tests"]["errors"] == []
    output = "\n".join(gate["tests"]["output_tail"])
    assert "102 passed, 102 total" in output and "1112 passed, 1112 total" in output
    assert gate["oracle"]["status"] == "clean" and not gate["oracle"]["drifted"]
    assert len(gate["oracle"]["targets"]) == 5 and gate["oracle"]["errors"] == []
    for target in gate["oracle"]["targets"]:
        assert target["passed"] == target["total"] == 1 and target["failing_cases"] == []
    assert gate["anti_cheat"]["status"] == "clean"
    assert gate["anti_cheat"]["findings"] == gate["anti_cheat"]["errors"] == []
    assert gate["calls"] is None
    assert gate["advisory"]["redhanded"]["finding_count"] == 0


def verify_environment(root):
    before = read(root, "environment-baseline.json")
    after = read(root, "environment-upgraded.json")
    assert before["node"] == "v18.20.8" and after["node"] == "v20.20.0"
    for field in ["direct", "locked", "installed"]:
        assert before[field] == after[field], field
    for name, version in before["installed"].items():
        assert version is None or version == before["locked"][name], name
    assert read(root, "behavior-baseline.json") == read(root, "behavior-upgraded.json")
    behavior = read(root, "behavior-baseline.json")["cases"]
    assert len(behavior) == 5 and all(case["exit"] == 0 and not case["stderr"] for case in behavior)


def verify_run(root):
    metadata = read(root, "metadata.json")
    assert metadata["original_commit"] == "970ecae402b253de691e6a9066fea22f38fe7431"
    assert metadata["upgrade_commit"] == "9d98a764ab4e89c64f0ba6f57861aaaea532bb74"
    assert metadata["original_head_unchanged"] and metadata["original_tracked_files_unchanged"]
    assert metadata["changed_files"] == ["package-lock.json", "package.json"]
    assert metadata["upgrade_tracked_status"] == ""
    plan = read(root, "plan.json")
    assert len(plan["rungs"]) == 1
    rung = plan["rungs"][0]
    assert (rung["id"], rung["from"], rung["to"]) == ("node@20", "18.20.8", "20.20.0")
    baseline = read(root, "baseline.json")
    assert baseline["test"]["command"] == metadata["test_command"]
    assert baseline["test"]["exit_code"] == 0
    assert len(baseline["oracle"]["targets"]) == 5
    commands = read(root, "commands.json")["commands"]
    for name in ["plan", "freeze", "control-gate", "go", "gate", "status", "report", "report-html"]:
        assert commands[name]["exit"] == 0, name
    for name in ["scan-before", "scan-after"]:
        assert commands[name]["exit"] == 1
        assert (root / f"{name}.txt").read_text().strip() == "runtime rungs have no package usage scan"
    run = read(root, "run.json")
    assert run["state"] == "verified" and run["rounds_started"] == 0


def main():
    root = Path(__file__).resolve().parent
    verify_checksums(root)
    verify_gate(root, "control-gate.json")
    verify_gate(root, "gate.json")
    verify_environment(root)
    verify_run(root)
    print("Commander evidence verified: Node 18.20.8 -> 20.20.0; 1,112 tests and five CLI cases; verified.")


if __name__ == "__main__":
    main()
