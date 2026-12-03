# Flask-Login: Flask 2 to 3 with authentication replay

Field round 8, 2026-12-01. Public MIT-licensed
[`maxcountryman/flask-login`](https://github.com/maxcountryman/flask-login),
release `0.6.2`, original commit `91541785cec4153cc148485929ec44c1c734b410`.
The installed dependency moves from Flask 2.2.5 to 3.0.3 on Python 3.10.19.
Flask 3 also requires Werkzeug 3: its installed version changes from 2.2.3 to
3.0.6. Every other installed distribution version matches between environments.
The manifest allows Flask `>=1.0.4`, so the plan infers 1.1.4 and a 2.3.3 → 3.0.3
rung; those estimates differ from the actual installed 2.2.5 baseline.

The complete suite passes **113 tests before and 116 after** the real agent's
repair, with all original named outcomes preserved. Five exact CLI recordings
exercise a synthetic Flask app using the real Flask-Login library: anonymous
redirect, authenticated access, logout, remember-cookie recovery and login URL
generation. All five replay and all five independent output comparisons match.
The harness prints response bodies, content types, locations and selected session
state, without printing cookie values. This is a library exercised through Flask's
test client; no live HTTP server coverage is claimed.

The final `go --resume` and standalone gate both return **needs-review**, with
11 soft findings for substantive cookie-client and timezone test migrations.
Four findings concern replaced cookie-membership assertions, and seven concern
rewritten test APIs. The patch also changes the test host for the cookie domain.
These changes need a reviewer to assess their equivalence; the findings remain.
No hard finding or anti-cheat error occurs, and no upgrade commit is created.

## Call replay bug and correction

`freeze --calls` captures 114 public function calls. The original implementation
reported 79 context-dependent calls as drift even on the unchanged original
version: those functions need the Flask application or request context established
by their tests. Both the 113-test suite and five behavior cases passed in that
control, so calling it an upgrade regression was incorrect.

Freeze now validates every recorded call by replaying it on the original version
and saves the results in the baseline. The gate retains all calls and reports
incomplete coverage as `unverified` when original-version replay fails. A changed
return or new exception in an originally replayable call still produces regression.
Missing validation in an older call baseline requires a new freeze on the original
version. Three offline Rust regression tests cover mixed context/pure calls with
real drift, legacy metadata and unavailable original-version replay.

Here **35 calls reproduce on both versions; 79 remain unverified**. Both final
control and upgrade gates report incomplete coverage with no call drift. The
overall upgrade verdict is needs-review because soft findings rank above unverified.
`control-gate-before-fix.json` preserves the false drift finding, and
`control-gate.json` preserves the corrected result. No calls were deleted or
accepted as successfully replayed without evidence.

The normal OpenCode agent had one 420-second repair round and reached its deadline
after writing its migration and three new query-encoding tests. The original go
therefore remains an unsuccessful attempt in the saved history. Its exact TASK.md
and patch are retained. After fixing the toolkit, the original baseline was
refreshed and the same unedited worktree re-gated through go/resume without another
agent invocation. The final result remains non-zero; no agent completion is claimed.

## Reproduce the saved result

From the upgrade-anything repository root, with Cargo and uv available:

```sh
cargo build --offline
git clone --depth 1 --branch 0.6.2 https://github.com/maxcountryman/flask-login.git .field/m27-flask-login
export UV_PYTHON_INSTALL_DIR="$PWD/.field/python"
export UV_CACHE_DIR="$PWD/.field/uv-cache"
export UV_INDEX_URL=https://pypi.org/simple
uv python install 3.10.19
uv venv --python 3.10.19 .field/m27-flask-login/.venv
python3 -c 'import json; from pathlib import Path; p=Path("demo/field/flask-login/environment-baseline.json"); d=json.loads(p.read_text()); Path(".field/flask-login-baseline-pins.txt").write_text("\n".join(f"{n}=={v}" for n,v in d["packages"].items() if n != "flask-login") + "\n")'
uv pip install --python .field/m27-flask-login/.venv/bin/python -r .field/flask-login-baseline-pins.txt -e .field/m27-flask-login
target/debug/upgrade-anything plan --repo .field/m27-flask-login --only flask --to flask@3.0.3 --json
target/debug/upgrade-anything plan --repo .field/m27-flask-login --rung flask@3 --scan --json
target/debug/upgrade-anything freeze --repo .field/m27-flask-login --calls --test-cmd '.venv/bin/python -m pytest -q' \
  --cli ".venv/bin/python $PWD/demo/field/flask-login/cases.py anonymous" \
  --cli ".venv/bin/python $PWD/demo/field/flask-login/cases.py authenticated" \
  --cli ".venv/bin/python $PWD/demo/field/flask-login/cases.py logout" \
  --cli ".venv/bin/python $PWD/demo/field/flask-login/cases.py remembered" \
  --cli ".venv/bin/python $PWD/demo/field/flask-login/cases.py redirect"
target/debug/upgrade-anything gate --repo .field/m27-flask-login --json
target/debug/upgrade-anything go --repo .field/m27-flask-login --rung flask@3 --rounds 0
python3 -c 'import json; from pathlib import Path; p=Path("demo/field/flask-login/environment-upgraded.json"); d=json.loads(p.read_text()); Path(".field/flask-login-upgraded-pins.txt").write_text("\n".join(f"{n}=={v}" for n,v in d["packages"].items() if n != "flask-login") + "\n")'
uv pip install --python .field/m27-flask-login/.upgrade/worktrees/flask@3/.venv/bin/python -r .field/flask-login-upgraded-pins.txt -e .field/m27-flask-login/.upgrade/worktrees/flask@3
git -C .field/m27-flask-login/.upgrade/worktrees/flask@3 apply --exclude=setup.py "$PWD/demo/field/flask-login/upgrade.patch"
target/debug/upgrade-anything go --repo .field/m27-flask-login --rung flask@3 --resume --rounds 0
target/debug/upgrade-anything plan --repo .field/m27-flask-login --rung flask@3 --scan --json
target/debug/upgrade-anything gate --repo .field/m27-flask-login --worktree .field/m27-flask-login/.upgrade/worktrees/flask@3 --json
target/debug/upgrade-anything status --repo .field/m27-flask-login --json
target/debug/upgrade-anything report --repo .field/m27-flask-login --rung flask@3
target/debug/upgrade-anything report --repo .field/m27-flask-login --rung flask@3 --format html
python3 demo/field/flask-login/verify.py
```

The control exits non-zero with unverified call coverage, the first go fails before
repair, and the final go/gate exit non-zero with needs-review. Run these commands
individually so those expected exits do not interrupt the sequence. The recorded
run reused the repository's existing uv-provisioned Python 3.10.19; a fresh runtime
download was not verified. The saved-patch path above reproduces the observed
repair. The original agent command used `opencode run --pure --model
baseline-model --format json`, attaching TASK.md, with a normal migration prompt
and an external 420-second deadline. Its output was never edited.

## Evidence and limits

The baseline, exact task/patch, both scans, gates, run/status, reports, installed
versions, original source hashes, synthetic behavior outputs, call log, upstream
license and command timing metadata are saved here. `checksums.json` and the
offline `verify.py` detect missing or changed evidence. Complete setup logs, the
initial baseline and raw agent events remain under ignored `.field/`.

The Flask scan resolves all 22 selected-package uses; the breaking imports were
from its required Werkzeug dependency, outside that single-package scan's coverage.
The request-context replay limit remains explicit. Browser integration, live HTTP,
other dependency/runtime combinations and independent review of the cookie-test
rewrites remain unverified. The original tracked files and HEAD are unchanged.
