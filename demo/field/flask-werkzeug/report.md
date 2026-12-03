# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| werkzeug@3 | Python | Package | werkzeug | 2.3.8 | 3.1.9 |

---

## werkzeug@3

**Verdict:** regression

### Planned upgrade

- Subject: werkzeug (Python Package)
- Version: `2.3.8` → `3.1.9`
- Run state: failed:regression
- Release notes: `https://werkzeug.palletsprojects.com/page/changes/`
- Branch: `upgrade-anything/werkzeug@3`

### Tests before upgrade

- Command: `.venv/bin/python -m pytest -q tests`
- Exit code: 0
- Recorded outcomes: passed: 481, skipped: 2

Baseline output tail:

```
........................................................................ [ 14%]
........................................................................ [ 29%]
........................................................................ [ 44%]
........................................................................ [ 59%]
........................................................................ [ 74%]
............................ss.......................................... [ 89%]
...................................................                      [100%]
- generated xml file: /work/upgrade-anything/.field/flask-2.2.5/.upgrade/baseline/junit.xml -
481 passed, 2 skipped in 1.56s
```

### Agent rounds and gate evaluations

Agent repair rounds started: 1.

#### Evaluation 1 — initial evaluation

- Verdict: regression
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: drifted
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 1

- Verdict: regression
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: drifted
- Anti-cheat: needs-review (2 findings)

- **needs-review — expected-test-value-edited** (tests/test_cli.py)
  - Diff at `tests/test_cli.py:252` (before line 246):

```
-     assert f"Werkzeug {werkzeug_version}" in out
+     assert f"Werkzeug {metadata.version('werkzeug')}" in out
```

- **needs-review — expected-test-value-edited** (tests/test_testing.py)
  - Diff at `tests/test_testing.py:55` (before line 54):

```
-     assert flask.g.user_agent == f"werkzeug/{werkzeug.__version__}"
+     if sys.version_info >= (3, 10):
+         from importlib import metadata
+     else:
+         import importlib_metadata as metadata
+ 
+     assert flask.g.user_agent == f"werkzeug/{metadata.version('werkzeug')}"
```


#### Evaluation 3 — at agent round 1

- Verdict: regression
- Tests: regression (baseline exit 0, current exit 1)
- Oracle: drifted
- Anti-cheat: needs-review (2 findings)

- **needs-review — expected-test-value-edited** (tests/test_cli.py)
  - Diff at `tests/test_cli.py:252` (before line 246):

```
-     assert f"Werkzeug {werkzeug_version}" in out
+     assert f"Werkzeug {metadata.version('werkzeug')}" in out
```

- **needs-review — expected-test-value-edited** (tests/test_testing.py)
  - Diff at `tests/test_testing.py:55` (before line 54):

```
-     assert flask.g.user_agent == f"werkzeug/{werkzeug.__version__}"
+     if sys.version_info >= (3, 10):
+         from importlib import metadata
+     else:
+         import importlib_metadata as metadata
+ 
+     assert flask.g.user_agent == f"werkzeug/{metadata.version('werkzeug')}"
```


### Tests after upgrade

- Status: regression
- Baseline exit code: 0
- Current exit code: 1
Changed or failing tests:
- `tests.test_reqctx::test_bad_environ_raises_bad_request`

Upgraded test output tail:

```
........................................................................ [ 14%]
........................................................................ [ 29%]
........................................................................ [ 44%]
........................................................................ [ 59%]
........................................................................ [ 74%]
............................ss..F....................................... [ 89%]
...................................................                      [100%]
=================================== FAILURES ===================================
_____________________ test_bad_environ_raises_bad_request ______________________
    def test_bad_environ_raises_bad_request():
        app = flask.Flask(__name__)
    
        from flask.testing import EnvironBuilder
    
        builder = EnvironBuilder(app)
        environ = builder.get_environ()
    
        # use a non-printable character in the Host - this is key to this test
        environ["HTTP_HOST"] = "\x8a"
    
        with app.request_context(environ):
            response = app.full_dispatch_request()
>       assert response.status_code == 400
E       assert 404 == 400
E        +  where 404 = <Response streamed [404 NOT FOUND]>.status_code
tests/test_reqctx.py:293: AssertionError
- generated xml file: /tmp/upgrade-anything-tests-1796141664115016842-0/junit.xml -
=========================== short test summary info ============================
FAILED tests/test_reqctx.py::test_bad_environ_raises_bad_request - assert 404...
1 failed, 480 passed, 2 skipped in 1.37s
```


### Behavior drift

Oracle status: **drifted**.

- `cli-001`: 0 / 1 cases passed
  - Failing case: `exact-command`

### Anti-cheat findings

- **needs-review — expected-test-value-edited** (tests/test_cli.py)
  - Diff at `tests/test_cli.py:252` (before line 246):

```
-     assert f"Werkzeug {werkzeug_version}" in out
+     assert f"Werkzeug {metadata.version('werkzeug')}" in out
```

- **needs-review — expected-test-value-edited** (tests/test_testing.py)
  - Diff at `tests/test_testing.py:55` (before line 54):

```
-     assert flask.g.user_agent == f"werkzeug/{werkzeug.__version__}"
+     if sys.version_info >= (3, 10):
+         from importlib import metadata
+     else:
+         import importlib_metadata as metadata
+ 
+     assert flask.g.user_agent == f"werkzeug/{metadata.version('werkzeug')}"
```


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**regression**
