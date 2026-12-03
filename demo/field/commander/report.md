# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| node@20 | Node | Runtime | node | 18.20.8 | 20.20.0 |

---

## node@20

**Verdict:** verified

### Planned upgrade

- Subject: node (Node Runtime)
- Version: `18.20.8` → `20.20.0`
- Run state: verified
- Release notes: `https://nodejs.org/en/blog/release/v20.20.0`
- Branch: `upgrade-anything/node@20`

### Tests before upgrade

- Command: `npm exec --offline -- jest --runInBand &amp;&amp; npm run check:type:ts &amp;&amp; npm run test-esm`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
PASS tests/help.commandTerm.test.js
PASS tests/help.visibleGlobalOptions.test.js
PASS tests/help.commandUsage.test.js
PASS tests/command.error.test.js
PASS tests/options.registerClash.test.js
PASS tests/program.test.js
PASS tests/command.addHelpOption.test.js
PASS tests/command.showSuggestionAfterError.test.js
PASS tests/option.chain.test.js
PASS tests/command.registerClash.test.js
PASS tests/help.subcommandDescription.test.js
PASS tests/command.createOption.test.js
PASS tests/deprecated.test.js
PASS tests/command.onCommand.test.js
PASS tests/command.createArgument.test.js
PASS tests/help.visibleCommands.test.js
PASS tests/ts-imports.test.ts
PASS tests/args.literal.test.js
PASS tests/help.longestOptionTermLength.test.js
PASS tests/command.configureHelp.test.js
PASS tests/help.longestArgumentTermLength.test.js
PASS tests/help.optionTerm.test.js
PASS tests/help.sortCommands.test.js
PASS tests/argument.required.test.js
PASS tests/argument.chain.test.js
PASS tests/createCommand.test.js
PASS tests/command.executableSubcommand.test.js
PASS tests/command.option-misuse.test.js
PASS tests/command.commandHelp.test.js
PASS tests/command.createHelp.test.js
PASS tests/options.bool.small.combined.test.js
PASS tests/command.nested.test.js
PASS tests/command.description.test.js
PASS tests/command.summary.test.js
[999D[K
Test Suites: 102 passed, 102 total
Tests:       1112 passed, 1112 total
Snapshots:   0 total
Time:        9.736 s
Ran all test suites.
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
PASS tests/help.commandTerm.test.js
PASS tests/help.visibleGlobalOptions.test.js
PASS tests/help.commandUsage.test.js
PASS tests/command.error.test.js
PASS tests/options.registerClash.test.js
PASS tests/program.test.js
PASS tests/command.addHelpOption.test.js
PASS tests/command.showSuggestionAfterError.test.js
PASS tests/option.chain.test.js
PASS tests/command.registerClash.test.js
PASS tests/help.subcommandDescription.test.js
PASS tests/command.createOption.test.js
PASS tests/deprecated.test.js
PASS tests/command.onCommand.test.js
PASS tests/command.createArgument.test.js
PASS tests/help.visibleCommands.test.js
PASS tests/ts-imports.test.ts
PASS tests/args.literal.test.js
PASS tests/help.longestOptionTermLength.test.js
PASS tests/command.configureHelp.test.js
PASS tests/help.longestArgumentTermLength.test.js
PASS tests/help.optionTerm.test.js
PASS tests/help.sortCommands.test.js
PASS tests/argument.required.test.js
PASS tests/argument.chain.test.js
PASS tests/createCommand.test.js
PASS tests/command.executableSubcommand.test.js
PASS tests/command.option-misuse.test.js
PASS tests/command.commandHelp.test.js
PASS tests/command.createHelp.test.js
PASS tests/options.bool.small.combined.test.js
PASS tests/command.nested.test.js
PASS tests/command.description.test.js
PASS tests/command.summary.test.js
[999D[K
Test Suites: 102 passed, 102 total
Tests:       1112 passed, 1112 total
Snapshots:   0 total
Time:        9.444 s
Ran all test suites.
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed
- `cli-003`: 1 / 1 cases passed
- `cli-004`: 1 / 1 cases passed
- `cli-005`: 1 / 1 cases passed

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
