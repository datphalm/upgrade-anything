# Jinja / MarkupSafe field evidence

M27 field round 16, 2026-12-01. Public BSD-3-Clause `pallets/jinja` release
`3.0.3` (`2a48dd898d72f1a119ee923996e70aa43da04ea4`) upgrades installed
MarkupSafe **2.1.5 → 3.0.3** on managed Python **3.10.19**.

The final standalone gate is **verified**: the complete 831-test suite remains
unchanged, the target scan resolves all 29 MarkupSafe uses, and the verified
branch changes only `setup.py` at commit `385802b`.

## Reproduction

From the upgrade-anything repository root, with Cargo, Git, Python, uv and an
OpenCode provider available:

```sh
cargo build --offline
git clone --depth 1 --branch 3.0.3 https://github.com/pallets/jinja .field/jinja-repro
uv venv --python 3.10.19 .field/jinja-repro/.venv
uv pip install --python .field/jinja-repro/.venv/bin/python \
  'Jinja2==3.0.3' 'MarkupSafe==2.1.5' 'setuptools==58.5.3' \
  -r .field/jinja-repro/requirements/tests.txt
.field/jinja-repro/.venv/bin/python -m pytest -q
target/debug/upgrade-anything plan --repo .field/jinja-repro \
  --only markupsafe --to markupsafe@3.0.3 --json
target/debug/upgrade-anything plan --repo .field/jinja-repro \
  --rung markupsafe@3 --scan --json
target/debug/upgrade-anything freeze --repo .field/jinja-repro \
  --test-cmd '.venv/bin/python -m pytest -q'
target/debug/upgrade-anything go --repo .field/jinja-repro \
  --rung markupsafe@3 --rounds 1 --agent 'opencode run --model <model> --file {task}'
target/debug/upgrade-anything gate --repo .field/jinja-repro \
  --worktree .field/jinja-repro/.upgrade/worktrees/markupsafe@3 --json
target/debug/upgrade-anything status --repo .field/jinja-repro --json
target/debug/upgrade-anything report --repo .field/jinja-repro \
  --rung markupsafe@3 --format md
```

The recorded run first reached `unverified` because the fresh upgrade
worktree did not have pytest. A bounded continuation installed the frozen test
dependencies and resumed the same rung; it completed the suite and committed
the one-line manifest bump. No test, assertion, or configuration was changed.

## Saved evidence and limits

`plan.json`, `scan.json`, `baseline.json`, `baseline-junit.xml`, `run.json`,
`gate.json`, `status.json`, `report.md`, `report.html`, `upgrade.diff`, and
`release-notes.json` preserve the field results. `LICENSE.jinja` retains the
upstream license. This round recorded no CLI, HTTP, or Python-call behavior;
other interpreters, platforms, and MarkupSafe call patterns remain unverified.
