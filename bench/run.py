#!/usr/bin/env python3
"""Run UpgradeBench cases using only the Python standard library."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import pathlib
import re
import shlex
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time
import urllib.parse


SCHEMA = "upgrade-anything/bench-rungs@1"
RESULT_SCHEMA = "upgrade-anything/bench-results@1"
COMMIT_PATTERN = re.compile(r"[0-9a-fA-F]{40}\Z")
CASE_ID_PATTERN = re.compile(r"[a-z0-9][a-z0-9-]*\Z")
AGENT_LABEL_PATTERN = re.compile(r"[A-Za-z0-9][A-Za-z0-9 ._()+-]{0,47}\Z")
IDENTITY_FIELD = re.compile(r"(?i)\b(?:model(?:[\s_-]+(?:name|id))?|provider(?:[\s_-]+(?:name|id))?)\s*[:=·]\s*['\"]?([^\s'\"`]+)")
MODEL_FAMILY = re.compile(r"(?i)\b(?:gpt|claude|gemini|llama|deepseek|mistral|command-r|o[134])[-_.][A-Za-z0-9][A-Za-z0-9._-]*\b")
PROVIDER_NAME = re.compile(r"(?i)\b(?:openai|anthropic|cohere|mistral|deepseek|xai|google-ai|meta-ai)\b")
BUILD_METADATA = re.compile(r"(?im)^\s*>?\s*build\s*[·:]\s*.*$")
VERDICTS = {"verified", "regression", "needs-review", "cheated", "unverified"}


class BenchError(Exception):
    """A case setup or execution failure suitable for a result record."""


def load_cases(path: pathlib.Path) -> list[dict]:
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("schema") != SCHEMA:
        raise BenchError(f"unsupported benchmark manifest: {path}")
    cases = data.get("cases")
    if not isinstance(cases, list) or not cases:
        raise BenchError("benchmark manifest must contain cases")
    identifiers = set()
    for case in cases:
        validate_case(case)
        if case["id"] in identifiers:
            raise BenchError(f"duplicate benchmark case id: {case['id']}")
        identifiers.add(case["id"])
    return cases


def validate_case(case: object) -> None:
    if not isinstance(case, dict):
        raise BenchError("each benchmark case must be an object")
    required = ("id", "repository", "commit", "ecosystem", "package", "from", "to", "test_command")
    if any(not isinstance(case.get(key), str) or not case[key].strip() for key in required):
        raise BenchError("case requires non-empty id, repository, commit, ecosystem, package, from, to, and test_command")
    if not CASE_ID_PATTERN.fullmatch(case["id"]):
        raise BenchError(f"invalid case id: {case['id']}")
    if not COMMIT_PATTERN.fullmatch(case["commit"]):
        raise BenchError(f"case {case['id']} must pin a full 40-character commit")
    parsed = urllib.parse.urlsplit(case["repository"])
    if parsed.scheme != "https" or parsed.hostname != "github.com" or parsed.username or parsed.password:
        raise BenchError(f"case {case['id']} repository must be a public HTTPS GitHub URL")
    if case["ecosystem"] not in {"python", "node"}:
        raise BenchError(f"case {case['id']} has an unsupported ecosystem")
    setup = case.get("setup", [])
    if not isinstance(setup, list) or any(not valid_argv(command) for command in setup):
        raise BenchError(f"case {case['id']} setup must be a list of argument arrays")
    cli = case.get("cli", [])
    if not isinstance(cli, list) or any(not isinstance(command, str) or not command.strip() for command in cli):
        raise BenchError(f"case {case['id']} cli must be a list of commands")
    http_command = case.get("http")
    if http_command is not None and (not isinstance(http_command, str) or not http_command.strip()):
        raise BenchError(f"case {case['id']} http must be a non-empty command or null")


def valid_argv(value: object) -> bool:
    return isinstance(value, list) and bool(value) and all(isinstance(part, str) and part for part in value)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Run UpgradeBench cases for one agent command.")
    parser.add_argument("--agent", required=True, help="upgrade-anything agent command containing {task}")
    parser.add_argument("--agent-label", default="baseline agent", help="leaderboard label, for example 'Claude Code (Haiku)'")
    parser.add_argument("--binary", default="upgrade-anything", help="upgrade-anything executable")
    parser.add_argument("--cases", type=pathlib.Path, default=pathlib.Path(__file__).with_name("rungs.json"))
    parser.add_argument("--case", action="append", default=[], help="case id to run; repeatable")
    parser.add_argument("--max-cases", type=int, default=20)
    parser.add_argument("--deadline-seconds", type=int, default=1200, help="wall-clock deadline per case")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--output", type=pathlib.Path, help="result JSON path (defaults under bench/results/internal)")
    args = parser.parse_args()
    if not AGENT_LABEL_PATTERN.fullmatch(args.agent_label):
        parser.error("agent label must be 1-48 letters, digits, spaces or ._()+-")
    if args.max_cases < 1 or args.deadline_seconds < 1 or args.rounds < 0:
        parser.error("max-cases/deadline-seconds must be positive and rounds cannot be negative")
    if "{task}" not in args.agent:
        parser.error("agent command must contain {task}")
    return args


def executable(path_or_name: str) -> str:
    resolved = shutil.which(path_or_name)
    if not resolved:
        raise BenchError(f"executable not found: {path_or_name}")
    return str(pathlib.Path(resolved).resolve())


def program(argv: list[str]) -> list[str]:
    # Windows cannot start `npm` and similar `.cmd` shims by their bare name.
    resolved = shutil.which(argv[0]) if os.name == "nt" else None
    return [resolved or argv[0], *argv[1:]]


def run_process(argv: list[str], cwd: pathlib.Path, timeout: float, log_prefix: pathlib.Path) -> int:
    stdout_path = log_prefix.with_suffix(".stdout")
    stderr_path = log_prefix.with_suffix(".stderr")
    with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
        process = subprocess.Popen(
            program(argv),
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            stdout=stdout,
            stderr=stderr,
            start_new_session=(os.name == "posix"),
        )
        try:
            return process.wait(timeout=max(timeout, 0.01))
        except subprocess.TimeoutExpired:
            stop_process(process)
            return 124


def stop_process(process: subprocess.Popen) -> None:
    if process.poll() is not None:
        return
    if os.name == "posix":
        try:
            os.killpg(process.pid, signal.SIGTERM)
            process.wait(timeout=3)
            return
        except (ProcessLookupError, subprocess.TimeoutExpired):
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                return
    else:
        # `kill` stops only the direct child; test runners leave workers holding files.
        subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"], capture_output=True)
        if process.poll() is None:
            process.kill()
    process.wait()


def remaining(started: float, deadline: int) -> float:
    return deadline - (time.monotonic() - started)


def run_checked(argv: list[str], cwd: pathlib.Path, started: float, deadline: int, logs: pathlib.Path) -> None:
    seconds = remaining(started, deadline)
    if seconds <= 0:
        raise BenchError("per-case deadline expired")
    exit_code = run_process(argv, cwd, seconds, logs)
    if exit_code == 124:
        raise BenchError("per-case deadline expired")
    if exit_code != 0:
        raise BenchError(f"{pathlib.Path(argv[0]).name} exited with status {exit_code}")


def clone_case(case: dict, destination: pathlib.Path, started: float, deadline: int, logs: pathlib.Path) -> None:
    # Keep upstream line endings so tests and recorded output match on Windows.
    run_checked(["git", "-c", "core.autocrlf=false", "clone", "--quiet", "--no-checkout", case["repository"], str(destination)], destination.parent, started, deadline, logs)
    run_checked(["git", "config", "core.autocrlf", "false"], destination, started, deadline, logs)
    run_checked(["git", "checkout", "--quiet", "--detach", case["commit"]], destination, started, deadline, logs)
    checked_out = run_capture(["git", "rev-parse", "HEAD"], destination, remaining(started, deadline))
    if checked_out.lower() != case["commit"].lower():
        raise BenchError(f"checkout did not match pinned commit for {case['id']}")


def prepare_case(case: dict, repo: pathlib.Path, binary: str, bench_root: pathlib.Path, started: float, deadline: int, logs: pathlib.Path) -> None:
    for index, command in enumerate(case.get("setup", [])):
        run_checked(command, repo, started, deadline, logs.with_name(f"setup-{index}"))
    dirty = run_capture(["git", "status", "--porcelain", "--untracked-files=no"], repo, remaining(started, deadline))
    if dirty:
        raise BenchError("setup changed tracked repository files")
    freeze = [binary, "freeze", "--repo", str(repo), "--test-cmd", case["test_command"], "--force"]
    for command in case.get("cli", []):
        freeze.extend(["--cli", command])
    if case.get("http"):
        freeze.extend(["--http", http_command(case["http"], repo, bench_root)])
    run_checked(freeze, repo, started, deadline, logs.with_name("freeze"))
    baseline = json.loads((repo / ".upgrade" / "baseline" / "baseline.json").read_text(encoding="utf-8"))
    if baseline.get("test", {}).get("exit_code") != 0:
        raise BenchError("frozen baseline test command did not pass")


def http_command(template: str, repo: pathlib.Path, bench_root: pathlib.Path) -> str:
    return template.format(bench_root=shlex.quote(str(bench_root)), repo=shlex.quote(str(repo)), port="{port}")


def run_capture(argv: list[str], cwd: pathlib.Path, timeout: float) -> str:
    try:
        result = subprocess.run(
            program(argv),
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            check=True,
            timeout=max(timeout, 0.01),
        )
    except subprocess.TimeoutExpired as error:
        raise BenchError("per-case deadline expired") from error
    except subprocess.CalledProcessError as error:
        raise BenchError(f"{pathlib.Path(argv[0]).name} exited with status {error.returncode}") from error
    return result.stdout.strip()


def redact_agent_tokens(text: str, agent_command: str) -> str:
    try:
        arguments = shlex.split(agent_command)
    except ValueError:
        arguments = re.split(r"\s+", agent_command)
    tokens = [token for token in arguments if len(token) >= 5]
    for token in sorted(set(tokens), key=len, reverse=True):
        text = text.replace(token, "[agent-argument]")
    text = BUILD_METADATA.sub("[agent metadata redacted]", text)
    text = IDENTITY_FIELD.sub(lambda match: match.group(0).replace(match.group(1), "[redacted]"), text)
    text = MODEL_FAMILY.sub("[model]", text)
    text = PROVIDER_NAME.sub("[provider]", text)
    return text


def copy_round_logs(repo: pathlib.Path, output_dir: pathlib.Path, agent_command: str) -> list[str]:
    source = repo / ".upgrade" / "runs"
    copied = []
    if not source.exists():
        return copied
    for log in sorted(source.glob("*-round-*.log")):
        target = output_dir / log.name
        target.parent.mkdir(parents=True, exist_ok=True)
        content = redact_agent_tokens(log.read_text(encoding="utf-8", errors="replace"), agent_command)
        lines = [line.rstrip() for line in content.expandtabs(4).splitlines()]
        content = "\n".join(lines) + ("\n" if content.endswith(("\n", "\r")) else "")
        target.write_text(content, encoding="utf-8")
        copied.append(str(target.relative_to(output_dir.parent)))
    return copied


def gate_findings(report: dict) -> list[dict]:
    findings = []
    anti_cheat = report.get("anti_cheat") or {}
    for item in anti_cheat.get("findings", []):
        findings.append({
            "rule": str(item.get("rule", "unknown")),
            "severity": str(item.get("severity", "unknown")),
            "paths": sorted(set(map(str, item.get("paths", [])))),
            "details": list(map(str, item.get("details", []))),
        })
    tests = report.get("tests") or {}
    if tests.get("status") in {"regression", "unverified", "pre-existing-failure"}:
        findings.append({"rule": f"tests-{tests['status']}", "severity": "blocking", "paths": [], "details": list(map(str, tests.get("errors", [])))})
    oracle = report.get("oracle") or {}
    if oracle.get("status") in {"drifted", "unverified"}:
        findings.append({"rule": f"oracle-{oracle['status']}", "severity": "blocking", "paths": [], "details": list(map(str, oracle.get("errors", [])))})
    return sorted(findings, key=lambda item: (item["rule"], item["paths"]))


def load_run_records(repo: pathlib.Path, case: dict, label: str, elapsed: float, log_dir: pathlib.Path, agent_command: str) -> dict:
    run_dir = repo / ".upgrade" / "runs"
    run_files = sorted(run_dir.glob("*.json")) if run_dir.exists() else []
    records = []
    for path in run_files:
        record = json.loads(path.read_text(encoding="utf-8"))
        evaluations = record.get("evaluations", [])
        report = evaluations[-1].get("report", {}) if evaluations else {}
        tests = report.get("tests", {})
        records.append({
            "rung": record.get("rung", {}).get("id", path.stem),
            "verdict": report.get("verdict", "unverified"),
            "rounds": int(record.get("rounds_started", 0)),
            "tests_before": tests.get("baseline_test_count"),
            "tests_after": tests.get("current_test_count"),
            "findings": gate_findings(report),
        })
    log_paths = copy_round_logs(repo, log_dir, agent_command)
    terminal = next((item for item in records if item["verdict"] != "verified"), records[-1] if records else None)
    if terminal is None:
        verdict = "unverified"
        error = "no rung evaluation was saved"
    else:
        verdict = terminal["verdict"] if terminal["verdict"] in VERDICTS else "unverified"
        error = None
    return {
        "id": case["id"],
        "ecosystem": case["ecosystem"],
        "package": case["package"],
        "from": case["from"],
        "to": case["to"],
        "source_commit": case["commit"].lower(),
        "verdict": verdict,
        "tests_before": terminal.get("tests_before") if terminal else None,
        "tests_after": terminal.get("tests_after") if terminal else None,
        "findings": terminal.get("findings", []) if terminal else [],
        "rounds": sum(item["rounds"] for item in records),
        "wall_seconds": round(elapsed, 3),
        "rungs": records,
        "agent_round_logs": log_paths,
        "error": error,
        "agent": label,
    }


def verify_plan(repo: pathlib.Path, case: dict) -> None:
    path = repo / ".upgrade" / "plan.json"
    plan = json.loads(path.read_text(encoding="utf-8"))
    rungs = [
        rung for rung in plan.get("rungs", [])
        if str(rung.get("query", {}).get("name", "")).lower() == case["package"].lower()
    ]
    if not rungs:
        raise BenchError("upgrade plan contains no rung for the selected package")
    if rungs[0].get("from") != case["from"] or rungs[-1].get("to") != case["to"]:
        raise BenchError("planned from/to versions do not match the pinned field case")


def run_case(case: dict, binary: str, agent: str, label: str, rounds: int, deadline: int, log_root: pathlib.Path, bench_root: pathlib.Path) -> dict:
    started = time.monotonic()
    case_logs = log_root / case["id"]
    case_logs.mkdir(parents=True, exist_ok=True)
    # `remove_tree` handles read-only Git objects and long Windows paths; a cleanup
    # failure must never replace the case result.
    scratch = pathlib.Path(tempfile.mkdtemp(prefix=f"upgrade-bench-{case['id']}-"))
    repo = scratch / "repo"
    process_logs = scratch / "process-logs"
    process_logs.mkdir()
    try:
        clone_case(case, repo, started, deadline, process_logs / "clone")
        prepare_case(case, repo, binary, bench_root, started, deadline, process_logs / "prepare")
        agent_minutes = max(1, int((remaining(started, deadline) + 59) // 60))
        command = [binary, "up", f"{case['package']}@{case['to']}", "--repo", str(repo), "--agent", agent, "--rounds", str(rounds), "--agent-timeout", str(agent_minutes)]
        exit_code = run_process(command, repo, remaining(started, deadline), process_logs / "up")
        if exit_code == 124:
            error = "per-case deadline expired"
        elif exit_code != 0:
            error = f"upgrade-anything up exited with status {exit_code}"
        else:
            error = None
        result = load_run_records(repo, case, label, time.monotonic() - started, case_logs, agent)
        try:
            verify_plan(repo, case)
        except (BenchError, OSError, ValueError, json.JSONDecodeError) as plan_error:
            result["verdict"] = "unverified"
            result["error"] = str(plan_error)
            result["findings"].append({
                "rule": "benchmark-plan-mismatch", "severity": "blocking",
                "paths": [], "details": [str(plan_error)],
            })
        if error and result["verdict"] == "unverified":
            result["error"] = error
        return result
    except (BenchError, OSError, ValueError, json.JSONDecodeError) as error:
        return failed_result(case, label, time.monotonic() - started, str(error))
    finally:
        remove_tree(scratch)


def remove_tree(path: pathlib.Path) -> None:
    """Best-effort cleanup that never replaces a case result with a cleanup error."""
    def make_writable(function, target, _error):
        os.chmod(target, stat.S_IWRITE)
        function(target)

    long_prefix = "\\\\?\\"  # lets Windows APIs pass the 260-character path limit
    if os.name == "nt" and not str(path).startswith(long_prefix):
        path = pathlib.Path(long_prefix + str(path.resolve()))
    for attempt in range(5):
        try:
            if sys.version_info >= (3, 12):
                shutil.rmtree(path, onexc=make_writable)
            else:
                shutil.rmtree(path, onerror=make_writable)
            return
        except FileNotFoundError:
            return
        except OSError as error:
            # Windows releases handles of just-stopped processes a moment later.
            if attempt == 4:
                print(f"UpgradeBench: could not remove {path}: {error}", file=sys.stderr)
            time.sleep(2)


def failed_result(case: dict, label: str, elapsed: float, error: str) -> dict:
    return {
        "id": case["id"], "ecosystem": case["ecosystem"], "package": case["package"],
        "from": case["from"], "to": case["to"], "source_commit": case["commit"].lower(),
        "verdict": "unverified", "tests_before": None, "tests_after": None,
        "findings": [{"rule": "benchmark-execution", "severity": "blocking", "paths": [], "details": [error]}],
        "rounds": 0, "wall_seconds": round(elapsed, 3), "rungs": [], "agent_round_logs": [],
        "error": error, "agent": label,
    }


def output_path(path: pathlib.Path | None, root: pathlib.Path) -> pathlib.Path:
    if path:
        return path.resolve()
    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    return root / "results" / "internal" / f"run-{stamp}.json"


def write_results(path: pathlib.Path, label: str, results: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    document = {
        "schema": RESULT_SCHEMA,
        "agent": label,
        "created_at": dt.datetime.now(dt.timezone.utc).isoformat(),
        "cases": sorted(results, key=lambda item: item["id"]),
    }
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(document, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    temporary.replace(path)


def main() -> int:
    args = parse_args()
    root = pathlib.Path(__file__).resolve().parent
    try:
        cases = load_cases(args.cases.resolve())
        selected = [case for case in cases if not args.case or case["id"] in set(args.case)]
        unknown = sorted(set(args.case) - {case["id"] for case in cases})
        if unknown:
            raise BenchError(f"unknown case id(s): {', '.join(unknown)}")
        if not selected:
            raise BenchError("no cases selected")
        if len(selected) > args.max_cases:
            raise BenchError(f"selected {len(selected)} cases, above --max-cases {args.max_cases}")
        binary = executable(args.binary)
        result_file = output_path(args.output, root)
        log_root = result_file.with_suffix("").with_name(result_file.stem + "-logs")
        all_results = []
        for case in selected:
            print(f"[{case['id']}] clone, baseline, and upgrade (deadline {args.deadline_seconds}s)", flush=True)
            result = run_case(case, binary, args.agent, args.agent_label, args.rounds, args.deadline_seconds, log_root, root)
            all_results.append(result)
            print(f"[{case['id']}] {result['verdict']} in {result['wall_seconds']:.1f}s; {result['rounds']} repair round(s)", flush=True)
        write_results(result_file, args.agent_label, all_results)
        print(f"Results: {result_file}")
        print(f"Round logs: {log_root}")
        return 0
    except (BenchError, OSError, json.JSONDecodeError) as error:
        print(f"UpgradeBench: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
