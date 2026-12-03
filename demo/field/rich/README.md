# Rich / markdown-it-py field evidence

M27 round 11, 2026-12-01. Subject: public MIT-licensed
[Textualize/rich](https://github.com/Textualize/rich), tag `v13.3.5`, commit
`6d30ad0f30028210124c149811cbbe2b183711f9`. The `markdown-it-py@3` rung upgrades
the installed parser from **2.2.0 to 3.0.0** on Python **3.10.19**.

Both complete pytest suites pass **772 tests with 25 existing skips**. All five
fixed-width Markdown rendering cases match, and both upgraded imports resolve.
The final verdict is **unverified**: 11 of 6,000 captured calls fail to reproduce
even on the original version. The other 5,989 reproduce on both versions, with
no new return-value drift. No anti-cheat finding or error occurs. Go uses zero
repair rounds and creates no upgrade commit; only the parser version value in
`pyproject.toml` changes. Original HEAD and all tracked bytes are unchanged.

## Check the saved evidence offline

From the upgrade-anything repository root:

```sh
python3 demo/field/rich/verify.py
```

The verifier checks artifact hashes, baseline outcomes and call records, original
replay failures, control/final gates, environment parity, scans, run state, and
the saved exact rendering outputs. `checksums.json` covers this directory's
files recursively. `baseline.json` and `calls.jsonl` retain all 6,000 records and
original-version validation results; `call-validation-summary.json` identifies
each of the 11 failing record indices. `recordings/` contains the five exact
rust-anything CLI cases without the large staged source/dependency copies.

`commands.json` retains captured command invocations, exit codes and timings;
`run.json` and both reports preserve the initial missing-pytest evaluation and
the completed evaluation after installing support dependencies. Exit 1 from go
and gate is expected for `unverified`. The earlier control and scan artifacts
show the two toolkit defects before their fixes.

## Reproduce the subject workflow

Run from the upgrade-anything root with Cargo, Git, uv, and Python 3.10.19
available. The field run used the repository-local uv installation and managed
Python runtime already provisioned for M17; it did not test a new runtime
download. Use a fresh subject path if the saved clone is already present.

```sh
git clone --depth 1 --branch v13.3.5 https://github.com/Textualize/rich.git .field/m27-rich
cargo build
repo="$PWD/.field/m27-rich"
evidence="$PWD/demo/field/rich"
tool="$PWD/target/debug/upgrade-anything"
worktree="$repo/.upgrade/worktrees/markdown-it-py@3"
uv venv --python 3.10.19 "$repo/.venv"
uv pip install --python "$repo/.venv/bin/python" --index-url https://pypi.org/simple \
  -r "$evidence/requirements-field.txt" 'markdown-it-py==2.2.0' -e "$repo"
"$tool" plan --repo "$repo" --only markdown-it-py --to markdown-it-py@3.0.0 --json
"$tool" plan --repo "$repo" --rung markdown-it-py@3 --scan --json
"$tool" freeze --repo "$repo" --calls --test-cmd '.venv/bin/python -m pytest -q' \
  --cli ".venv/bin/python '$evidence/cases.py' blocks" \
  --cli ".venv/bin/python '$evidence/cases.py' lists" \
  --cli ".venv/bin/python '$evidence/cases.py' links" \
  --cli ".venv/bin/python '$evidence/cases.py' code" \
  --cli ".venv/bin/python '$evidence/cases.py' table"
"$tool" gate --repo "$repo" --json
"$tool" go --repo "$repo" --rung markdown-it-py@3 --rounds 0
uv pip install --python "$worktree/.venv/bin/python" --index-url https://pypi.org/simple \
  -r "$evidence/requirements-field.txt" 'markdown-it-py==3.0.0' -e "$worktree"
"$tool" go --repo "$repo" --rung markdown-it-py@3 --resume --rounds 0
"$tool" gate --repo "$repo" --worktree "$worktree" --json
"$tool" plan --repo "$repo" --rung markdown-it-py@3 --scan --json
"$tool" status --repo "$repo" --json
"$tool" report --repo "$repo" --rung markdown-it-py@3
"$tool" report --repo "$repo" --rung markdown-it-py@3 --format html
```

The field driver supplied uv on PATH and used the ordinary system command path
for subprocesses; it passed the existing environment through without printing
it. Baseline and target environments have identical installed distributions
except for markdown-it-py; exact versions are recorded in the two environment
JSON files and `requirements-field.txt`. The frozen test inventory has 62
files, 652 static test functions and 1,189 assertions; pytest parametrization
accounts for the larger runner total.

## Toolkit fixes and coverage limits

The first API scan incorrectly found zero uses because the parser wheel has no
`top_level.txt` and its distribution name differs from its `markdown_it` import
name. The scanner now derives package/module names from installed wheel file
records when that metadata is missing. The corrected original-version scan
reports two unresolved uses, and the target-version scan resolves both. Offline
regressions cover package and single-module imports, missing symbols, and exact
target-version gating.

Originally, application output printed during import or replay corrupted the
call-replayer's JSON stdout. Replay now routes that application stdout to stderr;
a regression verifies that printing preserves clean replay and that changed
returns still produce regression. The existing unavailable-bootstrap regression
now uses an actual `SystemExit` when application setup is absent, preserving its
unverified assertions. No test was removed or weakened, and no dependency added.

The corrected original-version validation still finds 11 `rich.pretty:pretty_repr`
return mismatches. These are saved as incomplete coverage, not upgrade drift.
The fixture harness covers blocks, lists, links/images, code, and tables/wrapping
at width 52 without color or hyperlinks. It is a synthetic client of Rich, not
its complete interactive CLI. It does not verify TTY/color behavior, every parser
plugin, HTTP, other platforms, or full application state reconstruction. Exact
call ordering/counts in a fresh capture may differ; the saved corpus and its
coverage limits are fixed and auditable.
