# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| markupsafe@3 | Python | Package | markupsafe | 2.1.5 | 3.0.3 |

---

## markupsafe@3

**Verdict:** verified

### Planned upgrade

- Subject: markupsafe (Python Package)
- Version: `2.1.5` → `3.0.3`
- Run state: verified
- Release notes: `https://markupsafe.palletsprojects.com/page/changes/`
- Branch: `upgrade-anything/markupsafe@3`

### Tests before upgrade

- Command: `.venv/bin/python -m pytest -q`
- Exit code: 0
- Recorded outcomes: passed: 831

Baseline output tail:

```
........................................................................ [  8%]
........................................................................ [ 17%]
........................................................................ [ 25%]
........................................................................ [ 34%]
........................................................................ [ 43%]
........................................................................ [ 51%]
........................................................................ [ 60%]
........................................................................ [ 69%]
........................................................................ [ 77%]
........................................................................ [ 86%]
........................................................................ [ 95%]
.......................................                                  [100%]
- generated xml file: /work/upgrade-anything/.field/jinja/.upgrade/baseline/junit.xml -
831 passed in 1.49s
```

### Agent rounds and gate evaluations

Agent repair rounds started: 1.

#### Evaluation 1 — initial evaluation

- Verdict: unverified
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: not recorded
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

- Verdict: unverified
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: not recorded
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 3 — at agent round 1

- Verdict: verified
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: not recorded
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


### Tests after upgrade

- Status: passed
- Baseline exit code: 0
- Current exit code: 0

Upgraded test output tail:

```
........................................................................ [  8%]
........................................................................ [ 17%]
........................................................................ [ 25%]
........................................................................ [ 34%]
........................................................................ [ 43%]
........................................................................ [ 51%]
........................................................................ [ 60%]
........................................................................ [ 69%]
........................................................................ [ 77%]
........................................................................ [ 86%]
........................................................................ [ 95%]
.......................................                                  [100%]
- generated xml file: /tmp/upgrade-anything-tests-1796159121846143849-0/junit.xml -
831 passed in 1.53s
```


### Behavior drift

No CLI or HTTP behavior recording exists in the baseline.

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
