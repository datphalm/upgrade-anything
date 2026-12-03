# Behavior replay on real upgrades, December 3, 2026

25 real dependency upgrades in 12 open-source Python projects, run without an agent
(`up <package>@<version> --rounds 0`). Each project was frozen at a pinned commit with
the old version installed (`freeze --calls`), so the gate compares the full test suite
and every recorded Python call before and after the upgrade. Raw results:
[`results.json`](results.json).

| | Upgrades | Tests | Recorded calls |
| --- | ---: | ---: | ---: |
| Application bumps merged upstream (searxng, healthchecks) | 12 | 339–1,789 per run | 414–736 per run |
| Library bumps inside 10 libraries and CLIs | 13 | 55–4,287 per run | 4–806 per run |
| **Total** | **25** | | **11,366** |

## Results

- **23 verified.** Every test kept its outcome and every comparable recorded call
  returned the same value. **No false alarms**: the control replay (original code on
  the upgraded checkout) absorbed clock, Git and random-value noise, which flagged
  6 of 6 searxng bumps before it existed.
- **2 regressions, both broken tests**, which is what an agent would be asked to repair:
  - `healthchecks`, pyotp 2.12: the suite fails after the bump.
  - `python-user-agents`, ua-parser 0.10 → 0.18: the import path the project uses is
    gone (`ModuleNotFoundError`), so 55 tests drop to 1 and 20 recorded calls fail.
- **0 silent behavior changes** in this set. A silent change, where every test passes
  but recorded results differ, is the case only behavior replay can catch. It is real
  but uncommon: the four field cases in the [main README](../../../README.md#green-tests-are-not-the-same-behavior)
  are where it happened.

| Project | Upgrade | Tests | Calls compared | Verdict |
| --- | --- | ---: | ---: | --- |
| arrow | python-dateutil 2.9.0.post0 → 4.0.0 | 1,904 | 58 | verified |
| clean-text | emoji 2.1.0 → 2.15.0 | 73 | 422 | verified |
| clean-text | ftfy 6.0.3 → 6.3.1 | 73 | 422 | verified |
| csvkit | agate 1.12.0 → 1.14.2 | 371 | 136 | verified |
| python-email-validator | idna 3.3 → 3.10 | 344 | 351 | verified |
| Flask-WTF | WTForms 3.0.1 → 3.3.2 | 85 | 4 | verified |
| python-ftfy | wcwidth 0.2.5 → 0.2.13 | 346 | 806 | verified |
| python-markdownify | beautifulsoup4 4.10.0 → 4.15.0 | 95 | 83 | verified |
| python-markdownify | beautifulsoup4 4.12.3 → 4.13.4 | 95 | 83 | verified |
| mdformat | markdown-it-py 2.2.0 → 3.0.0 | 4,287 | 621 | verified |
| sqlite-utils | python-dateutil 2.9.0.post0 → 4.0.0 | 1,647 | 634 | verified |
| sqlite-utils | tabulate 0.8.10 → 0.9.0 | 1,647 | 634 | verified |
| python-user-agents | ua-parser 0.10.0 → 0.18.0 | 55 → 1 | 92 | regression (tests) |
| healthchecks | cronsim, cronsim, oncalendar, Django 6.1, PyJWT 2.12 | 1,690–1,789 | 414–444 | verified ×5 |
| healthchecks | pyotp 2.12 | 1,787 | 444 | regression (tests) |
| searxng | python-dateutil 3, lxml 6.1, markdown-it-py 4.2 and 4.3, PyYAML 6.0.4, typer 0.29 | 339–363 | 728–736 | verified ×6 |

## What the run fixed in upgrade-anything

Running real projects found four defects, all fixed before these results were recorded:

- A range such as `beautifulsoup4>=4.9,<5` made the upgrade start at the newest allowed
  version ("already at target"). It now starts from the installed version when the range
  allows it.
- The upgraded worktree built a fresh environment from the manifest only, so test tools
  installed by hand (pytest) were missing and unpinned packages could float. It now starts
  from the baseline environment's exact package versions, minus the upgraded package.
- A Poetry dependency declared as a list of constraints (`scipy = [{...}, {...}]`) made
  the whole `pyproject.toml` unreadable.
- On Windows without `sh` on PATH, test commands could not start; Git for Windows' `sh`
  is now used.

## Excluded runs

Runs whose baseline suite was not green on the old version, or could not be installed,
are excluded, because the gate cannot attribute a change to the upgrade. On Python 3.14,
nine runs failed before the upgrade (rich, py-moneyed ×2, cookiecutter ×2, arrow with
coverage options, tldextract ×2, mkdocs) and four could not install the old version
(agate's PyICU, PyYAML 6.0, and old pins of pytz and docutils that conflict with
dateparser and readme_renderer). Four candidates no longer depend on the library chosen
for them, which the tool reported as "matched 0 ecosystems" (binaryornot/chardet,
sql-metadata/sqlparse; python-slugify/Unidecode and langcodes/language-data declare it
only as an optional extra, which the inventory does not read yet).

readme_renderer with Pygments 2.12 → 2.19 replayed 7 changed calls (Pygments 2.14 added
whitespace tokens to highlighted HTML), but it is excluded too: the project's fixtures
already expect the new output, so the same 7 fixture tests failed on the old version.
