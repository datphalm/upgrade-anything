# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| string-width@6 | Node | Package | string-width | 5.1.2 | 6.1.0 |

---

## string-width@6

**Verdict:** verified

### Planned upgrade

- Subject: string-width (Node Package)
- Version: `5.1.2` → `6.1.0`
- Run state: verified
- Release notes: `https://github.com/sindresorhus/string-width`
- Branch: `upgrade-anything/string-width@6`

### Tests before upgrade

- Command: `npm test`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
  ✔ margin-option › margin option works
  ✔ margin-option › margin option with custom margins
  ✔ margin-option › margin option with padding
  ✔ margin-option › margin proportionally decreases when content <= columns
  ✔ margin-option › margin option with border style (none)
  ✔ title-option › title option works
  ✔ title-option › title align left
  ✔ title-option › title align center
  ✔ title-option › title align right
  ✔ title-option › long title expands box
  ✔ title-option › title + width option
  ✔ title-option › title option with border style (none)
  ✔ text-align-option › text alignement option (left)
  ✔ text-align-option › text alignement option (center)
  ✔ text-align-option › text alignement option (right)
  ✔ text-align-option › text alignement option (left) + padding
  ✔ text-align-option › text alignement option (center) + padding
  ✔ text-align-option › text alignement option (right) + padding
  ✔ text-align-option › text alignement option (left) + long title
  ✔ text-align-option › text alignement option (center) + long title
  ✔ text-align-option › text alignement option (right) + long title
  ✔ text-align-option › text alignement option (left) + long title + padding
  ✔ text-align-option › text alignement option (center) + long title + padding
  ✔ text-align-option › text alignement option (right) + long title + padding
  ✔ text-align-option › text alignement option (left) + long title + padding + margin
  ✔ text-align-option › text alignement option (center) + long title + padding + margin
  ✔ text-align-option › text alignement option (right) + long title + padding + margin
  ✔ text-align-option › text alignement option (center) after wrapping
  ✔ text-align-option › text alignement option (right) after wrapping
  ✔ text-align-option › text alignement option (center) after wrapping + padding
  ✔ text-align-option › text alignement option (right) after wrapping + padding + margin
  ─
  84 tests passed
----------|---------|----------|---------|---------|-------------------
File      | % Stmts | % Branch | % Funcs | % Lines | Uncovered Line #s 
----------|---------|----------|---------|---------|-------------------
All files |       0 |        0 |       0 |       0 |                   
----------|---------|----------|---------|---------|-------------------
(node:904652) [DEP0180] DeprecationWarning: fs.Stats constructor is deprecated.
(Use `node --trace-deprecation ...` to show where the warning was created)
```

### Agent rounds and gate evaluations

Agent repair rounds started: 0.

#### Evaluation 1 — initial evaluation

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
  ✔ width-option › width option with big padding
  ✔ width-option › width option with border style (none)
  ✔ title-option › title option works
  ✔ title-option › title align left
  ✔ title-option › title align center
  ✔ title-option › title align right
  ✔ title-option › long title expands box
  ✔ title-option › title + width option
  ✔ title-option › title option with border style (none)
  ✔ padding-option › padding option works
  ✔ padding-option › padding option advanced
  ✔ padding-option › padding option with border style (none)
  ✔ text-align-option › text alignement option (left)
  ✔ text-align-option › text alignement option (center)
  ✔ text-align-option › text alignement option (right)
  ✔ text-align-option › text alignement option (left) + padding
  ✔ text-align-option › text alignement option (center) + padding
  ✔ text-align-option › text alignement option (right) + padding
  ✔ text-align-option › text alignement option (left) + long title
  ✔ text-align-option › text alignement option (center) + long title
  ✔ text-align-option › text alignement option (right) + long title
  ✔ text-align-option › text alignement option (left) + long title + padding
  ✔ text-align-option › text alignement option (center) + long title + padding
  ✔ text-align-option › text alignement option (right) + long title + padding
  ✔ text-align-option › text alignement option (left) + long title + padding + margin
  ✔ text-align-option › text alignement option (center) + long title + padding + margin
  ✔ text-align-option › text alignement option (right) + long title + padding + margin
  ✔ text-align-option › text alignement option (center) after wrapping
  ✔ text-align-option › text alignement option (right) after wrapping
  ✔ text-align-option › text alignement option (center) after wrapping + padding
  ✔ text-align-option › text alignement option (right) after wrapping + padding + margin
  ─
  84 tests passed
----------|---------|----------|---------|---------|-------------------
File      | % Stmts | % Branch | % Funcs | % Lines | Uncovered Line #s 
----------|---------|----------|---------|---------|-------------------
All files |       0 |        0 |       0 |       0 |                   
----------|---------|----------|---------|---------|-------------------
(node:888147) [DEP0180] DeprecationWarning: fs.Stats constructor is deprecated.
(Use `node --trace-deprecation ...` to show where the warning was created)
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed
- `cli-003`: 1 / 1 cases passed
- `cli-004`: 1 / 1 cases passed
- `cli-005`: 1 / 1 cases passed
- `cli-006`: 1 / 1 cases passed

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
