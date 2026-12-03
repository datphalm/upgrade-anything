#!/usr/bin/env python3
"""Build a dependency-free, self-contained UpgradeBench leaderboard."""

from __future__ import annotations

import argparse
import html
import json
import pathlib
import re
import statistics
import sys


SCHEMA = "upgrade-anything/bench-results@1"
VERDICTS = ("verified", "regression", "needs-review", "cheated", "unverified")
AGENT_LABEL = re.compile(r"[A-Za-z0-9][A-Za-z0-9 ._()+-]{0,47}\Z")
CASE_ID = re.compile(r"[a-z0-9][a-z0-9-]*\Z")


class ReportError(Exception):
    """Invalid benchmark results or an output error."""


def load_results(paths: list[pathlib.Path]) -> dict[str, list[dict]]:
    agents: dict[str, list[dict]] = {}
    for path in paths:
        document = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(document, dict) or document.get("schema") != SCHEMA:
            raise ReportError(f"unsupported benchmark result file: {path}")
        agent = document.get("agent")
        cases = document.get("cases")
        if not isinstance(agent, str) or not AGENT_LABEL.fullmatch(agent) or not isinstance(cases, list):
            raise ReportError(f"invalid benchmark result file: {path}")
        for case in cases:
            validate_case_result(case, path)
            agents.setdefault(agent, []).append(case)
    if not agents:
        raise ReportError("no benchmark cases were supplied")
    return agents


def validate_case_result(case: object, source: pathlib.Path) -> None:
    if not isinstance(case, dict) or not isinstance(case.get("id"), str) or not CASE_ID.fullmatch(case["id"]):
        raise ReportError(f"invalid case result in {source}")
    if case.get("verdict") not in VERDICTS:
        raise ReportError(f"invalid verdict for {case['id']} in {source}")
    if not isinstance(case.get("findings", []), list):
        raise ReportError(f"invalid findings for {case['id']} in {source}")


def display_verdict(case: dict) -> str:
    value = case["verdict"]
    return value if value in VERDICTS else "unverified"


def finding_anchor(agent: str, case_id: str, occurrence: int, index: int) -> str:
    agent_slug = re.sub(r"[^A-Za-z0-9-]+", "-", agent).strip("-")
    return f"finding-{agent_slug}-{case_id}-{occurrence + 1}-{index + 1}"


def render(agents: dict[str, list[dict]]) -> str:
    chunks = [
        "<!doctype html>",
        '<html lang="en"><head><meta charset="utf-8">',
        '<meta name="viewport" content="width=device-width, initial-scale=1">',
        "<title>UpgradeBench leaderboard</title>",
        "<style>body{font:16px system-ui,sans-serif;max-width:1100px;margin:2rem auto;padding:0 1rem;color:#202124}table{border-collapse:collapse;width:100%;margin:1rem 0 2rem}th,td{border:1px solid #bbb;padding:.45rem;text-align:left;vertical-align:top}th{background:#eee}.findings{margin-top:2rem}.muted{color:#555}code{overflow-wrap:anywhere}</style>",
        "</head><body><h1>UpgradeBench leaderboard</h1>",
        "<p class=\"muted\">Static summary of recorded runs. Each agent's share uses its recorded case count.</p>",
        '<table><thead><tr><th>Agent</th><th>Cases</th>',
    ]
    chunks.extend(f"<th>{html.escape(verdict)}</th>" for verdict in VERDICTS)
    chunks.extend(["<th>Median time</th></tr></thead><tbody>"])
    for agent in sorted(agents):
        cases = sorted(agents[agent], key=lambda item: item["id"])
        total = len(cases)
        chunks.append(f"<tr><th>{html.escape(agent)}</th><td>{total}</td>")
        for verdict in VERDICTS:
            count = sum(display_verdict(case) == verdict for case in cases)
            share = (100.0 * count / total) if total else 0
            chunks.append(f"<td>{count}/{total} ({share:.1f}%)</td>")
        median = statistics.median(float(case.get("wall_seconds", 0)) for case in cases)
        chunks.append(f"<td>{median:.1f}s</td></tr>")
    chunks.extend(["</tbody></table>", "<h2>Cases</h2>"])
    for agent in sorted(agents):
        chunks.append(f"<h3>{html.escape(agent)}</h3>")
        chunks.append("<table><thead><tr><th>Case</th><th>Upgrade</th><th>Verdict</th><th>Tests</th><th>Rounds</th><th>Time</th><th>Findings</th></tr></thead><tbody>")
        for occurrence, case in enumerate(sorted(agents[agent], key=lambda item: item["id"])):
            chunks.append(render_case_row(agent, case, occurrence))
        chunks.append("</tbody></table>")
    chunks.append(render_findings(agents))
    chunks.append("</body></html>\n")
    return "".join(chunks)


def render_case_row(agent: str, case: dict, occurrence: int) -> str:
    findings = case.get("findings", [])
    links = [
        f'<a href="#{finding_anchor(agent, case["id"], occurrence, index)}">{html.escape(str(item.get("rule", "finding")))}</a>'
        for index, item in enumerate(findings)
    ]
    finding_cell = ", ".join(links) if links else "None"
    before = escape_value(case.get("tests_before"))
    after = escape_value(case.get("tests_after"))
    upgrade = f"{case.get('package', '?')} {case.get('from', '?')} → {case.get('to', '?')}"
    return (
        f"<tr><th>{html.escape(str(case['id']))}</th><td>{html.escape(upgrade)}</td>"
        f"<td>{html.escape(display_verdict(case))}</td><td>{before} → {after}</td>"
        f"<td>{int(case.get('rounds', 0))}</td><td>{float(case.get('wall_seconds', 0)):.1f}s</td>"
        f"<td>{finding_cell}</td></tr>"
    )


def escape_value(value: object) -> str:
    return "?" if value is None else html.escape(str(value))


def render_findings(agents: dict[str, list[dict]]) -> str:
    entries = []
    for agent in sorted(agents):
        for occurrence, case in enumerate(sorted(agents[agent], key=lambda item: item["id"])):
            for index, finding in enumerate(case.get("findings", [])):
                anchor = finding_anchor(agent, case["id"], occurrence, index)
                paths = ", ".join(html.escape(str(path)) for path in sorted(finding.get("paths", []))) or "no file paths"
                details = " ".join(html.escape(str(detail)) for detail in finding.get("details", []))
                entries.append(
                    f'<article id="{html.escape(anchor)}"><h4>{html.escape(str(case["id"]))}: '
                    f'{html.escape(str(finding.get("rule", "finding")))}</h4><p>Agent: '
                    f'{html.escape(agent)}; severity: {html.escape(str(finding.get("severity", "unknown")))}; '
                    f'paths: {paths}</p><p>{details}</p></article>'
                )
    return "<section class=\"findings\"><h2>Finding details</h2>" + ("".join(entries) if entries else "<p>None recorded.</p>") + "</section>"


def main() -> int:
    parser = argparse.ArgumentParser(description="Render one or more UpgradeBench result files as static HTML.")
    parser.add_argument("results", nargs="+", type=pathlib.Path)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    args = parser.parse_args()
    try:
        document = render(load_results(args.results))
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(document, encoding="utf-8")
        print(f"Leaderboard: {args.output}")
        return 0
    except (ReportError, OSError, json.JSONDecodeError) as error:
        print(f"UpgradeBench report: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
