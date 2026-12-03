# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| vitest@3 | Node | Package | vitest | 2.1.9 | 3.2.4 |

---

## vitest@3

**Verdict:** verified

### Planned upgrade

- Subject: vitest (Node Package)
- Version: `2.1.9` → `3.2.4`
- Run state: verified
- Release notes: `https://github.com/vitest-dev/vitest`
- Branch: `upgrade-anything/vitest@3`

### Tests before upgrade

- Command: `pnpm test`
- Exit code: 0
- Recorded outcomes: unavailable

Baseline output tail:

```
> ufo@1.5.4 test /work/upgrade-anything/.field/m27-ufo
> pnpm lint && vitest run --typecheck
> ufo@1.5.4 lint /work/upgrade-anything/.field/m27-ufo
> eslint . && prettier -c src test
Checking formatting...
All matched files use Prettier code style!
[7m[1m[36m RUN [39m[22m[27m [36mv2.0.3[39m [90m/work/upgrade-anything/.field/m27-ufo[39m
 [32m✓[39m test/query.test.ts [2m ([22m[2m29 tests[22m[2m)[22m[90m 8[2mms[22m[39m
 [32m✓[39m test/parse.test.ts [2m ([22m[2m55 tests[22m[2m)[22m[90m 12[2mms[22m[39m
 [32m✓[39m test/encoding.test.ts [2m ([22m[2m58 tests[22m[2m)[22m[90m 19[2mms[22m[39m
 [32m✓[39m test/utilities.test.ts [2m ([22m[2m98 tests[22m[2m)[22m[90m 29[2mms[22m[39m
 [32m✓[39m test/normalize.test.ts [2m ([22m[2m65 tests[22m[2m)[22m[90m 37[2mms[22m[39m
 [32m✓[39m test/trailing-slash.test.ts [2m ([22m[2m45 tests[22m[2m)[22m[90m 20[2mms[22m[39m
 [32m✓[39m test/url.test.ts [2m ([22m[2m6 tests[22m[2m)[22m[90m 9[2mms[22m[39m
 [32m✓[39m test/resolve.test.ts [2m ([22m[2m12 tests[22m[2m)[22m[90m 12[2mms[22m[39m
 [32m✓[39m test/join.test.ts [2m ([22m[2m45 tests[22m[2m)[22m[90m 6[2mms[22m[39m
 [32m✓[39m test/base.test.ts [2m ([22m[2m24 tests[22m[2m)[22m[90m 9[2mms[22m[39m
 [32m✓[39m test/double-slash.test.ts [2m ([22m[2m5 tests[22m[2m)[22m[90m 2[2mms[22m[39m
 [32m✓[39m test/is-same.test.ts [2m ([22m[2m5 tests[22m[2m)[22m[90m 2[2mms[22m[39m
 [32m✓[39m test/types.test-d.ts [2m ([22m[2m2 tests[22m[2m)[22m[90m 5[2mms[22m[39m
 [32m✓[39m test/punycode.test.ts [2m ([22m[2m24 tests[22m[2m)[22m[90m 13[2mms[22m[39m
[2m Test Files [22m [1m[32m14 passed[39m[22m[90m (14)[39m
[2m      Tests [22m [1m[32m473 passed[39m[22m[90m (473)[39m
[2mType Errors [22m [2mno errors[22m
[2m   Start at [22m 13:42:41
[2m   Duration [22m 1.15s[2m (transform 395ms, setup 1ms, collect 1.03s, tests 183ms, environment 3ms, prepare 1.05s)[22m
[33mTesting types with tsc and vue-tsc is an experimental feature.
Breaking changes might not follow SemVer, please pin Vitest's version when using it.[39m
```

### Agent rounds and gate evaluations

Agent repair rounds started: 0.

#### Evaluation 1 — initial evaluation

- Verdict: regression
- Tests: regression (baseline exit 0, current exit 1)
- Oracle: not recorded
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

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
> ufo@1.5.4 test /work/upgrade-anything/.field/m27-ufo/.upgrade/worktrees/vitest@3
> pnpm lint && vitest run --typecheck
> ufo@1.5.4 lint /work/upgrade-anything/.field/m27-ufo/.upgrade/worktrees/vitest@3
> eslint . && prettier -c src test
Checking formatting...
All matched files use Prettier code style!
[1m[46m RUN [49m[22m [36mv3.2.4 [39m[90m/work/upgrade-anything/.field/m27-ufo/.upgrade/worktrees/vitest@3[39m
 [32m✓[39m test/encoding.test.ts [2m([22m[2m58 tests[22m[2m)[22m[32m 10[2mms[22m[39m
 [32m✓[39m test/query.test.ts [2m([22m[2m29 tests[22m[2m)[22m[32m 20[2mms[22m[39m
 [32m✓[39m test/parse.test.ts [2m([22m[2m55 tests[22m[2m)[22m[32m 47[2mms[22m[39m
 [32m✓[39m test/normalize.test.ts [2m([22m[2m65 tests[22m[2m)[22m[32m 25[2mms[22m[39m
 [32m✓[39m test/utilities.test.ts [2m([22m[2m98 tests[22m[2m)[22m[32m 25[2mms[22m[39m
 [32m✓[39m test/trailing-slash.test.ts [2m([22m[2m45 tests[22m[2m)[22m[32m 26[2mms[22m[39m
 [32m✓[39m test/join.test.ts [2m([22m[2m45 tests[22m[2m)[22m[32m 9[2mms[22m[39m
 [32m✓[39m test/base.test.ts [2m([22m[2m24 tests[22m[2m)[22m[32m 9[2mms[22m[39m
 [32m✓[39m test/url.test.ts [2m([22m[2m6 tests[22m[2m)[22m[32m 14[2mms[22m[39m
 [32m✓[39m test/resolve.test.ts [2m([22m[2m12 tests[22m[2m)[22m[32m 11[2mms[22m[39m
 [32m✓[39m test/double-slash.test.ts [2m([22m[2m5 tests[22m[2m)[22m[32m 7[2mms[22m[39m
 [32m✓[39m test/punycode.test.ts [2m([22m[2m24 tests[22m[2m)[22m[32m 20[2mms[22m[39m
 [32m✓[39m test/is-same.test.ts [2m([22m[2m5 tests[22m[2m)[22m[32m 8[2mms[22m[39m
 [32m✓[39m [44m[1m TS [22m[49m test/types.test-d.ts [2m([22m[2m2 tests[22m[2m)[22m
[2m Test Files [22m [1m[32m14 passed[39m[22m[90m (14)[39m
[2m      Tests [22m [1m[32m473 passed[39m[22m[90m (473)[39m
[2mType Errors [22m [2mno errors[22m
[2m   Start at [22m 13:42:53
[2m   Duration [22m 3.05s[2m (transform 386ms, setup 0ms, collect 1.50s, tests 233ms, environment 4ms, prepare 2.11s, typecheck 2.94s)[22m
[33mTesting types with tsc and vue-tsc is an experimental feature.
Breaking changes might not follow SemVer, please pin Vitest's version when using it.[39m
```


### Behavior drift

No CLI or HTTP behavior recording exists in the baseline.

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
