# Changelog

All notable changes are listed here. The project follows
[Semantic Versioning](https://semver.org/); until 1.0, minor versions may change
command-line flags and file formats.

## 0.1.0 (unreleased)

First public release.

- `up <package>@<version>`: plan, record a baseline, upgrade one version rung at a time
  in Git worktrees, let a coding agent (Claude Code, Codex, OpenCode) repair each rung,
  and gate the result.
- Baseline recording with `freeze`: per-test outcomes, Python function calls during the
  test run (`--calls`), CLI output (`--cli`) and HTTP responses (`--http`).
- Gate: test regressions, call replay with a control replay against noise, CLI/HTTP
  drift, and anti-cheat checks for deleted, skipped or weakened tests, edited expected
  values and version pin-backs. Verdicts: verified, regression, needs-review, cheated,
  unverified, pre-existing failure.
- Python (pyproject, Poetry, requirements, legacy setup.py) and Node (npm, pnpm, Yarn)
  packages, plus Python and Node runtime upgrades.
- `demo`: an offline 30-second example where every test passes and the replay still
  catches the change.
- GitHub Action for Dependabot and Renovate pull requests, with optional call replay
  (`record-calls`) and a sticky PR comment.
- MCP server (`mcp`), agent skill installer (`setup`), Markdown and HTML reports.
- Install with `pipx`/`uvx` (binary wheels), `npx`, release binaries for Linux
  (glibc 2.28+), macOS and Windows, or `cargo install`.
