import json
import pathlib
import subprocess
import tempfile
import unittest
from unittest import mock

import report
import run


ROOT = pathlib.Path(__file__).resolve().parent


class ManifestTests(unittest.TestCase):
    def test_checked_in_case_set_is_valid_and_has_eleven_unique_full_pins(self):
        cases = run.load_cases(ROOT / "rungs.json")

        self.assertEqual(len(cases), 11)
        self.assertEqual(len({case["id"] for case in cases}), 11)
        self.assertTrue(all(len(case["commit"]) == 40 for case in cases))
        self.assertEqual(cases[3]["cli"][-2:], ["node cli.js --help", "node cli.js --version"])
        self.assertIn("{port}", cases[4]["http"])

    def test_case_rejects_branch_names_and_non_github_sources(self):
        case = dict(run.load_cases(ROOT / "rungs.json")[0])
        case["commit"] = "main"
        with self.assertRaises(run.BenchError):
            run.validate_case(case)
        case["commit"] = "0" * 40
        case["repository"] = "file:///tmp/repository"
        with self.assertRaises(run.BenchError):
            run.validate_case(case)


class ResultTests(unittest.TestCase):
    def test_round_log_redaction_removes_agent_command_arguments(self):
        output = run.redact_agent_tokens("opencode run --model hidden-model --file TASK", "opencode run --model hidden-model --file {task}")

        self.assertNotIn("opencode", output)
        self.assertNotIn("hidden-model", output)

    def test_round_log_redaction_removes_identity_fields_and_build_metadata(self):
        output = run.redact_agent_tokens(
            "provider: hidden-vendor\nmodel_id=hidden-name\n> build · hidden-build-name\nnormal output\n",
            "agent {task}",
        )

        self.assertNotIn("hidden-vendor", output)
        self.assertNotIn("hidden-name", output)
        self.assertNotIn("hidden-build-name", output)
        self.assertIn("normal output", output)

    def test_report_counts_verdicts_and_links_findings(self):
        case = {
            "id": "sample-rung", "package": "lib", "from": "1.0", "to": "2.0",
            "verdict": "needs-review", "tests_before": 3, "tests_after": 4,
            "rounds": 1, "wall_seconds": 12.5,
            "findings": [{"rule": "expected-value-edited", "severity": "soft", "paths": ["test.js"], "details": ["review this change"]}],
        }
        page = report.render({"agent-1": [case]})

        self.assertIn("1/1 (100.0%)", page)
        self.assertIn('href="#finding-agent-1-sample-rung-1-1"', page)
        self.assertIn('id="finding-agent-1-sample-rung-1-1"', page)
        self.assertIn("Median time", page)

    def test_report_escapes_finding_details_and_keeps_agent_finding_anchors_unique(self):
        case = {
            "id": "same-case", "package": "lib", "from": "1", "to": "2",
            "verdict": "cheated", "findings": [{"rule": "rule", "details": ["<script>alert(1)</script>"]}],
        }
        page = report.render({"agent-1": [case], "agent-2": [case]})

        self.assertNotIn("<script>alert(1)</script>", page)
        self.assertIn("&lt;script&gt;alert(1)&lt;/script&gt;", page)
        self.assertEqual(page.count('id="finding-agent-1-same-case-1-1"'), 1)
        self.assertEqual(page.count('id="finding-agent-2-same-case-1-1"'), 1)

    def test_result_reader_preserves_gate_counts_rounds_and_findings(self):
        case = run.load_cases(ROOT / "rungs.json")[0]
        with tempfile.TemporaryDirectory() as temporary:
            repo = pathlib.Path(temporary)
            run_dir = repo / ".upgrade" / "runs"
            run_dir.mkdir(parents=True)
            record = {
                "rung": {"id": "express@5"}, "state": "failed:needs-review", "rounds_started": 2,
                "evaluations": [{"report": {
                    "verdict": "needs-review",
                    "tests": {"baseline_test_count": 49, "current_test_count": 49, "status": "passed"},
                    "anti_cheat": {"findings": [{"rule": "test-api-rewritten", "severity": "soft", "paths": ["test.js"], "details": []}]},
                }}],
            }
            (run_dir / "express@5.json").write_text(json.dumps(record), encoding="utf-8")
            result = run.load_run_records(repo, case, "baseline agent", 10.0, repo / "logs" / case["id"], "agent command")

        self.assertEqual(result["verdict"], "needs-review")
        self.assertEqual(result["tests_before"], 49)
        self.assertEqual(result["rounds"], 2)
        self.assertEqual(result["findings"][0]["rule"], "test-api-rewritten")

    def test_case_runner_checks_out_and_removes_local_fixture_and_redacts_saved_log(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            source = root / "source"
            source.mkdir()
            subprocess.run(["git", "init", "--quiet", str(source)], check=True)
            subprocess.run(["git", "-C", str(source), "config", "user.name", "Bench test"], check=True)
            subprocess.run(["git", "-C", str(source), "config", "user.email", "bench@example.invalid"], check=True)
            (source / "app.js").write_text("source fixture\n", encoding="utf-8")
            subprocess.run(["git", "-C", str(source), "add", "app.js"], check=True)
            subprocess.run(["git", "-C", str(source), "commit", "--quiet", "-m", "fixture"], check=True)
            commit = subprocess.run(["git", "-C", str(source), "rev-parse", "HEAD"], check=True, capture_output=True, text=True).stdout.strip()
            binary = root / "fake-upgrade-anything"
            binary.write_text(FAKE_UPGRADE, encoding="utf-8")
            binary.chmod(0o755)
            case = dict(run.load_cases(ROOT / "rungs.json")[0])
            case["repository"] = str(source)
            case["commit"] = commit
            log_root = root / "results" / "run-logs"
            created = []
            original_mkdtemp = run.tempfile.mkdtemp

            def remember_tempdir(*args, **kwargs):
                directory = original_mkdtemp(*args, **kwargs)
                created.append(pathlib.Path(directory))
                return directory

            agent = "opencode run --model private-model {task}"
            with mock.patch.object(run.tempfile, "mkdtemp", side_effect=remember_tempdir):
                result = run.run_case(case, str(binary), agent, "baseline agent", 1, 30, log_root, ROOT)

            self.assertEqual(result["verdict"], "verified")
            self.assertEqual(result["tests_before"], 49)
            self.assertFalse(created[0].exists())
            saved_log = (log_root / "cors-express-5" / "express@5-round-1.log").read_text(encoding="utf-8")
            self.assertNotIn("private-model", saved_log)
            self.assertNotIn("\t", saved_log)
            self.assertNotRegex(saved_log, r" +\n")
            self.assertEqual(result["agent_round_logs"], ["cors-express-5/express@5-round-1.log"])


FAKE_UPGRADE = '''#!/usr/bin/env python3
import json
import pathlib
import sys

arguments = sys.argv[1:]
repository = pathlib.Path(arguments[arguments.index("--repo") + 1])
state = repository / ".upgrade"
if arguments[0] == "freeze":
    path = state / "baseline" / "baseline.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps({"test": {"exit_code": 0}}), encoding="utf-8")
elif arguments[0] == "up":
    state.mkdir(exist_ok=True)
    (state / "plan.json").write_text(json.dumps({"rungs": [{"query": {"name": "express"}, "from": "4.16.3", "to": "5.1.0"}]}), encoding="utf-8")
    runs = state / "runs"
    runs.mkdir(exist_ok=True)
    report = {
        "verdict": "verified",
        "tests": {"status": "passed", "baseline_test_count": 49, "current_test_count": 49},
        "anti_cheat": {"findings": []},
    }
    record = {"rung": {"id": "express@5"}, "rounds_started": 1, "evaluations": [{"report": report}]}
    (runs / "express@5.json").write_text(json.dumps(record), encoding="utf-8")
    (runs / "express@5-round-1.log").write_text("opencode --model private-model completed\\n  \\tindented  \\n", encoding="utf-8")
'''


if __name__ == "__main__":
    unittest.main()
