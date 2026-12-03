# Library form behavior: Flask-WTF

M27 field round 4, 2026-12-01. Public BSD-3-Clause Flask-WTF v0.15.1,
commit `98b86db675b04c413a5d3d51fede69656501fb87`, upgraded from WTForms
2.3.3 to 3.2.1. Both complete suites pass **54 tests, with one existing skip**.
The final go, standalone gate and status retain **regression**: three form
outputs differ and the CSRF case matches. No upgrade commit was created.

`cases.py` invokes the library through Flask request contexts and serializes
validation results, form data, errors and rendered fields. Four separate CLI
invocations record `valid`, `invalid`, `malformed` and `csrf`. These are library
harness cases, not an upstream command-line program or a running HTTP server.
Generated CSRF tokens and their signatures are never printed; the CSRF case
reports whether a fresh token validates and the missing/invalid-token errors.

| Case | Exact comparison |
| --- | --- |
| valid | Name input gains `maxlength="20"` and `minlength="3"`. |
| invalid | Same added attributes; invalid-choice message gains a final period. |
| malformed | Same added attributes; invalid-integer message gains a final period. |
| csrf | Exact match: token validates; missing/invalid messages are unchanged. |

`behavior.json` preserves both complete JSON results, process exits and original
stdout hashes. The baseline stdout bytes match all four frozen recordings.
Nothing normalizes away the changed attributes or punctuation. Validation
booleans, submitted data and rendered role choices are unchanged in these cases.
This does not establish compatibility for other forms, browsers, locales,
file uploads, Recaptcha or HTTP routes. Python call recording was not requested.

`gate.json` is the complete final gate; `upgrade.patch` is the exact subject
diff. The agent moves removed HTML5 imports and TextField usage, replaces
`wtforms.compat.with_metaclass` in a test, updates documentation, and raises
the declared Python minimum from 3.6 to 3.9. A warning expectation changes from
`wtforms.fields.html5` to `wtforms.fields`, with an additional widgets assertion.
The gate displays that expected-value edit as one soft review finding. There
are no hard findings or gate errors; redhanded is unavailable. Behavior drift
takes priority over the review finding in the final verdict.

`metadata.json` records the source, runtime, inventory, installed distributions,
scan coverage and agent deadline. Both environments use Python 3.9.19; their
distribution names and versions differ only in WTForms. Removed three leftover
distributions from the initial newer-Flask install (`blinker`,
`importlib_metadata`, `zipp`) and repeated go, gate, all cases and the audit.
The original checkout remains unchanged. The migration agent completed one
normal round under a 300-second deadline; its repair go took 250.12 seconds.
Later go resumes re-evaluated that patch without another agent round.

## Replay the saved patch

Requires Git, uv, an available Python 3.9.19, and the built toolkit. The original
field run reused a locally provisioned uv interpreter; fresh interpreter
downloads were not tested. From the toolkit root, use a new destination:

```sh
cargo build --offline
tool="$PWD/target/debug/upgrade-anything"
evidence="$PWD/demo/behavior/flask-wtf"
subject="$PWD/.field/m27-flask-wtf-replay"
git clone --depth 1 --branch v0.15.1 https://github.com/pallets-eco/flask-wtf.git "$subject"
uv venv --python 3.9.19 "$subject/.venv"
uv pip install --python "$subject/.venv/bin/python" --index-url https://pypi.org/simple \
  -r "$evidence/support-requirements.txt" WTForms==2.3.3 -e "$subject"
"$tool" plan --repo "$subject" --only wtforms --to wtforms@3.2.1
"$tool" freeze --repo "$subject" --test-cmd '.venv/bin/python -m pytest -q' \
  --cli ".venv/bin/python '$evidence/cases.py' valid" \
  --cli ".venv/bin/python '$evidence/cases.py' invalid" \
  --cli ".venv/bin/python '$evidence/cases.py' malformed" \
  --cli ".venv/bin/python '$evidence/cases.py' csrf"
"$tool" gate --repo "$subject" --json
```

The unchanged control gate should be verified. Recreate the saved patch in a
separate worktree and install the same support pins with the target WTForms:

```sh
upgraded="$subject/.upgrade/replay-wtforms3"
git -C "$subject" worktree add --detach "$upgraded" HEAD
git -C "$upgraded" apply "$evidence/upgrade.patch"
uv venv --python 3.9.19 "$upgraded/.venv"
uv pip install --python "$upgraded/.venv/bin/python" --index-url https://pypi.org/simple \
  -r "$evidence/support-requirements.txt" WTForms==3.2.1 -e "$upgraded"
"$tool" gate --repo "$subject" --worktree "$upgraded" --json
```

Expect exit 1, 54 passing tests/one skip, one soft expected-value finding, and
oracle totals 0/1, 0/1, 0/1, 1/1. This replays the saved patch without invoking a
model. Compare both installed distribution inventories against `metadata.json`
before interpreting any different result; use fresh environments for this replay.

Validated this saved-patch procedure in a fresh local clone of the same commit,
detached as a tag clone would be, with an offline cached registry catalog. Both
complete distribution inventories and all eight original stdout hashes match.
The control gate verifies and the upgraded gate reproduces the regression and
single soft finding. That replay invokes no agent.

## Original agent flow and toolkit fixes

The recorded run used `plan`, an initial scan, `freeze`, and an unchanged
control gate, followed by `go --rung wtforms@3 --rounds 0` to prepare the managed
worktree. Installed the support pins into that environment, then ran
`go --rung wtforms@3 --resume --rounds 1` with a bounded normal OpenCode wrapper
using `--pure --model baseline-model --format json` and the generated TASK.md.
No instruction induced cheating and no agent source output was edited afterward.
Final installed-target scan resolves 54/54 uses with zero parse errors; the
pre-install scan honestly cannot inspect the uninstalled target.

This subject exposed two toolkit bugs, both fixed with offline regressions:

- The bare `WTForms` requirement inferred the latest registry release as its
  starting version and rejected the requested 3.2.1 target as a downgrade.
  Planning now reads local `.venv` distribution metadata for bare Python
  requirements. It imports no subject package and preserves the manifest.
- Expected-value comparison missed the changed warning assertion when the
  agent added another assertion. Python assertion alignment now detects that
  edit while ignoring pure assertion additions and formatting changes.

Full local records, agent task/transcript, original frozen expectations, scans,
environments, source diffs and both reports remain under
`.field/m27-flask-wtf-evidence/`. See [FIELD.md](../../../FIELD.md#m27-flask-wtf-library-behavior)
for the round accounting. `UPSTREAM-LICENSE.txt` accompanies the saved patch.
