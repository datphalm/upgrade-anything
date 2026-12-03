# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| python@3.8 | Python | Runtime | python | 3.7.17 | 3.8.20 |
| python@3.9 | Python | Runtime | python | 3.8.20 | 3.9.25 |
| python@3.10 | Python | Runtime | python | 3.9.25 | 3.10.19 |

---

## python@3.10

**Verdict:** verified

### Planned upgrade

- Subject: python (Python Runtime)
- Version: `3.9.25` → `3.10.19`
- Run state: verified
- Release notes: `https://docs.python.org/3/whatsnew/3.10.html`
- Branch: `upgrade-anything/python@3.10`

### Tests before upgrade

- Command: `.venv/bin/python -m pytest -q`
- Exit code: 0
- Recorded outcomes: passed: 589, skipped: 22

Baseline output tail:

```
........................................................................ [ 11%]
...................................x.................................... [ 23%]
........................................................................ [ 35%]
........................................................................ [ 47%]
........................................................................ [ 58%]
........................................................ssssssssssssssss [ 70%]
sssss................................................................... [ 82%]
........................................................................ [ 94%]
...................................                                      [100%]
- generated xml file: /work/upgrade-anything/.field/m27-click/.upgrade/baseline/junit.xml -
589 passed, 21 skipped, 1 xfailed in 0.89s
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
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: clean
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 3 — at agent round 0

- Verdict: verified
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
........................................................................ [ 11%]
...................................x.................................... [ 23%]
........................................................................ [ 35%]
........................................................................ [ 47%]
........................................................................ [ 58%]
........................................................ssssssssssssssss [ 70%]
sssss................................................................... [ 82%]
........................................................................ [ 94%]
...................................                                      [100%]
- generated xml file: /tmp/upgrade-anything-tests-1796162340994646808-0/junit.xml -
589 passed, 21 skipped, 1 xfailed in 0.74s
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed
- `cli-003`: 1 / 1 cases passed
- `cli-004`: 1 / 1 cases passed
- `cli-005`: 1 / 1 cases passed
- `cli-006`: 1 / 1 cases passed
- `cli-007`: 1 / 1 cases passed

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
