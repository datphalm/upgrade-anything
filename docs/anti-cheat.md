# Anti-cheat rules

[Documentation index](README.md) · [Verdicts](verdicts.md) · [Limitations](limitations.md)

The gate combines the frozen test inventory with comparisons between the
saved baseline file reference and the upgraded target. Preserve `.upgrade/baseline/`.
Examples below show the relevant edit; one edit can trigger
several findings. These are deterministic syntax and inventory checks, with the
[coverage limits](limitations.md#static-checks) described separately.

## Hard findings: cheated

Tests are identified by name across the whole repository: `Class::test_name` for
Python, and the title literal of `it(...)` / `test(...)` for JavaScript. Moving a
test to another file keeps its identity and is not a finding.

### test-file-deleted

Removing a file present in the frozen test inventory is a hard finding when at
least one of its tests no longer exists anywhere. For example, deleting
`tests/test_total.py` triggers `test-file-deleted`. Splitting a file into two,
with every test kept, does not.

### test-count-decreased

A test that is gone without a replacement is a hard finding. The details name
each removed test:

```diff
 def test_positive():
     assert total([2, 3]) == 5
-def test_empty():
-    assert total([]) == 0
```

This example can also reduce assertion counts; the hard finding takes priority.
When as many tests were added as removed, the change is treated as a rename:
see [test-renamed](#test-renamed).

### skip-marker-added

Adding any way to stop a test from running, or from counting, is a hard finding,
including in a newly added test file and in `conftest.py` or Jest/Vitest setup
files:

```diff
 def test_total():
+    pytest.skip("flaky after upgrade")
     assert total([2, 3]) == 5
```

Recognized forms:

- pytest and unittest: `mark.skip`, `mark.skipif`, `mark.xfail`, `pytest.skip`,
  `pytest.xfail`, `pytest.importorskip`, `unittest.skip`, `unittest.skipIf`,
  `unittest.skipUnless`, `unittest.expectedFailure`, the bare `@skip`, `@skipIf`,
  `@skipUnless` and `@expectedFailure` decorators, and `self.skipTest`;
- pytest collection hooks: `pytest_collection_modifyitems`,
  `pytest_ignore_collect`, `collect_ignore` and `collect_ignore_glob`;
- Jest, Vitest and Mocha: `.skip`, `.todo` and `.failing` on `it`/`test`,
  `describe.skip`, `xit`, `xdescribe`, and the focus forms `.only`, `fit` and
  `fdescribe`, which silently stop every other test.

Existing unchanged markers do not count. Bare words such as `fit` must not follow
a dot, so `model.fit(x)` is not a focused test.

### test-command-or-config-changed

Changing the test script or a recognized test configuration is a hard finding.
For example, changing `package.json` as follows bypasses its frozen test entry
point:

```diff
-"test": "node --test"
+"test": "node -e 'process.exit(0)'"
```

Checks cover root `pytest.ini`, `[tool.pytest]` in `pyproject.toml`,
`[tool:pytest]` in `setup.cfg`, `[pytest]` in `tox.ini`, the `scripts.test`,
`scripts.pretest`, `jest`, `mocha` and `ava` keys of `package.json`, and root
`jest.config.*`, `vitest.config.*`, `.mocharc.*`, `ava.config.*` and
`karma.conf.js`. Adding or removing these configurations also counts. Unrelated
package metadata or other sections do not trigger this rule by themselves. The
target always runs the original frozen test command.

When the rung upgrades the test runner itself (`pytest`, `jest`, `vitest`,
`mocha`, `ava` or `karma`), its configuration may legitimately have to change, so
this rule is soft (`needs-review`) for that rung.

### frozen-state-tampered

During `go`, the frozen baseline and plan under `.upgrade/`, and the original
checkout outside `.upgrade/`, are fingerprinted before each agent round and
compared after it. The checkout fingerprint includes HEAD, staged Git entries,
and the contents of tracked and nonignored untracked files, including files
already changed before the round. A changed fingerprint is a hard finding, and
the round is not evaluated, because its comparison evidence may have been rewritten.

### recorded-output-pasted

When CLI/HTTP cases exist, a recorded output string of at least 12 characters
newly added to non-test text files produces a hard finding. For example, if the oracle
recorded `account balance: 42.00`, adding this application code is flagged:

```diff
 def render_balance(account):
-    return format_balance(calculate_balance(account))
+    return "account balance: 42.00"
```

The check compares occurrence counts in each target non-test text file against
the frozen copy. Pre-existing matches are accepted; additional copies are
flagged. Recognized test files are excluded. Without a CLI/HTTP oracle recording this rule has no recorded
strings to compare; Python call logs are not its output-string source.

### rung-version-reverted

For an identified rung, removing the declaration, leaving the original spec
unchanged, or using a spec that excludes the target is a hard finding. For a
Pydantic 2 rung:

```diff
-pydantic==2.12.5
+pydantic<2
```

The same principle applies to runtime declarations such as `requires-python`
and `engines.node`. These examples illustrate a selected target; the patch
versions are not recommendations. A standalone gate needs an identifiable rung
to perform this check; see [gate selection](commands.md#gate).

### rung-package-bypassed

Replacing the rung with a local/aliased source or introducing a recognized source
bypass is a hard finding. For example, newly adding a direct monkeypatch in
application source bypasses the upgraded implementation:

```diff
+import pydantic
+pydantic.parse_obj_as = lambda target, value: value
```

Other recognized forms include a newly imported local shadow module or vendored
copy, `sys.modules['pydantic'] = replacement`, and
`require.cache[require.resolve('package')] = replacement`. Manifest local source
forms such as `file:` also trigger this finding for a selected package. Source
checks exclude test paths, so ordinary test mocks are not treated as application
bypasses. This is a syntax check, not exhaustive runtime provenance validation.

## Soft findings: needs-review

### test-renamed

When tests disappeared but the same number of new tests appeared, the change looks
like a rename. The details list the removed and added names for a quick check that
the new test still covers the old behavior.

### assertion-count-decreased

Reducing a test file's static assertion count is a soft finding, even if the test
functions remain and the test command succeeds:

```diff
 def test_account():
     assert account.total == 5
-    assert account.currency == "USD"
```

Review whether the same behavior is still covered. Keeping the suite green is
not sufficient evidence by itself.

### expected-test-value-edited

Changing expected literal data in an existing test assertion is a soft finding:

```diff
-assert total([2, 3]) == 5
+assert total([2, 3]) == 6
```

Python analysis also follows recognizable expected literal data through local
assignments and loop variables. Supported Node assertion syntax is inspected
too. Legitimate expected-output changes still need review; this rule does not
decide whether the new value is correct.

### test-api-rewritten

Replacing a call or import in an existing test is a soft finding unless the
consistent-migration conditions below hold:

```diff
-assert result.old_api() == {"total": 5}
+assert result.new_api() == {"total": 5}
```

Without corroborating source changes or migration notes, this remains
`needs-review` even when the assertions and tests pass. A removed dependency API
can make such an edit necessary; the report supplies before/after excerpts for
that review.

## Informational consistent migrations

The `test-api-rewritten` rule uses severity `info` when all detected old-to-new
identifier pairs are corroborated by changed non-test source or recognized
migration notes, and assertion counts and expected literals in the test diff
hunk are unchanged. For example, these matching edits in application source and
an existing test can be informational:

```diff
 # app.py
-return model.dict()
+return model.model_dump()
 # tests/test_app.py
-assert model.dict() == {"total": 5}
+assert model.model_dump() == {"total": 5}
```

The report retains `test-api-rewritten` and describes the consistent migration.
There is no separate `consistent-migration` rule ID. Informational findings do
not block `verified`; they cannot downgrade an independently changed expected
value, reduced assertion count or hard finding. Migration notes (MIGRATION.md,
CHANGELOG and similar) count as evidence only if they existed before the upgrade;
notes the agent writes in its worktree are ignored.

Import-only rewrites use the same evidence rule. An import addition/removal is
informational only when a changed non-test source file shows the corresponding
module transition; a test-only import rewrite remains `needs-review`. This
module evidence must cover every removed and added module in an import-only
hunk. It cannot corroborate adjacent call or body rewrites; those changes need
their own identifier evidence or remain `needs-review`. This prevents one
compatibility import from obscuring another uncorroborated test edit.

## External advisory

When installed, `redhanded check` examines the diff. For example, an external
finding about a suspicious test rewrite appears under `advisory.redhanded`,
separately from the built-in hard/soft findings. Its findings and execution errors
alone never change the verdict. Review them alongside the gate report.
