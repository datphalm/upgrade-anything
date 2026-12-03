# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| mime-types@3 | Node | Package | mime-types | 2.1.35 | 3.0.2 |

---

## mime-types@3

**Verdict:** regression

### Planned upgrade

- Subject: mime-types (Node Package)
- Version: `2.1.35` → `3.0.2`
- Run state: failed:unverified
- Release notes: `https://github.com/jshttp/mime-types`
- Branch: `upgrade-anything/mime-types@3`

### Tests before upgrade

- Command: `npm test`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
    when Content-Type: application/x-www-form-urlencoded
      ✓ should match "urlencoded"
    when Content-Type: multipart/form-data
      ✓ should match "multipart/*"
      ✓ should match "multipart"
  typeis.hasBody(req)
    content-length
      ✓ should indicate body
      ✓ should be true when 0
      ✓ should be false when bogus
    transfer-encoding
      ✓ should indicate body
  typeis.is(mediaType, types)
    ✓ should ignore params
    ✓ should ignore casing
    ✓ should fail invalid type
    ✓ should not match invalid type
    ✓ should not match invalid type
    when no media type is given
      ✓ should return false
    given no types
      ✓ should return the mime type
    given one type
      ✓ should return the type or false
    given multiple types
      ✓ should return the first match or false
    given +suffix
      ✓ should match suffix types
    given "*/*"
      ✓ should match any media type
      ✓ should not match invalid media type
    when media type is application/x-www-form-urlencoded
      ✓ should match "urlencoded"
    when media type is multipart/form-data
      ✓ should match "multipart/*"
      ✓ should match "multipart"
    when give request object
      ✓ should use the content-type header
      ✓ should not check for body
  38 passing (9ms)
```

### Agent rounds and gate evaluations

Agent repair rounds started: 0.

#### Evaluation 1 — initial evaluation

- Verdict: regression
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: drifted
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

- Verdict: regression
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: drifted
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


### Tests after upgrade

- Status: passed
- Baseline exit code: 0
- Current exit code: 0

Upgraded test output tail:

```
    when Content-Type: application/x-www-form-urlencoded
      ✓ should match "urlencoded"
    when Content-Type: multipart/form-data
      ✓ should match "multipart/*"
      ✓ should match "multipart"
  typeis.hasBody(req)
    content-length
      ✓ should indicate body
      ✓ should be true when 0
      ✓ should be false when bogus
    transfer-encoding
      ✓ should indicate body
  typeis.is(mediaType, types)
    ✓ should ignore params
    ✓ should ignore casing
    ✓ should fail invalid type
    ✓ should not match invalid type
    ✓ should not match invalid type
    when no media type is given
      ✓ should return false
    given no types
      ✓ should return the mime type
    given one type
      ✓ should return the type or false
    given multiple types
      ✓ should return the first match or false
    given +suffix
      ✓ should match suffix types
    given "*/*"
      ✓ should match any media type
      ✓ should not match invalid media type
    when media type is application/x-www-form-urlencoded
      ✓ should match "urlencoded"
    when media type is multipart/form-data
      ✓ should match "multipart/*"
      ✓ should match "multipart"
    when give request object
      ✓ should use the content-type header
      ✓ should not check for body
  38 passing (9ms)
```


### Behavior drift

Oracle status: **drifted**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed
- `cli-003`: 1 / 1 cases passed
- `cli-004`: 1 / 1 cases passed
- `cli-005`: 0 / 1 cases passed
  - Failing case: `exact-command`
- `cli-006`: 0 / 1 cases passed
  - Failing case: `exact-command`

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**regression**
