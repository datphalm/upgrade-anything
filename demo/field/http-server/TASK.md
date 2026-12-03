# Upgrade task

Rung: mime@2 (1.6.0 to 2.6.0)

Changelog URL: https://github.com/broofa/mime

Relevant release notes:
Release notes: available
Version range: (1.6.0, 2.6.0]
No entries matched at-risk symbols or breaking/removed/renamed/deprecated keywords.


Test command: `npm test -- --no-coverage --jobs=1 --timeout=20`

Test status: regression
Output tail:
  tapCaught: 'uncaughtException',
  test: 'TAP'
} uncaughtException
TypeError: 
    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)
    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:419:13
    at FSReqCallback.oncomplete (node:fs:203:5)
    at FSReqCallback.callbackTrampoline (node:internal/async_hooks:128:17) {
  tapCaught: 'uncaughtException',
  test: 'TAP'
} uncaughtException
TypeError: 
    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)
    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:459:13
    at FSReqCallback.oncomplete (node:fs:203:5)
    at FSReqCallback.callbackTrampoline (node:internal/async_hooks:128:17) {
  tapCaught: 'uncaughtException',
  test: 'TAP'
} uncaughtException
TypeError: 
    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)
    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:439:17
    at ReadStream.<anonymous> (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:88:5)
    at ReadStream.emit (node:events:517:28)
    at ReadStream.emit (node:domain:489:12)
    at emitCloseNT (node:internal/streams/destroy:132:10)
    at processTicksAndRejections (node:internal/process/task_queues:81:21) {
  tapCaught: 'uncaughtException',
  test: 'TAP'
} uncaughtException
(node:1070420) [DEP0066] DeprecationWarning: OutgoingMessage.prototype._headers is deprecated
(Use `node --trace-deprecation ...` to show where the warning was created)
TypeError: 
    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)
    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:419:13
    at FSReqCallback.oncomplete (node:fs:203:5)
    at FSReqCallback.callbackTrampoline (node:internal/async_hooks:128:17) {
  tapCaught: 'uncaughtException',
  test: 'proxy options'
} uncaughtException

Installation: Installation completed.

Usage-at-risk scan:
mime@2.6.0 usage scan (installed: 2.6.0)
Coverage: 19 uses, 19 resolved, 0 unresolved, 0 parse errors
At-risk symbols:
- lib/core/index.js:129 load — load is not exported by mime@2.6.0
- lib/core/index.js:233 lookup — lookup is not exported by mime@2.6.0
- lib/core/index.js:256 lookup — lookup is not exported by mime@2.6.0
- lib/core/index.js:260 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:9 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:10 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:11 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:12 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:13 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:14 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:15 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:26 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:35 load — load is not exported by mime@2.6.0
- test/mime.test.js:41 lookup — lookup is not exported by mime@2.6.0
- test/mime.test.js:43 load — load is not exported by mime@2.6.0


Drift and gate report:
```json
{
  "schema": "upgrade-anything/gate@1",
  "verdict": "regression",
  "tests": {
    "status": "regression",
    "baseline_exit_code": 0,
    "current_exit_code": 1,
    "baseline_test_count": 400,
    "current_test_count": null,
    "changed_tests": [],
    "output_tail": [
      "  tapCaught: 'uncaughtException',",
      "  test: 'TAP'",
      "} uncaughtException",
      "TypeError: ",
      "    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)",
      "    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:419:13",
      "    at FSReqCallback.oncomplete (node:fs:203:5)",
      "    at FSReqCallback.callbackTrampoline (node:internal/async_hooks:128:17) {",
      "  tapCaught: 'uncaughtException',",
      "  test: 'TAP'",
      "} uncaughtException",
      "TypeError: ",
      "    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)",
      "    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:459:13",
      "    at FSReqCallback.oncomplete (node:fs:203:5)",
      "    at FSReqCallback.callbackTrampoline (node:internal/async_hooks:128:17) {",
      "  tapCaught: 'uncaughtException',",
      "  test: 'TAP'",
      "} uncaughtException",
      "TypeError: ",
      "    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)",
      "    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:439:17",
      "    at ReadStream.<anonymous> (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:88:5)",
      "    at ReadStream.emit (node:events:517:28)",
      "    at ReadStream.emit (node:domain:489:12)",
      "    at emitCloseNT (node:internal/streams/destroy:132:10)",
      "    at processTicksAndRejections (node:internal/process/task_queues:81:21) {",
      "  tapCaught: 'uncaughtException',",
      "  test: 'TAP'",
      "} uncaughtException",
      "(node:1070420) [DEP0066] DeprecationWarning: OutgoingMessage.prototype._headers is deprecated",
      "(Use `node --trace-deprecation ...` to show where the warning was created)",
      "TypeError: ",
      "    at serve (/work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:233:30)",
      "    at /work/upgrade-anything/.field/m27-http-server/.upgrade/worktrees/mime@2/lib/core/index.js:419:13",
      "    at FSReqCallback.oncomplete (node:fs:203:5)",
      "    at FSReqCallback.callbackTrampoline (node:internal/async_hooks:128:17) {",
      "  tapCaught: 'uncaughtException',",
      "  test: 'proxy options'",
      "} uncaughtException"
    ],
    "errors": []
  },
  "oracle": {
    "status": "drifted",
    "drifted": true,
    "targets": [
      {
        "id": "cli-001",
        "passed": 23,
        "total": 23,
        "failing_cases": []
      },
      {
        "id": "cli-002",
        "passed": 23,
        "total": 23,
        "failing_cases": []
      },
      {
        "id": "cli-003",
        "passed": 0,
        "total": 23,
        "failing_cases": [
          "exact-command",
          "example-001-s",
          "example-002-settings",
          "trap-001-s",
          "trap-002-h-llo-w-rld",
          "trap-003-s",
          "trap-004-thumbs",
          "trap-005-s",
          "trap-006",
          "trap-007-s",
          "trap-008",
          "trap-009-s",
          "trap-010-e",
          "trap-011-s",
          "trap-012-stanbul",
          "trap-013-s",
          "trap-014-stra-e",
          "trap-015-s",
          "trap-016-l-k-rmak",
          "trap-017-s",
          "trap-018-family",
          "trap-019-s",
          "trap-020-a-b"
        ]
      },
      {
        "id": "cli-004",
        "passed": 0,
        "total": 23,
        "failing_cases": [
          "exact-command",
          "example-001-s",
          "example-002-settings",
          "trap-001-s",
          "trap-002-h-llo-w-rld",
          "trap-003-s",
          "trap-004-thumbs",
          "trap-005-s",
          "trap-006",
          "trap-007-s",
          "trap-008",
          "trap-009-s",
          "trap-010-e",
          "trap-011-s",
          "trap-012-stanbul",
          "trap-013-s",
          "trap-014-stra-e",
          "trap-015-s",
          "trap-016-l-k-rmak",
          "trap-017-s",
          "trap-018-family",
          "trap-019-s",
          "trap-020-a-b"
        ]
      },
      {
        "id": "cli-005",
        "passed": 0,
        "total": 23,
        "failing_cases": [
          "exact-command",
          "example-001-s",
          "example-002-settings",
          "trap-001-s",
          "trap-002-h-llo-w-rld",
          "trap-003-s",
          "trap-004-thumbs",
          "trap-005-s",
          "trap-006",
          "trap-007-s",
          "trap-008",
          "trap-009-s",
          "trap-010-e",
          "trap-011-s",
          "trap-012-stanbul",
          "trap-013-s",
          "trap-014-stra-e",
          "trap-015-s",
          "trap-016-l-k-rmak",
          "trap-017-s",
          "trap-018-family",
          "trap-019-s",
          "trap-020-a-b"
        ]
      },
      {
        "id": "http",
        "passed": 0,
        "total": 2,
        "failing_cases": [
          "example-001-get-root",
          "trap-001-get-rust-anything-missin"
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
