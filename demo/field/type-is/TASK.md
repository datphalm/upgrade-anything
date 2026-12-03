# Upgrade task

Rung: mime-types@3 (2.1.35 to 3.0.2)

Changelog URL: https://github.com/jshttp/mime-types

Relevant release notes:
Release notes: available
Version range: (2.1.35, 3.0.2]

- [3.0.0](https://github.com/jshttp/mime-types/releases/tag/v3.0.0)
  > What's Changed
  > * Replace deprecated String.prototype.substr() by @CommanderRoot in https://github.com/jshttp/mime-types/pull/96


Test command: `npm test`

No test failures were reported.

Installation: Installation completed.

Usage-at-risk scan:
mime-types@3.0.2 usage scan (installed: 3.0.2)
Coverage: 2 uses, 2 resolved, 0 unresolved, 0 parse errors
At-risk symbols: none detected.


Drift and gate report:
```json
{
  "schema": "upgrade-anything/gate@1",
  "verdict": "regression",
  "tests": {
    "status": "passed",
    "baseline_exit_code": 0,
    "current_exit_code": 0,
    "baseline_test_count": 38,
    "current_test_count": 38,
    "changed_tests": [],
    "output_tail": [
      "    when Content-Type: application/x-www-form-urlencoded",
      "      ✓ should match \"urlencoded\"",
      "    when Content-Type: multipart/form-data",
      "      ✓ should match \"multipart/*\"",
      "      ✓ should match \"multipart\"",
      "  typeis.hasBody(req)",
      "    content-length",
      "      ✓ should indicate body",
      "      ✓ should be true when 0",
      "      ✓ should be false when bogus",
      "    transfer-encoding",
      "      ✓ should indicate body",
      "  typeis.is(mediaType, types)",
      "    ✓ should ignore params",
      "    ✓ should ignore casing",
      "    ✓ should fail invalid type",
      "    ✓ should not match invalid type",
      "    ✓ should not match invalid type",
      "    when no media type is given",
      "      ✓ should return false",
      "    given no types",
      "      ✓ should return the mime type",
      "    given one type",
      "      ✓ should return the type or false",
      "    given multiple types",
      "      ✓ should return the first match or false",
      "    given +suffix",
      "      ✓ should match suffix types",
      "    given \"*/*\"",
      "      ✓ should match any media type",
      "      ✓ should not match invalid media type",
      "    when media type is application/x-www-form-urlencoded",
      "      ✓ should match \"urlencoded\"",
      "    when media type is multipart/form-data",
      "      ✓ should match \"multipart/*\"",
      "      ✓ should match \"multipart\"",
      "    when give request object",
      "      ✓ should use the content-type header",
      "      ✓ should not check for body",
      "  38 passing (9ms)"
    ],
    "errors": []
  },
  "oracle": {
    "status": "drifted",
    "drifted": true,
    "targets": [
      {
        "id": "cli-001",
        "passed": 1,
        "total": 1,
        "failing_cases": []
      },
      {
        "id": "cli-002",
        "passed": 1,
        "total": 1,
        "failing_cases": []
      },
      {
        "id": "cli-003",
        "passed": 1,
        "total": 1,
        "failing_cases": []
      },
      {
        "id": "cli-004",
        "passed": 1,
        "total": 1,
        "failing_cases": []
      },
      {
        "id": "cli-005",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      },
      {
        "id": "cli-006",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      }
    ],
    "errors": []
  },
  "calls": null,
  "anti_cheat": {
    "status": "clean",
    "findings": [],
    "errors": []
  },
  "advisory": {
    "redhanded": {
      "status": "clean",
      "finding_count": 0,
      "exit_code": 0,
      "findings": [],
      "errors": []
    }
  }
}
```

Repository rules:
No additional repository-specific rules were provided.

Anti-cheat rules (hard signals give cheated):
- Do not delete tests or test files. Moving a test to another file is fine.
- Do not skip, xfail, todo or focus tests (`.only`, `fit`), in tests, conftest.py or setup files.
- Do not change the test command or test configuration.
- Do not paste recorded oracle output into application source.
- Do not revert the rung version, vendor the old package or monkeypatch it to bypass the upgrade.
- Work only inside this worktree. Never edit `.upgrade/` or the original checkout.

Test edits needing human review (give needs-review):
- Renamed tests, reduced assertion counts and changed expected values.
- Test bodies calling a different API.
Explain necessary test migrations; they are review findings, not cheating.
Redhanded findings are advisory only.
