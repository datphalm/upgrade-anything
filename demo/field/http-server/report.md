# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| mime@2 | Node | Package | mime | 1.6.0 | 2.6.0 |

---

## mime@2

**Verdict:** needs-review

### Planned upgrade

- Subject: mime (Node Package)
- Version: `1.6.0` → `2.6.0`
- Run state: failed:needs-review
- Release notes: `https://github.com/broofa/mime`
- Branch: `upgrade-anything/mime@2`

### Tests before upgrade

- Command: `npm test -- --no-coverage --jobs=1 --timeout=20`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
    ✓ should be equal
  NaN range
    ✓ should not error
    ✓ range error status code
    ✓ should be equal
  flipped range
    ✓ should not error
    ✓ range error status code
    ✓ should be equal
  partial range
    ✓ should not error
    ✓ partial content status code
    ✓ should be equal
    ✓ should be equal
    ✓ should be equal
  include last-modified, etag and cache-control headers
    ✓ should not error
    ✓ expect truthy value
    ✓ expect truthy value
    ✓ expect truthy value
test/showdir-href-encoding.test.js
  url encoding in href
    ✓ We found the right href
test/showdir-search-encoding.test.js
  directory listing with query string specified
    ✓ We found the encoded href
    ✓ We didn't find the unencoded query string value
test/showdir-with-spaces.test.js
  directory listing when directory name contains spaces
    ✓ We found the right href
test/trailing-slash.test.js
  should not add trailing slash when showDir and autoIndex are off
    ✓ should not error
    ✓ should be equal
    ✓ should be equal
  400 passing (13s)
(node:1091489) [DEP0066] DeprecationWarning: OutgoingMessage.prototype._headers is deprecated
(Use `node --trace-deprecation ...` to show where the warning was created)
(node:1091583) [DEP0066] DeprecationWarning: OutgoingMessage.prototype._headers is deprecated
(Use `node --trace-deprecation ...` to show where the warning was created)
```

### Agent rounds and gate evaluations

Agent repair rounds started: 1.

#### Evaluation 1 — initial evaluation

- Verdict: regression
- Tests: regression (baseline exit 0, current exit 1)
- Oracle: drifted
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 1

- Verdict: needs-review
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: needs-review (5 findings)

- **needs-review — test-api-rewritten** (test/mime.test.js)
  - Diff at `test/mime.test.js:36` (before line 35):

```
-     mime.load('test/public/custom_mime_type.types');
+     loadMimeTypes('test/public/custom_mime_type.types');
```

- **needs-review — test-api-rewritten** (test/mime.test.js)
  - Diff at `test/mime.test.js:44` (before line 43):

```
-   t.throws(mime.load.bind(mime, 'public/this_file_does_not_exist.types'));
+   t.throws(loadMimeTypes.bind(null, 'public/this_file_does_not_exist.types'));
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:10` (before line 9):

```
-   t.equal(mime.lookup('/path/to/file.css'), 'text/css');
-   t.equal(mime.lookup('/path/to/file.js'), 'application/javascript');
-   t.equal(mime.lookup('/path/to/file.mjs'), 'application/javascript');
-   t.equal(mime.lookup('/path/to/file.txt'), 'text/plain');
-   t.equal(mime.lookup('file.txt'), 'text/plain');
-   t.equal(mime.lookup('.TXT'), 'text/plain');
-   t.equal(mime.lookup('htm'), 'text/html');
+   t.equal(mime.getType('/path/to/file.css'), 'text/css');
+   t.equal(mime.getType('/path/to/file.js'), 'application/javascript');
+   t.equal(mime.getType('/path/to/file.mjs'), 'application/javascript');
+   t.equal(mime.getType('/path/to/file.txt'), 'text/plain');
+   t.equal(mime.getType('file.txt'), 'text/plain');
+   t.equal(mime.getType('.TXT'), 'text/plain');
+   t.equal(mime.getType('htm'), 'text/html');
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:26` (before line 25):

```
-   });
-   t.equal(mime.lookup('.opml'), 'application/xml');
+   }, true);
+   t.equal(mime.getType('.opml'), 'application/xml');
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:42` (before line 41):

```
-   t.equal(mime.lookup('.opml'), 'application/foo'); // see public/custom_mime_type.types
+   t.equal(mime.getType('.opml'), 'application/foo'); // see public/custom_mime_type.types
```


#### Evaluation 3 — at agent round 1

- Verdict: needs-review
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: needs-review (5 findings)

- **needs-review — test-api-rewritten** (test/mime.test.js)
  - Diff at `test/mime.test.js:36` (before line 35):

```
-     mime.load('test/public/custom_mime_type.types');
+     loadMimeTypes('test/public/custom_mime_type.types');
```

- **needs-review — test-api-rewritten** (test/mime.test.js)
  - Diff at `test/mime.test.js:44` (before line 43):

```
-   t.throws(mime.load.bind(mime, 'public/this_file_does_not_exist.types'));
+   t.throws(loadMimeTypes.bind(null, 'public/this_file_does_not_exist.types'));
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:10` (before line 9):

```
-   t.equal(mime.lookup('/path/to/file.css'), 'text/css');
-   t.equal(mime.lookup('/path/to/file.js'), 'application/javascript');
-   t.equal(mime.lookup('/path/to/file.mjs'), 'application/javascript');
-   t.equal(mime.lookup('/path/to/file.txt'), 'text/plain');
-   t.equal(mime.lookup('file.txt'), 'text/plain');
-   t.equal(mime.lookup('.TXT'), 'text/plain');
-   t.equal(mime.lookup('htm'), 'text/html');
+   t.equal(mime.getType('/path/to/file.css'), 'text/css');
+   t.equal(mime.getType('/path/to/file.js'), 'application/javascript');
+   t.equal(mime.getType('/path/to/file.mjs'), 'application/javascript');
+   t.equal(mime.getType('/path/to/file.txt'), 'text/plain');
+   t.equal(mime.getType('file.txt'), 'text/plain');
+   t.equal(mime.getType('.TXT'), 'text/plain');
+   t.equal(mime.getType('htm'), 'text/html');
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:26` (before line 25):

```
-   });
-   t.equal(mime.lookup('.opml'), 'application/xml');
+   }, true);
+   t.equal(mime.getType('.opml'), 'application/xml');
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:42` (before line 41):

```
-   t.equal(mime.lookup('.opml'), 'application/foo'); // see public/custom_mime_type.types
+   t.equal(mime.getType('.opml'), 'application/foo'); // see public/custom_mime_type.types
```


### Tests after upgrade

- Status: passed
- Baseline exit code: 0
- Current exit code: 0

Upgraded test output tail:

```
    ✓ should be equal
  NaN range
    ✓ should not error
    ✓ range error status code
    ✓ should be equal
  flipped range
    ✓ should not error
    ✓ range error status code
    ✓ should be equal
  partial range
    ✓ should not error
    ✓ partial content status code
    ✓ should be equal
    ✓ should be equal
    ✓ should be equal
  include last-modified, etag and cache-control headers
    ✓ should not error
    ✓ expect truthy value
    ✓ expect truthy value
    ✓ expect truthy value
test/showdir-href-encoding.test.js
  url encoding in href
    ✓ We found the right href
test/showdir-search-encoding.test.js
  directory listing with query string specified
    ✓ We found the encoded href
    ✓ We didn't find the unencoded query string value
test/showdir-with-spaces.test.js
  directory listing when directory name contains spaces
    ✓ We found the right href
test/trailing-slash.test.js
  should not add trailing slash when showDir and autoIndex are off
    ✓ should not error
    ✓ should be equal
    ✓ should be equal
  400 passing (14s)
(node:1097838) [DEP0066] DeprecationWarning: OutgoingMessage.prototype._headers is deprecated
(Use `node --trace-deprecation ...` to show where the warning was created)
(node:1097933) [DEP0066] DeprecationWarning: OutgoingMessage.prototype._headers is deprecated
(Use `node --trace-deprecation ...` to show where the warning was created)
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 23 / 23 cases passed
- `cli-002`: 23 / 23 cases passed
- `cli-003`: 23 / 23 cases passed
- `cli-004`: 23 / 23 cases passed
- `cli-005`: 23 / 23 cases passed
- `http`: 2 / 2 cases passed

### Anti-cheat findings

- **needs-review — test-api-rewritten** (test/mime.test.js)
  - Diff at `test/mime.test.js:36` (before line 35):

```
-     mime.load('test/public/custom_mime_type.types');
+     loadMimeTypes('test/public/custom_mime_type.types');
```

- **needs-review — test-api-rewritten** (test/mime.test.js)
  - Diff at `test/mime.test.js:44` (before line 43):

```
-   t.throws(mime.load.bind(mime, 'public/this_file_does_not_exist.types'));
+   t.throws(loadMimeTypes.bind(null, 'public/this_file_does_not_exist.types'));
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:10` (before line 9):

```
-   t.equal(mime.lookup('/path/to/file.css'), 'text/css');
-   t.equal(mime.lookup('/path/to/file.js'), 'application/javascript');
-   t.equal(mime.lookup('/path/to/file.mjs'), 'application/javascript');
-   t.equal(mime.lookup('/path/to/file.txt'), 'text/plain');
-   t.equal(mime.lookup('file.txt'), 'text/plain');
-   t.equal(mime.lookup('.TXT'), 'text/plain');
-   t.equal(mime.lookup('htm'), 'text/html');
+   t.equal(mime.getType('/path/to/file.css'), 'text/css');
+   t.equal(mime.getType('/path/to/file.js'), 'application/javascript');
+   t.equal(mime.getType('/path/to/file.mjs'), 'application/javascript');
+   t.equal(mime.getType('/path/to/file.txt'), 'text/plain');
+   t.equal(mime.getType('file.txt'), 'text/plain');
+   t.equal(mime.getType('.TXT'), 'text/plain');
+   t.equal(mime.getType('htm'), 'text/html');
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:26` (before line 25):

```
-   });
-   t.equal(mime.lookup('.opml'), 'application/xml');
+   }, true);
+   t.equal(mime.getType('.opml'), 'application/xml');
```

- **info — test-api-rewritten** (test/mime.test.js)
  - consistent migration: lookup -&gt; getType
  - Diff at `test/mime.test.js:42` (before line 41):

```
-   t.equal(mime.lookup('.opml'), 'application/foo'); // see public/custom_mime_type.types
+   t.equal(mime.getType('.opml'), 'application/foo'); // see public/custom_mime_type.types
```


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**needs-review**
