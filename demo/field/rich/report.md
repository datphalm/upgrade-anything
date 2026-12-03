# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| markdown-it-py@3 | Python | Package | markdown-it-py | 2.2.0 | 3.0.0 |

---

## markdown-it-py@3

**Verdict:** unverified

### Planned upgrade

- Subject: markdown-it-py (Python Package)
- Version: `2.2.0` → `3.0.0`
- Run state: failed:unverified
- Branch: `upgrade-anything/markdown-it-py@3`

### Tests before upgrade

- Command: `.venv/bin/python -m pytest -q`
- Exit code: 0
- Recorded outcomes: passed: 772, skipped: 25

Baseline output tail:

```
........................................................................ [  9%]
........................................................................ [ 18%]
........................................................................ [ 27%]
........................................................s...s.s......... [ 36%]
........................................................................ [ 45%]
........................................................................ [ 54%]
s....................................................................... [ 63%]
........................................................................ [ 72%]
............................................ss.......................... [ 81%]
........................................................................ [ 90%]
........................................................s.s.ssssssssssss [ 99%]
sssss                                                                    [100%]
=============================== warnings summary ===============================
tests/test_syntax.py:6
  /work/upgrade-anything/.field/m27-rich/tests/test_syntax.py:6: DeprecationWarning: pkg_resources is deprecated as an API. See https://setuptools.pypa.io/en/latest/pkg_resources.html
    import pkg_resources
-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html
- generated xml file: /work/upgrade-anything/.field/m27-rich/.upgrade/baseline/junit.xml -
772 passed, 25 skipped, 1 warning in 133.88s (0:02:13)
```

### Agent rounds and gate evaluations

Agent repair rounds started: 0.

#### Evaluation 1 — initial evaluation

- Verdict: unverified
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: clean
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

- Verdict: unverified
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


### Tests after upgrade

- Status: passed
- Baseline exit code: 0
- Current exit code: 0

Upgraded test output tail:

```
........................................................................ [  9%]
........................................................................ [ 18%]
........................................................................ [ 27%]
........................................................s...s.s......... [ 36%]
........................................................................ [ 45%]
........................................................................ [ 54%]
s....................................................................... [ 63%]
........................................................................ [ 72%]
............................................ss.......................... [ 81%]
........................................................................ [ 90%]
........................................................s.s.ssssssssssss [ 99%]
sssss                                                                    [100%]
=============================== warnings summary ===============================
tests/test_syntax.py:6
  /work/upgrade-anything/.field/m27-rich/.upgrade/worktrees/markdown-it-py@3/tests/test_syntax.py:6: DeprecationWarning: pkg_resources is deprecated as an API. See https://setuptools.pypa.io/en/latest/pkg_resources.html
    import pkg_resources
-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html
- generated xml file: /tmp/upgrade-anything-tests-1796138933035015124-0/junit.xml -
772 passed, 25 skipped, 1 warning in 4.88s
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed
- `cli-003`: 1 / 1 cases passed
- `cli-004`: 1 / 1 cases passed
- `cli-005`: 1 / 1 cases passed

### Python call replay

- Status: **unverified**
- Calls replayed: 6000 / 6000
- Recording truncated: false
Call replay errors:
- 11 of 6000 recorded calls could not replay on the original version; replay coverage is incomplete: rich.pretty:pretty_repr: return value changed

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: unavailable (0 finding(s)).


### Verdict

**unverified**
