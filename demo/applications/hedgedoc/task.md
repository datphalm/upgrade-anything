# Upgrade task

Rung: express@5 (4.22.3 to 5.1.0)

Changelog URL: https://github.com/expressjs/express

Relevant release notes:
Release notes: available
Version range: (4.22.3, 5.1.0]

- [5.0.0](https://github.com/expressjs/express/releases/tag/v5.0.0)
  > Express v5.0.0 / Most relevant details / Major Changes in v5
  > - **Deprecated API methods removed**: Removed old, deprecated API method signatures from Express v3/v4.

- [5.0.0](https://github.com/expressjs/express/releases/tag/v5.0.0)
  > Express v5.0.0 / Most relevant details / Major Changes in v5
  > For a complete list of breaking changes and API deprecations, see the [migration guide](https://expressjs.com/en/guide/migrating-5.html).


Test command: `npm test`

No test failures were reported.

Installation: Installation completed.

Usage-at-risk scan:
express@5.1.0 usage scan (installed: 5.1.0)
Coverage: 43 uses, 43 resolved, 0 unresolved, 0 parse errors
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
    "changed_tests": [],
    "output_tail": [
      "    \"webpack\": \"4.46.0\",",
      "    \"webpack-cli\": \"4.10.0\",",
      "    \"webpack-merge\": \"5.9.0\",",
      "    \"wurl\": \"2.5.4\"",
      "  },",
      "  \"optionalDependencies\": {",
      "    \"bufferutil\": \"4.0.7\",",
      "    \"utf-8-validate\": \"6.0.3\"",
      "  },",
      "  \"packageManager\": \"yarn@3.6.1\"",
      "}",
      "> HedgeDoc@1.9.9 mocha-suite",
      "> NODE_ENV=test CMD_DB_URL=\"sqlite::memory:\" mocha --exit",
      "2026-12-01T11:16:44.890Z warn: \tNeither 'domain' nor 'CMD_DOMAIN' is configured. This can cause issues with various components.",
      "Hint: Make sure 'protocolUseSSL' and 'urlAddPort' or 'CMD_PROTOCOL_USESSL' and 'CMD_URL_ADDPORT' are configured properly.",
      "2026-12-01T11:16:44.891Z warn: \tSession secret not set. Using random generated one. Please set `sessionSecret` in your config.json file. All users will be logged out.",
      "  Content security policies",
      "    ✔ Disable Google Analytics",
      "    ✔ Enable Google Analytics",
      "    ✔ Disable Disqus",
      "    ✔ Enable Disqus",
      "    ✔ Include dropbox if configured",
      "    ✔ Set ReportURI",
      "    ✔ Set own directives",
      "    ✔ Unchanged hash for reveal.js speaker notes plugin",
      "  generateAvatarURL() gravatar enabled",
      "    ✔ should return correct urls",
      "    ✔ should return correct urls for names with spaces",
      "  generateAvatarURL() gravatar disabled",
      "    ✔ should return correct urls",
      "    ✔ should return correct urls for names with spaces",
      "  User Sequelize model",
      "    ✔ stores a password hash on creation and verifies that password (160ms)",
      "    ✔ can cope with password stored in standard scrypt header format (44ms)",
      "    ✔ deals with various characters correctly (251ms)",
      "  15 passing (547ms)",
      "(node:350751) [DEP0170] DeprecationWarning: The URL sqlite::memory: is invalid. Future versions of Node.js will throw an error.",
      "(Use `node --trace-deprecation ...` to show where the warning was created)",
      "(sequelize) Warning: SQLite does not support TEXT with options. Plain `TEXT` will be used instead. ",
      ">> Check: https://www.sqlite.org/datatype3.html"
    ],
    "errors": []
  },
  "oracle": {
    "status": "drifted",
    "drifted": true,
    "targets": [
      {
        "id": "http",
        "passed": 1,
        "total": 2,
        "failing_cases": [
          "example-001-get-root"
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
