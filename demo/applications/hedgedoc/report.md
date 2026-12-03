# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| express@4 | Node | Package | express | 4.18.2 | 4.22.3 |
| express@5 | Node | Package | express | 4.22.3 | 5.1.0 |

---

## express@5

**Verdict:** verified

### Planned upgrade

- Subject: express (Node Package)
- Version: `4.22.3` → `5.1.0`
- Run state: verified
- Release notes: `https://github.com/expressjs/express`
- Branch: `upgrade-anything/express@5`

### Tests before upgrade

- Command: `npm test`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
    "webpack": "4.46.0",
    "webpack-cli": "4.10.0",
    "webpack-merge": "5.9.0",
    "wurl": "2.5.4"
  },
  "optionalDependencies": {
    "bufferutil": "4.0.7",
    "utf-8-validate": "6.0.3"
  },
  "packageManager": "yarn@3.6.1"
}
> HedgeDoc@1.9.9 mocha-suite
> NODE_ENV=test CMD_DB_URL="sqlite::memory:" mocha --exit
2026-12-01T11:02:31.724Z warn: 	Neither 'domain' nor 'CMD_DOMAIN' is configured. This can cause issues with various components.
Hint: Make sure 'protocolUseSSL' and 'urlAddPort' or 'CMD_PROTOCOL_USESSL' and 'CMD_URL_ADDPORT' are configured properly.
2026-12-01T11:02:31.726Z warn: 	Session secret not set. Using random generated one. Please set `sessionSecret` in your config.json file. All users will be logged out.
  Content security policies
    ✔ Disable Google Analytics
    ✔ Enable Google Analytics
    ✔ Disable Disqus
    ✔ Enable Disqus
    ✔ Include dropbox if configured
    ✔ Set ReportURI
    ✔ Set own directives
    ✔ Unchanged hash for reveal.js speaker notes plugin
  generateAvatarURL() gravatar enabled
    ✔ should return correct urls
    ✔ should return correct urls for names with spaces
  generateAvatarURL() gravatar disabled
    ✔ should return correct urls
    ✔ should return correct urls for names with spaces
  User Sequelize model
    ✔ stores a password hash on creation and verifies that password (157ms)
    ✔ can cope with password stored in standard scrypt header format
    ✔ deals with various characters correctly (229ms)
  15 passing (503ms)
(node:324005) [DEP0170] DeprecationWarning: The URL sqlite::memory: is invalid. Future versions of Node.js will throw an error.
(Use `node --trace-deprecation ...` to show where the warning was created)
(sequelize) Warning: SQLite does not support TEXT with options. Plain `TEXT` will be used instead. 
>> Check: https://www.sqlite.org/datatype3.html
```

### Agent rounds and gate evaluations

Agent repair rounds started: 1.

#### Evaluation 1 — initial evaluation

- Verdict: unverified
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: unverified
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

- Verdict: unverified
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: unverified
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 3 — at agent round 1

- Verdict: regression
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: drifted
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
    "webpack": "4.46.0",
    "webpack-cli": "4.10.0",
    "webpack-merge": "5.9.0",
    "wurl": "2.5.4"
  },
  "optionalDependencies": {
    "bufferutil": "4.0.7",
    "utf-8-validate": "6.0.3"
  },
  "packageManager": "yarn@3.6.1"
}
> HedgeDoc@1.9.9 mocha-suite
> NODE_ENV=test CMD_DB_URL="sqlite::memory:" mocha --exit
2026-12-01T11:28:29.143Z warn: 	Neither 'domain' nor 'CMD_DOMAIN' is configured. This can cause issues with various components.
Hint: Make sure 'protocolUseSSL' and 'urlAddPort' or 'CMD_PROTOCOL_USESSL' and 'CMD_URL_ADDPORT' are configured properly.
2026-12-01T11:28:29.145Z warn: 	Session secret not set. Using random generated one. Please set `sessionSecret` in your config.json file. All users will be logged out.
  Content security policies
    ✔ Disable Google Analytics
    ✔ Enable Google Analytics
    ✔ Disable Disqus
    ✔ Enable Disqus
    ✔ Include dropbox if configured
    ✔ Set ReportURI
    ✔ Set own directives
    ✔ Unchanged hash for reveal.js speaker notes plugin
  generateAvatarURL() gravatar enabled
    ✔ should return correct urls
    ✔ should return correct urls for names with spaces
  generateAvatarURL() gravatar disabled
    ✔ should return correct urls
    ✔ should return correct urls for names with spaces
  User Sequelize model
    ✔ stores a password hash on creation and verifies that password (186ms)
    ✔ can cope with password stored in standard scrypt header format (40ms)
    ✔ deals with various characters correctly (250ms)
  15 passing (561ms)
(node:355995) [DEP0170] DeprecationWarning: The URL sqlite::memory: is invalid. Future versions of Node.js will throw an error.
(Use `node --trace-deprecation ...` to show where the warning was created)
(sequelize) Warning: SQLite does not support TEXT with options. Plain `TEXT` will be used instead. 
>> Check: https://www.sqlite.org/datatype3.html
```


### Behavior drift

Oracle status: **clean**.

- `http`: 2 / 2 cases passed

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
