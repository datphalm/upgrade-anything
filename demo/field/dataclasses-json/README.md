# dataclasses-json: Marshmallow 3 to 4

M27 field round 21, December 1, 2026. The public MIT-licensed
`lidatong/dataclasses-json` release `v0.6.1`, commit
`5207d26051c1f387892e1559ef5fa44ef7e611d7`, contains 4,740 tracked Python lines.
The exercised dependency upgrade is **Marshmallow 3.26.2 → 4.0.1** on Python
**3.10.19**. The original suite and the fresh postcommit gate have **298 passed,
three existing skips**. Three exact library clients and all **88 recorded
Python calls** match. There are no anti-cheat findings or errors.

The ordinary OpenCode agent produced the patch but reached its 420-second
deadline while investigating further compatibility details. The first `go`
therefore remains saved as `failed:unverified`, with exit 124 from the agent.
A separate gate verified its unedited patch. `go --resume` then verified and
committed it as `a3cc4c566eff099e9f016fe0fe2389133c9b13a6`; no second agent
invocation or manual source repair was needed. `rounds_started` is zero in the
run record because the failed invocation did not finish a round; this field
exercise did invoke one real agent. The before-resume record is preserved.

## The migration and its limits

Only `dataclasses_json/api.py`, `dataclasses_json/mm.py` and `pyproject.toml`
change. The agent removes the obsolete schema `context` argument and internal
`field_many` hint, replaces field `default`/`missing` with
`dump_default`/`load_default`, selects exactly Marshmallow 4.0.1, and raises the
declared Python floor from 3.7 to 3.9 to match that dependency. Every original
test and assertion is unchanged; no new skip or altered test configuration is
present. The unchanged Poetry lockfile is not consumed by the uv/pip workflow.

The scan resolves all 16 detected imports on the target, with no unresolved
uses or parse errors. It checks symbol availability, so it does not identify
the removed constructor arguments that initially broke the suite. The tests
and recordings cover nested dataclasses, invalid integer validation, camel-case
collection schemas and the captured public calls. They do not establish
compatibility for unexercised callers of the removed `schema(context=...)`
parameter, every Marshmallow extension, every Python version, or HTTP behavior.
No HTTP service was started. Existing type-hint skips remain unverified.

The machine's Python 3.14 was not used for the subject. A previously provisioned
repository-local uv-managed Python 3.10.19 supplied both environments. Live
interpreter downloads and other operating systems remain unverified.

## Environment controls and retained evidence

An initial successful setup used Marshmallow 3.20.1. The online plan infers
3.26.2 from the manifest range, so the original environment was moved to 3.26.2
and freshly frozen before `go`. The initial 3.20.1 evidence remains ignored
under `.field/m27-dataclasses-evidence/initial-3.20.1/`.

Marshmallow 4 requires `backports-datetime-fromisoformat` on Python 3.10. The
environment verifier initially rejected that extra installed distribution. It
was also pinned and installed on the original version, then the original was
freshly frozen and both control and postcommit gates repeated successfully.
The final package inventories differ **only in Marshmallow**. The previously
verified resume predates this unused-original-backport addition; its recorded
test/behavior/call outcomes are identical. Earlier environment evidence remains
ignored under `before-support-parity/`; the verifier retains strict package
parity rather than ignoring the discrepancy.

This bundle contains the final plan, original baseline/JUnit, source hashes,
installed package inventories, exact subject patch, task, timeout and resume
records, gates, status, Markdown/HTML reports, CLI recordings, all 88 recorded
calls, support pins, command exits/timings and upstream license. `commands.json`
contains the last saved invocation for repeated stages plus the initial `go`
and successful resume; earlier iterations and the raw agent log remain in
ignored `.field/`. Generated project copies and virtual environments are not
part of this bundle. SHA-256 checksums and `verify.py` check the saved artifacts
offline, including source/test integrity, strict environment parity, exact
stdout/stderr/exits, test totals and the independent postcommit verdict.

No upgrade-anything implementation bug, design deviation, Rust dependency or
test change was needed. Its required fmt, Clippy and test checks pass with
336 tests and one existing ignored test.

## Reproduction

Run from the upgrade-anything checkout on Linux with Cargo, Git, uv, and a
configured OpenCode model. Keep interpreter installs and caches in this checkout.
The original run reused a local Python 3.10.19; the provisioning command below
may require a download on a new machine.

```sh
cargo build --offline
git clone --depth 1 --branch v0.6.1 https://github.com/lidatong/dataclasses-json.git .field/m27-dataclasses-json
export UV_PYTHON_INSTALL_DIR="$PWD/.field/python"
export UV_CACHE_DIR="$PWD/.field/m27-dataclasses-json/.upgrade/cache/uv"
export UV_DEFAULT_INDEX=https://pypi.org/simple
export UV_INDEX_URL=https://pypi.org/simple
export COLUMNS=80 LC_ALL=C.UTF-8
uv python install 3.10.19 --no-bin --no-registry
uv venv --python 3.10.19 .field/m27-dataclasses-json/.venv
uv pip install --python .field/m27-dataclasses-json/.venv/bin/python \
  -r demo/field/dataclasses-json/support-requirements.txt \
  'marshmallow==3.26.2' -e .field/m27-dataclasses-json
target/debug/upgrade-anything plan --repo .field/m27-dataclasses-json \
  --only marshmallow --to marshmallow@4.0.1 --json
target/debug/upgrade-anything plan --repo .field/m27-dataclasses-json \
  --rung marshmallow@4 --scan --json
```

The initial scan reports 16 unresolved uses because the original dependency
is still installed. Freeze the exact clients saved here, plus Python calls:

```sh
python3 -c 'import json,subprocess; cases=json.load(open("demo/field/dataclasses-json/behavior-baseline.json"))["cases"]; subprocess.run(["target/debug/upgrade-anything","freeze","--repo",".field/m27-dataclasses-json","--test-cmd",".venv/bin/python -m pytest -q","--calls"]+[arg for case in cases for arg in ("--cli",case["command"])],check=True)'
target/debug/upgrade-anything gate --repo .field/m27-dataclasses-json --json
target/debug/upgrade-anything go --repo .field/m27-dataclasses-json \
  --rung marshmallow@4 --rounds 0
```

That creates the target worktree; unavailable pytest and the initially broken
schema clients prevent verification. Install the same support packages there,
then let the user's configured agent perform the repair:

```sh
uv pip install --python .field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/.venv/bin/python \
  -r demo/field/dataclasses-json/support-requirements.txt
GIT_AUTHOR_NAME='Upgrade Anything Field Test' GIT_AUTHOR_EMAIL=field@example.invalid \
GIT_COMMITTER_NAME='Upgrade Anything Field Test' GIT_COMMITTER_EMAIL=field@example.invalid \
  target/debug/upgrade-anything go --repo .field/m27-dataclasses-json \
  --rung marshmallow@4 --resume --rounds 1 \
  --agent 'timeout --signal=TERM --kill-after=10s 420s opencode run --pure --model baseline-model "Complete the attached migration, preserve the complete tests and assertions, keep Marshmallow 4.0.1, and run the frozen test command. Do not commit or inspect credentials or environment variables." --file {task}'
target/debug/upgrade-anything gate --repo .field/m27-dataclasses-json \
  --worktree .field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4 --json
target/debug/upgrade-anything plan --repo .field/m27-dataclasses-json \
  --rung marshmallow@4 --scan --json
target/debug/upgrade-anything status --repo .field/m27-dataclasses-json --json
target/debug/upgrade-anything report --repo .field/m27-dataclasses-json --rung marshmallow@4
target/debug/upgrade-anything report --repo .field/m27-dataclasses-json --rung marshmallow@4 --format html
python3 demo/field/dataclasses-json/verify.py
```

If an agent times out after making a patch, run the independent gate before
resuming; a timeout itself is never verification. The actual run provisioned
support packages in an agent wrapper before the ordinary repair invocation;
the commands above separate that provisioning for readability. Exact initial
and resumed toolkit commands are retained in `commands.json`, and `TASK.md`
contains the frozen instructions. A new model run can produce a different patch.
