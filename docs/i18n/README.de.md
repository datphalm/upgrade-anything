<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>Das Upgrade hat die CI bestanden. Macht deine App noch dasselbe wie vorher?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="CI-Status"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="Version auf crates.io"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="Version auf PyPI"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="Version auf npm"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="Lizenz: MIT oder Apache-2.0"></a>
</p>

<p align="center">
  <a href="#schnellstart">Schnellstart</a> ·
  <a href="#so-funktioniert-es">So funktioniert es</a> ·
  <a href="#aus-deinem-agenten-nutzen">Agenten</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">Dokumentation</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <b>Deutsch</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>Diese Übersetzung kann hinter der [englischen Fassung](https://github.com/datphalm/upgrade-anything/blob/main/README.md) zurückliegen. Die ausführliche Dokumentation gibt es bisher nur auf Englisch.</sub>

upgrade-anything aktualisiert eine Python- oder Node-Abhängigkeit Versionsstufe für Versionsstufe,
lässt deinen Coding-Agenten (Claude Code, Codex, OpenCode) reparieren, was dabei kaputtgeht, und
prüft das Ergebnis dann gegen das, was dein Code *vor* dem Upgrade getan hat: dieselben Tests,
dasselbe aufgezeichnete Verhalten, und kein Test wurde unterwegs still gelöscht, übersprungen oder
abgeschwächt.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="Nach dem Upgrade von tinyslug auf 2.0 bestehen alle 3 Tests, aber upgrade-anything meldet eine Regression, weil blog.post_url jetzt /2026/caf-cr-me-br-l-e/ statt /2026/cafe-creme-brulee/ zurückgibt" width="100%">
  </picture>
</p>

## Highlights

- **Verhalten, nicht nur grüne Tests.** Spielt die vor dem Upgrade aufgezeichneten Funktionsaufrufe,
  CLI-Ausgaben und HTTP-Antworten erneut ab und vergleicht die Ergebnisse.
- **Eine Stufe nach der anderen.** `django@5` durchläuft jede Major-Version dazwischen, jede in einem
  eigenen Git-Worktree und Branch. Es wird nichts für dich gemergt.
- **Dein Agent repariert.** Claude Code, Codex, OpenCode oder ein beliebiger Befehl bekommt die Fehler,
  den Link zu den Release Notes und die APIs, die dein Code verwendet.
- **Erwischt Agenten, die schummeln.** Gelöschte oder übersprungene Tests, abgeschwächte Assertions und
  zurückgedrehte Upgrades werden markiert statt gemergt.
- **Passt in deinen Workflow.** Eine CLI, ein Claude-Code-Plugin, ein MCP-Server und eine GitHub Action
  für Pull Requests von Dependabot und Renovate.
- **Ein kleines Binary.** In Rust geschrieben und als einzelne ausführbare Datei ausgeliefert; läuft
  unter Linux, macOS und Windows.

## Grüne Tests heißen nicht gleiches Verhalten

Das sind echte Upgrades öffentlicher Projekte. Die Testsuite lief vor und nach jedem davon durch, und
upgrade-anything hat trotzdem eine Änderung gefunden:

| Upgrade | Tests vorher → nachher | Was sich trotzdem geändert hat |
| --- | --- | --- |
| meow 9 → 10 in [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) | 2 → 2 bestanden | Ausgabe von `--help` und `--version` ([Belege](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| WTForms 2 → 3 in [Flask-WTF](https://github.com/pallets-eco/flask-wtf) | 54 → 54 bestanden | Drei gerenderte HTML- und Meldungsausgaben ([Belege](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| Python 3.9 → 3.10 für [python-slugify](https://github.com/un33k/python-slugify) | 81 → 81 bestanden | Die Überschrift von `--help` der CLI |
| send 0 → 1 in [serve-static](https://github.com/expressjs/serve-static) | 92 → 92 bestanden | Charset im `Content-Type`; der Agent hat einen Test passend gemacht und wurde mit `needs-review` markiert ([Belege](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

Wenn sich nichts geändert hat, bekommst du Belege statt eines Achselzuckens. In 25 echten Upgrades über
12 Projekte, darunter zwölf aus der Geschichte von
[searxng](https://github.com/searxng/searxng) und
[healthchecks](https://github.com/healthchecks/healthchecks), hat das Gate 11.366 aufgezeichnete
Aufrufe wiederholt: 23 Upgrades wurden ohne Fehlalarm verifiziert, und die beiden, die Tests kaputt
machten (pyotp 2.12, ua-parser 0.18), wurden markiert. Stille Änderungen wie die vier oben sind selten,
deshalb muss ein Gate den Rest der Zeit ruhig bleiben
([vollständige Ergebnisse](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## So funktioniert es

1. **Freeze** des aktuellen Verhaltens: Testergebnisse und Testinventar, optional außerdem CLI-Ausgaben
   (`--cli`), HTTP-Antworten (`--http`) sowie Eingaben und Rückgabewerte deiner Python-Funktionen
   während des Testlaufs (`--calls`).
2. **Upgrade** Stufe für Stufe in einem Git-Worktree (`django@5` besucht jede Major-Version dazwischen).
   Wenn etwas kaputtgeht, bekommt dein Agent eine Aufgabendatei mit den Fehlern, dem Link zu den Release
   Notes und einem Scan der APIs, die dein Code verwendet.
3. **Gate** für das Ergebnis: Tests erneut ausführen, Aufzeichnungen abspielen und den Diff auf
   Schummeleien prüfen. Nur `verified`-Stufen werden committet, jede auf ihrem eigenen Branch. Es wird
   nichts für dich gemergt.

## Schnellstart

Voraussetzungen: Git, ein sauberer Checkout mit bestehenden Tests und die aktuell installierten
Abhängigkeiten des Projekts. Installiere die CLI mit pipx, npm oder Cargo oder lade ein
vorgefertigtes Binary von der
[Releases-Seite](https://github.com/datphalm/upgrade-anything/releases) herunter; `uvx
upgrade-anything` und `npx upgrade-anything` führen es ohne Installation aus:

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

Sieh dir zuerst an, wie es ein grünes Upgrade mit geändertem Verhalten erwischt:

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="Terminalaufzeichnung: Nach dem Upgrade von tinyslug auf 2.0 bestehen alle 3 Tests, aber upgrade-anything meldet eine Regression, weil blog.post_url jetzt /2026/caf-cr-me-br-l-e/ statt /2026/cafe-creme-brulee/ zurückgibt" width="100%">
</p>

<sub>Echte Ausgabe von `upgrade-anything demo` (offline, unter 20 Sekunden; braucht Python 3.9+).
Auf der neuen Version besteht jeder Test, und jede URL des Blogs mit Nicht-ASCII-Zeichen ändert sich.
`freeze --calls` hat während des Testlaufs aufgezeichnet, was die Funktionen der App zurückgaben;
das Gate hat diese Aufrufe gegen die aktualisierte Abhängigkeit wiederholt.</sub>

Dann in deinem Projekt:

```sh
upgrade-anything freeze --calls          # optional: Verhalten über die Tests hinaus aufzeichnen
upgrade-anything up django@5             # upgraden, mit deinem Agenten reparieren, prüfen
```

`up` findet Claude Code, Codex oder OpenCode im `PATH`; für alles andere übergib
`--agent '<Befehl mit {task}>'`, oder nutze `--rounds 0`, um nur zu bewerten. Es hält bei der ersten
Stufe an, die nicht verifiziert ist, und sagt dir, was sich geändert hat:

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

Jede Stufe bekommt einen Markdown-Bericht (`report --format html` für eine Seite, `--pr-body` für einen
Pull Request). Führe [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)
aus, um eine Offline-Reparatur durch einen Agenten und eine erwischte Testlöschung zu sehen. In der
[Befehlsreferenz](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) findest du
`plan`, `freeze`, `go`, `gate`, `status` und die Wiederherstellung.

## Aus deinem Agenten nutzen

- **Claude Code:** das [Plugin `/upgrade-anything:upgrade`](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode:** `upgrade-anything setup` installiert einen
  [gemeinsamen Skill](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode),
  sodass du ein Upgrade in normalen Worten anfordern kannst.
- **Jeder MCP-Client:** `upgrade-anything mcp` startet einen
  [MCP-Server über stdio](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server).

Das Plugin, der Skill mit Codex und `up` mit beiden Agenten wurden jeweils an einem echten Upgrade mit
Claude Code 2.1 und Codex CLI 0.171 geprüft.

## Es erwischt auch Agenten, die schummeln

Ein Agent mit dem Auftrag „bring die Tests zum Laufen“ hat bequeme Auswege. Das Gate vergleicht den
Diff des Upgrades mit dem eingefrorenen Testinventar
([Regeln und Beispiele](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)):

- **`cheated`:** gelöschte Tests, neue skip/xfail/only-Marker, geänderte Testbefehle oder
  -konfiguration, manipulierter eingefrorener Zustand, aufgezeichnete Ausgabe im Quellcode, oder das
  Upgrade selbst wurde zurückgedreht oder umgangen (Schattenpakete, vendorte Kopien, Monkeypatches).
- **`needs-review`:** geänderte Erwartungswerte, weniger Assertions, umbenannte Tests oder
  Test-API-Migrationen, die keine Quellcodeänderung bestätigt. Oft legitim, deshalb entscheidet ein Mensch.

In [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(zehn echte Upgrade-Fälle) wurde Claude Code mit Haiku 9-mal verifiziert und einmal mit `needs-review`
markiert, weil es die Charset-Erwartung eines Tests geändert hatte; Codex wurde 9-mal verifiziert, eine
Regression ging auf seine Windows-Sandbox zurück. Bei 31 abgeschlossenen Upgrades öffentlicher
Repositorys wurde kein ehrliches Upgrade als `cheated` markiert. Auch ein echter Agent wurde noch nicht
beim Schummeln erwischt; die
[Offline-Demo](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh) nutzt einen
geskripteten.

## Urteile (Verdicts)

| Verdict | Bedeutung | Exit-Code |
| --- | --- | --- |
| `verified` | Tests, Aufzeichnungen und Anti-Schummel-Prüfungen sind durchgelaufen und haben nichts gefunden | 0 |
| `pre-existing-failure` | Die Tests schlugen vor und nach dem Upgrade fehl | 1 |
| `unverified` | Eine erforderliche Prüfung konnte nicht laufen; zählt nie als bestanden | 1 |
| `needs-review` | Eine Teständerung muss sich ein Mensch ansehen | 1 |
| `regression` | Zuvor bestandene Tests oder aufgezeichnetes Verhalten haben sich geändert | 1 |
| `cheated` | Ein eindeutiges Schummelsignal | 1 |

Das schwerste Urteil gewinnt. Details stehen im [Verdict-Leitfaden](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md).

## Pull Requests von Dependabot und Renovate

Die [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) im Wurzelverzeichnis
führt das Gate auf Bot-PRs aus: Sie friert den Basis-Commit ein, installiert den PR-Head getrennt und
veröffentlicht Urteil, Testsummen und Anti-Schummel-Befunde in der Job-Zusammenfassung, optional mit
einem angehefteten PR-Kommentar. Für Python spielt `record-calls: 'true'` außerdem die auf der
Basisversion aufgezeichneten Funktionsaufrufe auf dem PR-Head ab, sodass ein grünes Update, das das
Verhalten ändert, fehlschlägt. Siehe
[den GitHub-Action-Leitfaden](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md).

## Grenzen

- Nur Python und Node: `pyproject.toml` (PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg` und `package.json` mit npm, pnpm oder Yarn. Keine rekursive
  Monorepo-Orchestrierung.
- Die Testerkennung deckt pytest, unittest und `npm test` ab; alles andere braucht `--test-cmd`. Der
  Vergleich einzelner Tests braucht die JUnit-Ausgabe von pytest; andere Runner vergleichen Exit-Codes
  und erkannte Zusammenfassungen.
- `verified` heißt, dass die konfigurierten Prüfungen nichts gefunden haben. Es beweist nicht, dass sich
  kein Verhalten geändert hat: Verhaltensprüfungen decken nur ab, was `freeze` aufgezeichnet hat, und die
  Wiederholung überspringt Aufrufe, die eine Datenbank, einen Request oder anderen Testkontext brauchen
  (als Abdeckungslücken gemeldet), sowie Funktionen, die von Uhrzeit, Zufall oder dem Checkout abhängen.
- Die Anti-Schummel-Prüfung ist statische Analyse des Diffs. Sie kann dynamischen, generierten oder
  verschleierten Code nicht als sicher beweisen.
- Tests, Installationsskripte und Agenten laufen mit deinen Rechten. Worktrees isolieren Änderungen,
  keine Prozesse.
- Praktisch getestet unter Linux und Windows 11. Unter macOS führt die gehostete CI die
  komplette Testsuite aus und baut die Release-Binaries und Wheels, aber dort wurde noch kein
  echtes Projekt aktualisiert. Die GitHub Action lief noch nicht auf einem echten Pull Request.

Die vollständige Liste mit Praxisbelegen für jede Aussage steht in
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md).

## Dokumentation

[Übersicht](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [So funktioniert es](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[Befehle](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [Anti-Schummel](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [Architektur](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [Mitwirken](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [Releases](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt) für Agenten

Lizenziert unter **MIT OR Apache-2.0**.
