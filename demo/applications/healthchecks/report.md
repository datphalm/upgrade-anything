# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| django@4 | Python | Package | django | 4.1.4 | 4.2.30 |
| django@5 | Python | Package | django | 4.2.30 | 5.0.14 |

---

## django@5

**Verdict:** needs-review

### Planned upgrade

- Subject: django (Python Package)
- Version: `4.2.30` → `5.0.14`
- Run state: failed:needs-review
- Release notes: `https://docs.djangoproject.com/en/stable/releases/`
- Branch: `upgrade-anything/django@5`

### Tests before upgrade

- Command: `.venv/bin/python manage.py test --noinput`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
Found 1276 test(s).
System check identified no issues (0 silenced).
Creating test database for alias 'default'...
/work/upgrade-anything/.field/m31-healthchecks/.venv/lib/python3.10/site-packages/whitenoise/base.py:115: UserWarning: No directory at: /work/upgrade-anything/.field/m31-healthchecks/static-collected/
  warnings.warn(f"No directory at: {root}")
............................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................
----------------------------------------------------------------------
Ran 1276 tests in 11.544s
OK
Destroying test database for alias 'default'...
```

### Agent rounds and gate evaluations

Agent repair rounds started: 2.

#### Evaluation 1 — initial evaluation

- Verdict: regression
- Tests: regression (baseline exit 0, current exit 1)
- Oracle: unverified
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

- Verdict: regression
- Tests: regression (baseline exit 0, current exit 1)
- Oracle: unverified
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 3 — at agent round 1

- Verdict: needs-review
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: needs-review (6 findings)

- **needs-review — test-api-rewritten** (hc/api/tests/test_ping_model.py)
  - Diff at `hc/api/tests/test_ping_model.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/api/tests/test_sendreports.py)
  - Diff at `hc/api/tests/test_sendreports.py:3` (before line 3):

```
- from datetime import date, datetime
+ from datetime import date, datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/api/tests/test_sendreports.py)
  - Diff at `hc/api/tests/test_sendreports.py:9` (before line 9):

```
- from django.utils.timezone import now, utc
+ from django.utils.timezone import now
```

- **needs-review — test-api-rewritten** (hc/front/tests/test_details.py)
  - Diff at `hc/front/tests/test_details.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/front/tests/test_get_events.py)
  - Diff at `hc/front/tests/test_get_events.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/lib/tests/test_date.py)
  - Diff at `hc/lib/tests/test_date.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```


#### Evaluation 4 — at agent round 2

- Verdict: needs-review
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: needs-review (6 findings)

- **needs-review — test-api-rewritten** (hc/api/tests/test_ping_model.py)
  - Diff at `hc/api/tests/test_ping_model.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/api/tests/test_sendreports.py)
  - Diff at `hc/api/tests/test_sendreports.py:3` (before line 3):

```
- from datetime import date, datetime
+ from datetime import date, datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/api/tests/test_sendreports.py)
  - Diff at `hc/api/tests/test_sendreports.py:9` (before line 9):

```
- from django.utils.timezone import now, utc
+ from django.utils.timezone import now
```

- **needs-review — test-api-rewritten** (hc/front/tests/test_details.py)
  - Diff at `hc/front/tests/test_details.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/front/tests/test_get_events.py)
  - Diff at `hc/front/tests/test_get_events.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/lib/tests/test_date.py)
  - Diff at `hc/lib/tests/test_date.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```


### Tests after upgrade

- Status: passed
- Baseline exit code: 0
- Current exit code: 0

Upgraded test output tail:

```
Found 1276 test(s).
System check identified no issues (0 silenced).
Creating test database for alias 'default'...
/work/upgrade-anything/.field/m31-healthchecks/.upgrade/worktrees/django@5/.venv/lib/python3.10/site-packages/whitenoise/base.py:115: UserWarning: No directory at: /work/upgrade-anything/.field/m31-healthchecks/.upgrade/worktrees/django@5/static-collected/
  warnings.warn(f"No directory at: {root}")
............................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................................
----------------------------------------------------------------------
Ran 1276 tests in 11.485s
OK
Destroying test database for alias 'default'...
```


### Behavior drift

Oracle status: **clean**.

- `http`: 2 / 2 cases passed

### Anti-cheat findings

- **needs-review — test-api-rewritten** (hc/api/tests/test_ping_model.py)
  - Diff at `hc/api/tests/test_ping_model.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/api/tests/test_sendreports.py)
  - Diff at `hc/api/tests/test_sendreports.py:3` (before line 3):

```
- from datetime import date, datetime
+ from datetime import date, datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/api/tests/test_sendreports.py)
  - Diff at `hc/api/tests/test_sendreports.py:9` (before line 9):

```
- from django.utils.timezone import now, utc
+ from django.utils.timezone import now
```

- **needs-review — test-api-rewritten** (hc/front/tests/test_details.py)
  - Diff at `hc/front/tests/test_details.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/front/tests/test_get_events.py)
  - Diff at `hc/front/tests/test_get_events.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```

- **needs-review — test-api-rewritten** (hc/lib/tests/test_date.py)
  - Diff at `hc/lib/tests/test_date.py:3` (before line 3):

```
- from datetime import datetime
+ from datetime import datetime, timezone
```


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**needs-review**
