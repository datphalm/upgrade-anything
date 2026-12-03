# yamllint / pathspec field evidence

M27 field round 14, 2026-12-01. Public GPL-3.0-or-later `adrienverge/yamllint`
release `v1.36.0` (`d5b6c4a6ae74d21065dbd40e2805e584ff06e483`) upgrades
`pathspec` from `0.12.1` to `1.1.1`. The repository contains 15,004 tracked
Python lines and 416 collected tests (413 passed, 3 skipped). The final recheck
uses the same uv-provisioned Python 3.10.19 and identical installed distributions
on both sides except `pathspec`; see `environment-baseline.json` and
`environment-upgraded.json`.

## Reproduction

From the upgrade-anything repository root, using a fresh subject clone and an
existing uv-provisioned Python 3.10.19 inside `.field/`. Set `FIELD_UV` and
`FIELD_PYTHON` to your repository-local tools; the paths below are those used
for the final recheck. A built `target/debug/upgrade-anything` is required.
This recipe replays the exact saved migration without another model request:

```sh
FIELD_UV="$PWD/.field/m17-tools/bin/uv"
FIELD_PYTHON="$PWD/.field/python/cpython-3.10.19-linux-x86_64-gnu/bin/python3.10"
export PATH="$(dirname "$FIELD_UV"):$PATH"
git clone --depth 1 --branch v1.36.0 https://github.com/adrienverge/yamllint.git .field/yamllint
"$FIELD_UV" venv --python "$FIELD_PYTHON" .field/yamllint/.venv
"$FIELD_UV" pip install --python .field/yamllint/.venv/bin/python \
  -r demo/field/yamllint/support-requirements.txt pathspec==0.12.1 -e .field/yamllint
.field/yamllint/.venv/bin/python -m pytest -q
target/debug/upgrade-anything plan --repo .field/yamllint --only pathspec --to pathspec@1.1.1 --json
target/debug/upgrade-anything freeze --repo .field/yamllint --test-cmd '.venv/bin/python -m pytest -q' \
  --cli '.venv/bin/yamllint --version' --cli '.venv/bin/yamllint --help'
target/debug/upgrade-anything gate --repo .field/yamllint --json
# This preparation run is expected to exit nonzero before the repair.
target/debug/upgrade-anything go --repo .field/yamllint --next --rounds 0
"$FIELD_UV" pip install --python .field/yamllint/.upgrade/worktrees/pathspec@1/.venv/bin/python \
  -r demo/field/yamllint/support-requirements.txt
git -C .field/yamllint/.upgrade/worktrees/pathspec@1 apply --include=yamllint/config.py \
  "$PWD/demo/field/yamllint/upgrade.diff"
target/debug/upgrade-anything plan --repo .field/yamllint --rung pathspec@1 --scan --json
GIT_AUTHOR_NAME='upgrade-anything field' GIT_AUTHOR_EMAIL='field@example.invalid' \
GIT_COMMITTER_NAME='upgrade-anything field' GIT_COMMITTER_EMAIL='field@example.invalid' \
target/debug/upgrade-anything go --repo .field/yamllint --rung pathspec@1 --resume --rounds 0
target/debug/upgrade-anything gate --repo .field/yamllint \
  --worktree .field/yamllint/.upgrade/worktrees/pathspec@1 --json
target/debug/upgrade-anything status --repo .field/yamllint --json
target/debug/upgrade-anything report --repo .field/yamllint --rung pathspec@1 --format md
target/debug/upgrade-anything report --repo .field/yamllint --rung pathspec@1 --format html
```

The original run used one ordinary OpenCode repair round with `agent.sh`:
`--agent 'sh /absolute/path/to/demo/field/yamllint/agent.sh {task}' --rounds 1`.
To repeat the agent experiment instead of replaying its patch, install the
support requirements in the prepared worktree, omit `git apply`, and resume
with those agent options and your configured OpenCode provider. Agent output
and resulting commit hashes may differ on a new run.

The real agent changed only `pyproject.toml` and `yamllint/config.py`, adapting
pathspec's removed string-pattern API to `GitIgnoreSpecPattern`. The final
verified branch is `upgrade-anything/pathspec@1` at commit `b8b5cb8`; the
standalone gate and post-resume gate both report `verified`, with 416 tests,
two stable CLI cases, no anti-cheat findings, and no advisory findings.

The first freeze used three targets, including two shell-pipeline probes;
`initial-invalid/run.json` retains their two mismatches after the tests passed.
The earlier notes attributed those mismatches to sandbox paths. The raw failed
pipeline outputs were not preserved, so that diagnosis cannot be independently
checked from the bundle; its lone stdout file is the successful version probe.
The final recheck re-froze the original version with stable version/help probes,
and both its unchanged control and the upgraded gate pass. Their complete
recorded stdout, stderr and exit expectations are retained under `recordings/`.

An audit of the carried-over evidence also found PyYAML 6.0.3/6.0.4 and extra
lint packages differed between the earlier environments. `initial-unmatched/`
retains those package lists, gates and reports. They are superseded by the
fresh matching-environment freeze, control, resume and postcommit gate. The
initial minimal Python 3.11 wrapper lacked standard-library modules; the final
check uses the existing managed Python 3.10.19 instead. A resume without uv on
PATH truthfully returned unverified because `venv` was unavailable; making the
repository-local uv visible resolved it. Both resume results are saved.

The final scan resolves all 12 uses against installed pathspec 1.1.1, with no
at-risk symbols or unresolved uses. Source snapshots confirm the original
HEAD/tracked bytes and every test are unchanged. `commands.json` records the
final recheck commands, exits and timings; `run.json` retains the earlier
evaluations and the final successful one. No toolkit code change was needed.

Verify the saved evidence offline with Python's standard library:

```sh
python3 demo/field/yamllint/verify.py
# Also verify the preserved local clone and saved upgrade branch:
python3 demo/field/yamllint/verify.py --repo .field/yamllint
```

`checksums.json` covers the complete bundle. Checks include matching dependency
versions, all 416 named outcomes, test-file hashes, the two CLI cases, the scan,
and the successful control/resume/postcommit gates. It verifies saved evidence;
it does not rerun the subject suite or query the network.

Coverage is the yamllint test suite plus version/help CLI behavior; HTTP,
Python-call recording, other platforms, and every pathspec pattern are not
covered. The upstream license is retained in `LICENSE.yamllint`.
