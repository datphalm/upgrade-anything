<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>La mise à jour a passé la CI. Votre application fait-elle toujours la même chose ?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="Statut de la CI"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="Version sur crates.io"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="Version sur PyPI"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="Version sur npm"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="Licence : MIT ou Apache-2.0"></a>
</p>

<p align="center">
  <a href="#démarrage-rapide">Démarrage rapide</a> ·
  <a href="#comment-ça-marche">Comment ça marche</a> ·
  <a href="#utilisation-depuis-votre-agent">Agents</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">Documentation</a>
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
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <b>Français</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>Cette traduction peut être en retard sur la [version anglaise](https://github.com/datphalm/upgrade-anything/blob/main/README.md). La documentation détaillée n'existe pour l'instant qu'en anglais.</sub>

upgrade-anything met à jour une dépendance Python ou Node un palier de version à la fois, laisse
votre agent de programmation (Claude Code, Codex, OpenCode) réparer ce qui casse, puis compare le
résultat à ce que faisait votre code *avant* la mise à jour : les mêmes tests, le même comportement
enregistré, et aucun test supprimé, ignoré ou affaibli en douce au passage.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="Les 3 tests passent après la mise à jour de tinyslug vers 2.0, mais upgrade-anything signale une régression car blog.post_url renvoie désormais /2026/caf-cr-me-br-l-e/ au lieu de /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## Points forts

- **Le comportement, pas seulement des tests au vert.** Rejoue les appels de fonctions, la sortie de la
  CLI et les réponses HTTP enregistrés avant la mise à jour, et compare les résultats.
- **Un palier à la fois.** `django@5` passe par chaque version majeure intermédiaire, chacune dans son
  propre worktree et sa propre branche Git. Rien n'est fusionné à votre place.
- **Votre agent fait la réparation.** Claude Code, Codex, OpenCode ou n'importe quelle commande reçoit
  les échecs, le lien vers les notes de version et les API utilisées par votre code.
- **Repère les agents qui trichent.** Les tests supprimés ou ignorés, les assertions affaiblies et les
  mises à jour annulées sont signalés, pas fusionnés.
- **S'intègre à votre workflow.** Une CLI, un plugin Claude Code, un serveur MCP et une GitHub Action
  pour les pull requests de Dependabot et Renovate.
- **Un petit binaire.** Écrit en Rust et distribué sous forme d'un seul exécutable ; fonctionne sous
  Linux, macOS et Windows.

## Des tests au vert ne garantissent pas le même comportement

Voici de vraies mises à jour de projets publics. La suite de tests passait avant et après chacune, et
upgrade-anything a quand même détecté un changement :

| Mise à jour | Tests avant → après | Ce qui a changé malgré tout |
| --- | --- | --- |
| meow 9 → 10 dans [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) | 2 → 2 réussis | La sortie de `--help` et `--version` ([preuves](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| WTForms 2 → 3 dans [Flask-WTF](https://github.com/pallets-eco/flask-wtf) | 54 → 54 réussis | Trois sorties HTML et messages rendus ([preuves](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| Python 3.9 → 3.10 pour [python-slugify](https://github.com/un33k/python-slugify) | 81 → 81 réussis | Le titre du `--help` de la CLI |
| send 0 → 1 dans [serve-static](https://github.com/expressjs/serve-static) | 92 → 92 réussis | Le charset du `Content-Type` ; l'agent a modifié un test pour qu'il corresponde, signalé `needs-review` ([preuves](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

Quand rien n'a changé, vous obtenez des preuves plutôt qu'un haussement d'épaules. Sur 25 vraies mises
à jour dans 12 projets, dont douze tirées de l'historique de
[searxng](https://github.com/searxng/searxng) et de
[healthchecks](https://github.com/healthchecks/healthchecks), la porte a rejoué 11 366 appels
enregistrés : 23 mises à jour ont été vérifiées sans fausse alerte, et les deux qui cassaient des tests
(pyotp 2.12, ua-parser 0.18) ont été signalées. Les changements silencieux comme les quatre ci-dessus
sont rares, c'est pourquoi une porte doit rester silencieuse le reste du temps
([résultats complets](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## Comment ça marche

1. **Figer** le comportement actuel : les résultats et l'inventaire des tests et, en option, la sortie
   de la CLI (`--cli`), les réponses HTTP (`--http`) et les entrées et valeurs de retour de vos
   fonctions Python pendant les tests (`--calls`).
2. **Mettre à jour** un palier à la fois dans un worktree Git (`django@5` visite chaque version majeure
   intermédiaire). Quand quelque chose casse, votre agent reçoit un fichier de tâche avec les échecs, le
   lien vers les notes de version et une analyse des API utilisées par votre code.
3. **Passer la porte** : relancer les tests, rejouer les enregistrements et examiner le diff à la
   recherche de triche. Seuls les paliers `verified` sont commités, chacun sur sa propre branche. Rien
   n'est fusionné à votre place.

## Démarrage rapide

Prérequis : Git, une copie de travail propre dont les tests passent, et les dépendances actuelles du
projet installées. Installez la CLI avec pipx, npm ou Cargo, ou téléchargez un binaire précompilé
depuis la [page des versions](https://github.com/datphalm/upgrade-anything/releases) ; `uvx
upgrade-anything` et `npx upgrade-anything` l'exécutent sans installation :

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

Voyez d'abord comment il repère une mise à jour au vert qui change le comportement :

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="Enregistrement de terminal : les 3 tests passent après la mise à jour de tinyslug vers 2.0, mais upgrade-anything signale une régression car blog.post_url renvoie désormais /2026/caf-cr-me-br-l-e/ au lieu de /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>Sortie réelle de `upgrade-anything demo` (hors ligne, moins de 20 secondes ; nécessite Python 3.9+).
Tous les tests passent sur la nouvelle version, et chaque URL du blog contenant des caractères non ASCII
change. `freeze --calls` a enregistré ce que renvoyaient les fonctions de l'application pendant les
tests ; la porte a rejoué ces appels avec la dépendance mise à jour.</sub>

Puis, dans votre projet :

```sh
upgrade-anything freeze --calls          # optionnel : enregistrer le comportement au-delà des tests
upgrade-anything up django@5             # mettre à jour, réparer avec votre agent, passer la porte
```

`up` détecte Claude Code, Codex ou OpenCode dans le `PATH` ; pour tout autre agent, passez
`--agent '<commande contenant {task}>'`, ou utilisez `--rounds 0` pour seulement évaluer. Il s'arrête au
premier palier non vérifié et vous dit ce qui a changé :

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

Chaque palier produit un rapport Markdown (`report --format html` pour une page, `--pr-body` pour une
pull request). Lancez [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)
pour voir une réparation hors ligne par un agent et une suppression de test détectée. Consultez la
[référence des commandes](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) pour
`plan`, `freeze`, `go`, `gate`, `status` et la reprise.

## Utilisation depuis votre agent

- **Claude Code :** le [plugin `/upgrade-anything:upgrade`](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode :** `upgrade-anything setup` installe une
  [skill partagée](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode),
  pour demander une mise à jour avec vos propres mots.
- **Tout client MCP :** `upgrade-anything mcp` lance un
  [serveur MCP en stdio](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server).

Le plugin, la skill avec Codex et `up` avec les deux agents ont chacun été vérifiés sur une vraie mise
à jour avec Claude Code 2.1 et Codex CLI 0.171.

## Il repère aussi les agents qui trichent

Un agent à qui l'on dit « fais passer les tests » dispose de raccourcis faciles. La porte compare le
diff de la mise à jour avec l'inventaire de tests figé
([règles et exemples](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)) :

- **`cheated` :** tests supprimés, nouveaux marqueurs skip/xfail/only, commandes ou configuration de
  tests modifiées, état figé altéré, sortie enregistrée collée dans le code source, ou la mise à jour
  elle-même annulée ou contournée (paquets fantômes, copies vendorisées, monkeypatches).
- **`needs-review` :** valeurs attendues modifiées, moins d'assertions, tests renommés ou migrations
  d'API de test qu'aucun changement du code source ne justifie. Souvent légitime, donc une personne
  tranche.

Dans [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(dix cas réels de mise à jour), Claude Code avec Haiku a été vérifié 9 fois et signalé `needs-review`
une fois pour avoir changé le charset attendu d'un test ; Codex a été vérifié 9 fois, avec une
régression due à son bac à sable Windows. Sur 31 mises à jour terminées de dépôts publics, aucune mise
à jour honnête n'a été marquée `cheated`. Aucun vrai agent n'a encore été pris en train de tricher ; la
[démo hors ligne](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh) utilise un agent
scénarisé.

## Verdicts

| Verdict | Signification | Code de sortie |
| --- | --- | --- |
| `verified` | Les tests, les enregistrements et les contrôles anti-triche sont terminés sans rien trouver | 0 |
| `pre-existing-failure` | Les tests échouaient avant et après la mise à jour | 1 |
| `unverified` | Un contrôle requis n'a pas pu s'exécuter ; jamais considéré comme réussi | 1 |
| `needs-review` | Une modification de test doit être examinée par une personne | 1 |
| `regression` | Des tests qui passaient ou le comportement enregistré ont changé | 1 |
| `cheated` | Un signal de triche clair | 1 |

Le verdict le plus grave l'emporte. Les détails sont dans le [guide des verdicts](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md).

## Pull requests de Dependabot et Renovate

Le fichier [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) à la racine
exécute la porte sur les PR des bots : il fige le commit de base, installe séparément la tête de la PR
et publie le verdict, les totaux de tests et les constats anti-triche dans le résumé du job, avec un
commentaire épinglé optionnel sur la PR. Pour Python, `record-calls: 'true'` rejoue aussi sur la tête de
la PR les appels de fonctions enregistrés avec la version de base, si bien qu'une mise à jour au vert
qui change le comportement échoue. Voir
[le guide de la GitHub Action](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md).

## Limites

- Python et Node uniquement : `pyproject.toml` (PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg`, et `package.json` avec npm, pnpm ou Yarn. Pas d'orchestration récursive de
  monorepos.
- La détection des tests couvre pytest, unittest et `npm test` ; tout le reste nécessite `--test-cmd`.
  La comparaison test par test nécessite la sortie JUnit de pytest ; les autres exécuteurs comparent les
  codes de sortie et les résumés reconnus.
- `verified` signifie que les contrôles configurés n'ont rien trouvé. Cela ne prouve pas que tout le
  comportement est inchangé : les contrôles de comportement ne couvrent que ce que `freeze` a enregistré,
  et le rejeu ignore les appels qui ont besoin d'une base de données, d'une requête ou d'un autre
  contexte de test (signalés comme lacunes de couverture), ainsi que les fonctions qui dépendent de
  l'horloge, du hasard ou de la copie de travail.
- L'anti-triche est une analyse statique du diff. Elle ne peut pas prouver que du code dynamique,
  généré ou obscurci est sûr.
- Les tests, les scripts d'installation et les agents s'exécutent avec vos droits. Les worktrees isolent
  les modifications, pas les processus.
- Testé en conditions réelles sous Linux et Windows 11. Sous macOS, la CI hébergée exécute
  toute la suite de tests et construit les binaires et wheels de la version, mais aucun vrai
  projet n'y a encore été mis à jour. La GitHub Action n'a pas encore tourné sur une vraie pull request.

La liste complète, avec des preuves de terrain pour chaque affirmation, se trouve dans
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md).

## Documentation

[Sommaire](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [Comment ça marche](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[Commandes](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [Anti-triche](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [Architecture](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [Contribuer](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [Publication](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt) pour les agents

Sous licence **MIT OR Apache-2.0**.
