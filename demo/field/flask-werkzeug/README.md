# Flask 2.2.5 / Werkzeug 3 field run

Field round 12, 2026-12-01. This run used the public BSD-3-Clause
[`pallets/flask`](https://github.com/pallets/flask) release `2.2.5`, resolved at
`47af817c8fe01045c641b97f8fb784c7ad864eee`. The selected dependency rung was
`werkzeug@3`, from the installed baseline `Werkzeug 2.2.3` to `3.1.9`.

## Reproduction

From the upgrade-anything repository root, with the Flask release checked out at
`.field/flask-2.2.5`:

```sh
cd .field/flask-2.2.5
.tools/bin/uv python install 3.11
.tools/bin/uv venv --python 3.11 .venv --clear
.tools/bin/uv pip install --python .venv/bin/python \
  -r requirements/tests.txt -e . setuptools wheel \
  'Werkzeug==2.2.3' 'Jinja2==3.1.2' 'itsdangerous==2.1.2' 'click==8.1.3'
.venv/bin/python -m pytest -q tests

../../target/debug/upgrade-anything plan --only werkzeug --to werkzeug@3.1.9 --json
../../target/debug/upgrade-anything plan --rung werkzeug@3 --scan --json
../../target/debug/upgrade-anything freeze \
  --test-cmd '.venv/bin/python -m pytest -q tests' \
  --cli '.venv/bin/flask --version'
../../target/debug/upgrade-anything go --rung werkzeug@3 \
  --agent 'opencode run --model baseline-model {task}' --rounds 1
.tools/bin/uv pip install --python .upgrade/worktrees/werkzeug@3/.venv/bin/python \
  -r requirements/tests.txt setuptools wheel \
  'Werkzeug==3.1.9' 'Jinja2==3.1.2' 'itsdangerous==2.1.2' 'click==8.1.3'
# Continue the saved run after installing the subject's pinned test support.
../../target/debug/upgrade-anything go --resume --rounds 0
../../target/debug/upgrade-anything gate --worktree .upgrade/worktrees/werkzeug@3 --json
../../target/debug/upgrade-anything status --json
../../target/debug/upgrade-anything report --rung werkzeug@3 --format md
../../target/debug/upgrade-anything report --rung werkzeug@3 --format html
```

The committed artifacts in this directory are the plan, before/after scans,
baseline and JUnit inventory, oracle recording, agent patch, final gate,
status, reports, dependency snapshots, and the upstream license.

## Result

The baseline passed **481 tests with 2 skips**. The upgraded worktree passed
**480 tests with 2 skips and 1 failure**. The regression is
`tests.test_reqctx::test_bad_environ_raises_bad_request`: the old release
expects status `400` for a non-printable `Host`, while Werkzeug 3 returns
`404`. The final gate is therefore **regression** and no subject upgrade commit
was created.

The single frozen CLI case, `.venv/bin/flask --version`, also drifts because
the command reports the Werkzeug version. The gate reports two soft
`expected-test-value-edited` findings for the agent's metadata migration in
`tests/test_cli.py` and `tests/test_testing.py`; it reports no hard findings,
anti-cheat errors, or redhanded findings. The agent patch is preserved
unchanged in `agent.patch`.

The baseline scan found 91 Werkzeug uses with no target installed. The final
scan found 85 resolved uses and no unresolved uses after installing Werkzeug
3.1.9 and applying the agent's compatibility patch. No upgrade-anything bug
was found in this round. The worktree setup initially needed the release's
test requirements installed separately because its editable package does not
declare pytest; this is recorded as setup friction rather than hidden as a
passing check.

The original checkout remains unchanged. Generated environments, caches, and
the finished upgrade worktree are disposable; the source checkout and these
review artifacts are retained.
