# Click: Python runtime upgrade and preserved test dependencies

M27 field round 18, December 1, 2026. Public BSD-3-Clause `pallets/click`
8.1.7, original commit `874ca2bc1c30d93a4ac6e36a15ed685eafe89097`, was exercised
on **Python 3.9.19 → 3.10.19** using repository-local uv-managed interpreters.
Both complete upstream suites have **589 passed, 21 skipped, one expected
failure**. The unchanged control and fresh postcommit gate verify all seven
exact CLI cases with no anti-cheat findings or errors.

The subject commit changes only `setup.cfg`'s `python_requires` from `>= 3.7`
to `==3.10.19`. All original source and test bytes are preserved; both
environments have identical installed package versions. No agent repair was
needed. The runtime scan explicitly rejects package-symbol scanning, as
expected for a runtime rung.

## Bug reproduced and fixed

The first `go --rounds 0` correctly reported unavailable pytest: the new
virtual environment only contained the subject package. Installing the exact
baseline support packages made a standalone gate verify. However, `go
--resume` deleted pytest again because every runtime evaluation ran `uv venv
--clear`. An agent's test-dependency installation would be deleted by the
same code path before its repair could be evaluated.

`src/python_runtime.rs` now uses `--allow-existing`, matching package-rung
environment creation. uv still selects the exact managed target interpreter,
and the existing runtime verification runs before testing. Two offline
regressions reproduce dependency loss on resume and after an agent round;
both fail before this fix and pass afterward. The fake uv now models the
destructive effect of `--clear`. No existing test or assertion was removed
or weakened, no gate rule changed, and no dependency was added.

The saved initial and failed-resume outputs retain the original unverified
outcomes. After reinstalling the same support packages, the corrected resume
and fresh postcommit gate verify with zero repair rounds.

## Seven exact CLI cases

These invoke the release's own `examples/naval/naval.py` through `runpy`, with
an explicit stable program name. The example defines Click commands rather
than an executable entry point. No subject file was changed to run it.

| Arguments | Behavior preserved |
| --- | --- |
| No arguments | Full top-level help and exit 0 |
| `--help` | Full top-level help and exit 0 |
| `ship --help` | Nested command help and exit 0 |
| `ship new 'Sea Wolf'` | `Created ship Sea Wolf` |
| `ship move 'Sea Wolf' 1.5 2.5 --speed 12` | Float parsing and speed option |
| `mine set 3 4 --drifting` | Mutually exclusive flag value and coordinates |
| `ship move 'Sea Wolf' invalid 2` | Exact validation error on stderr and exit 2 |

`behavior-baseline.json` and `behavior-upgraded.json` contain the complete
stdout, stderr and exit codes; they match exactly. `recordings/` preserves
the seven frozen exact-command cases, including the nonzero exit case.

## Reproduction

From the upgrade-anything repository root on Linux x64, with Cargo, Python
and uv available. Keep uv, its cache and managed runtimes inside this checkout.
The sample commands assume a local uv at `.field/m17-tools/bin/uv`, as used
for this run; an existing uv executable can be substituted.

```sh
cargo build --offline
git clone --depth 1 --branch 8.1.7 https://github.com/pallets/click.git .field/m27-click
export PATH="$PWD/.field/m17-tools/bin:$PATH"
export UV_PYTHON_INSTALL_DIR="$PWD/.field/python"
export UV_CACHE_DIR="$PWD/.field/m27-click/.upgrade/cache/uv"
export UV_DEFAULT_INDEX=https://pypi.org/simple
export UV_INDEX_URL=https://pypi.org/simple
export COLUMNS=80 LC_ALL=C.UTF-8
# This run reused previously provisioned managed runtimes without downloading.
uv python install 3.9.19 3.10.19 --no-bin --no-registry
uv venv --python 3.9.19 .field/m27-click/.venv
uv pip install --python .field/m27-click/.venv/bin/python \
  -r demo/field/click/support-requirements.txt -e .field/m27-click
target/debug/upgrade-anything plan --repo .field/m27-click \
  --only runtime:python --to python@3.10.19 --json
target/debug/upgrade-anything plan --repo .field/m27-click \
  --rung python@3.10 --scan --json
# The runtime scan exits 1 with an explicit unsupported-scan message.
```

The following freeze command uses the seven exact invocations saved in this
bundle. Run the unchanged control before creating a worktree, and seed the
target interpreter from the existing repository-local runtime for offline use:

```sh
python3 -c 'import json, subprocess; cases = json.load(open("demo/field/click/behavior-baseline.json"))["cases"]; subprocess.run(["target/debug/upgrade-anything", "freeze", "--repo", ".field/m27-click", "--test-cmd", ".venv/bin/python -m pytest -q"] + [arg for case in cases for arg in ("--cli", case["command"])], check=True)'
target/debug/upgrade-anything gate --repo .field/m27-click --json
python3 -c 'from pathlib import Path; import shutil; name = "cpython-3.10.19-linux-x86_64-gnu"; target = Path(".field/m27-click/.upgrade/python") / name; target.parent.mkdir(exist_ok=True); shutil.copytree(Path(".field/python") / name, target, symlinks=True)'
target/debug/upgrade-anything go --repo .field/m27-click \
  --rung python@3.10 --rounds 0
# Initial unverified result: provision the original test support packages.
uv pip install --python .field/m27-click/.upgrade/worktrees/python@3.10/.venv/bin/python \
  -r demo/field/click/support-requirements.txt
GIT_AUTHOR_NAME='Upgrade Anything Field Test' GIT_AUTHOR_EMAIL=field@example.invalid \
GIT_COMMITTER_NAME='Upgrade Anything Field Test' GIT_COMMITTER_EMAIL=field@example.invalid \
  target/debug/upgrade-anything go --repo .field/m27-click \
  --rung python@3.10 --rounds 0 --resume
target/debug/upgrade-anything gate --repo .field/m27-click \
  --worktree .field/m27-click/.upgrade/worktrees/python@3.10 --json
target/debug/upgrade-anything status --repo .field/m27-click --json
target/debug/upgrade-anything report --repo .field/m27-click --rung python@3.10
target/debug/upgrade-anything report --repo .field/m27-click --rung python@3.10 --format html
python3 demo/field/click/verify.py
```

`commands.json` preserves every executed command, exit and measured duration.
The complete baseline/JUnit, plan, run history, gates, reports, source hashes,
dependency inventories, subject patch and upstream license accompany it.
The saved-evidence verifier is offline and checks SHA-256 hashes and the
cross-artifact result/source/environment/behavior assertions.

## Limits

The planner infers the previous runtime patch as **3.9.25** from release
metadata; the actual original interpreter exercised here is **3.9.19**. The
saved plan is unedited, and this is evidence for 3.9.19 → 3.10.19 only, not
for the inferred patch or earlier unexecuted ladder rungs. Provisioning was
seeded from existing repository-local managed runtimes; live Python downloads
remain unverified. Runtime scans report their explicit limitation.

The suite's existing skips/expected failure remain unchanged. The full suite
and seven example CLI invocations cover this Linux/C.UTF-8 environment with
80 columns, not every platform, terminal, interactive prompt, HTTP behavior
or Python-call replay. No model command was launched because no source
migration was needed. Required toolkit checks pass with 332 tests and one
existing ignored test. M27 remains unchecked under its recurring rule.
