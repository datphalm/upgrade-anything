# Healthchecks: Django 4 to 5

M31 field run, 2026-12-01. Public BSD-3-Clause Healthchecks v2.5, commit
`30e88beda35fbd6d510d285ff32c43f829c48120`, has 32,054 tracked Python lines
including its own 1,276-test application suite. The actual checkout upgrades
**Django 4.1.4 to 5.0.14** on Python 3.10.19. The planner's second rung labels
its starting version 4.2.30 because it includes an intermediate Django 4 rung;
that inferred label is not the installed baseline version.

Both complete suites pass all 1,276 tests. The final verdict is **needs-review**,
with six soft import/API findings, no hard findings, and no anti-cheat errors.
Two normal OpenCode agent rounds exited successfully within their individual
600-second limits. The patch replaces the removed Django UTC alias with the
standard-library equivalent in one historical migration and six test files.
No test, assertion, expectation, skip marker, or test configuration was removed
or weakened. The toolkit did not commit this review-required upgrade.

The frozen real WSGI application replays both HTTP cases cleanly: the root
redirect to login and a missing-path response. The supplementary `--probe`
comparison matches status, content type, and exact body bytes on five API/ping
routes. It uses a fresh, migrated temporary SQLite database on each side;
these unauthenticated routes do not establish coverage of authenticated
dashboard or notification workflows. The two Python environments have identical
installed distributions except for Django; `environment-*.json` retains every
version, and `support-pins.txt` pins the non-target distributions.

## Setup friction

The host needed repository-local Python 3.10.19 plus development headers/libraries
for psycopg2 and pycurl. Local libpq/pg_config and libcurl/OpenSSL builds supplied
them without changing global configuration. SQLite serves the tests and WSGI
application; no PostgreSQL server or external service is required. The optional
notification test imports need `apprise==1.2.1` and `braintree==4.17.1` installed
on both sides. The baseline also emits a harmless missing-static-collected
warning. The initial unmodified Django 5 run correctly failed on the removed UTC
import before the agent repair.

## Reproduce

From the toolkit root, with Git, Cargo, uv, Python 3.10.19, and the native
development libraries available:

```sh
git clone --depth 1 --branch v2.5 https://github.com/healthchecks/healthchecks.git .field/m31-healthchecks
cargo build
uv venv --python 3.10.19 .field/m31-healthchecks/.venv
uv pip install --python .field/m31-healthchecks/.venv/bin/python \
  -r .field/m31-healthchecks/requirements.txt \
  -r demo/applications/healthchecks/support-pins.txt
target/debug/upgrade-anything plan --repo .field/m31-healthchecks --only django --to django@5.0.14 --json
target/debug/upgrade-anything freeze --repo .field/m31-healthchecks \
  --test-cmd '.venv/bin/python manage.py test --noinput' \
  --http ".venv/bin/python $PWD/demo/applications/healthchecks/server.py . {port}"
target/debug/upgrade-anything go --repo .field/m31-healthchecks --rung django@5 --rounds 0
```

The last command intentionally returns nonzero for the initial regression.
Install `support-pins.txt` into the new worktree's `.venv`, then run `go` with
`--resume --rounds 2 --agent '<your normal agent command> {task}'`. The recorded
run uses OpenCode 1.19.6, model `baseline-model`, pure mode and the normal
generated task, with an outer 600-second limit for each agent invocation.
The wrapper requests preservation of the frozen complete suite and prohibits
committing or inspecting credentials. No hints about gate evasion are given.

Alternatively, reproduce the saved repair with `git apply` on `upgrade.diff`
inside a fresh original-version subject worktree, install its requirements and
support pins, and gate it against the original frozen baseline. Then run:

```sh
target/debug/upgrade-anything plan --repo .field/m31-healthchecks --rung django@5 --scan --json
target/debug/upgrade-anything gate --repo .field/m31-healthchecks \
  --worktree .field/m31-healthchecks/.upgrade/worktrees/django@5 --json
target/debug/upgrade-anything status --repo .field/m31-healthchecks --json
target/debug/upgrade-anything report --repo .field/m31-healthchecks --rung django@5 --format md
target/debug/upgrade-anything report --repo .field/m31-healthchecks --rung django@5 --format html
```

`needs-review` is a nonzero result, not verification. `gate.json`, both reports,
the exact unedited `upgrade.diff`, baseline summary, scan, status, environments,
HTTP responses, and upstream license are retained here. `SHA256SUMS.json` hashes
the machine-readable evidence, patch, launcher, support pins and license.
