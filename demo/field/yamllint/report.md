# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| pathspec@1 | Python | Package | pathspec | 0.12.1 | 1.1.1 |

---

## pathspec@1

**Verdict:** verified

### Planned upgrade

- Subject: pathspec (Python Package)
- Version: `0.12.1` → `1.1.1`
- Run state: verified
- Release notes: `https://python-path-specification.readthedocs.io/en/latest/changes.html`
- Branch: `upgrade-anything/pathspec@1`

### Tests before upgrade

- Command: `.venv/bin/python -m pytest -q`
- Exit code: 0
- Recorded outcomes: passed: 413, skipped: 3

Baseline output tail:

```
........................................................................ [ 17%]
........................................................................ [ 34%]
...................ss................................................... [ 51%]
................................s....................................... [ 69%]
........................................................................ [ 86%]
........................................................                 [100%]
- generated xml file: /work/upgrade-anything/.field/yamllint/.upgrade/baseline/junit.xml -
413 passed, 3 skipped in 4.33s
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
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: drifted
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 3 — at agent round 1

- Verdict: unverified
- Tests: unverified (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 4 — at agent round 1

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
........................................................................ [ 17%]
........................................................................ [ 34%]
...................ss................................................... [ 51%]
................................s....................................... [ 69%]
........................................................................ [ 86%]
........................................................                 [100%]
- generated xml file: /tmp/upgrade-anything-tests-1796156599296650271-0/junit.xml -
413 passed, 3 skipped in 4.54s
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
