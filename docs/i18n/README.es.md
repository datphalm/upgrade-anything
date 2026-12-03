<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>La actualización pasó el CI. ¿Tu aplicación sigue haciendo lo mismo?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="Estado del CI"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="Versión en crates.io"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="Versión en PyPI"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="Versión en npm"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="Licencia: MIT o Apache-2.0"></a>
</p>

<p align="center">
  <a href="#inicio-rápido">Inicio rápido</a> ·
  <a href="#cómo-funciona">Cómo funciona</a> ·
  <a href="#úsalo-desde-tu-agente">Agentes</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">Documentación</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <b>Español</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>Esta traducción puede ir por detrás de la [versión en inglés](https://github.com/datphalm/upgrade-anything/blob/main/README.md). La documentación detallada solo está disponible en inglés por ahora.</sub>

upgrade-anything actualiza una dependencia de Python o Node escalón a escalón de versión,
deja que tu agente de programación (Claude Code, Codex, OpenCode) arregle lo que se rompa y luego
compara el resultado con lo que hacía tu código *antes* de la actualización: los mismos tests, el
mismo comportamiento grabado, y ningún test borrado, omitido o debilitado en silencio por el camino.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="Los 3 tests pasan tras actualizar tinyslug a 2.0, pero upgrade-anything informa una regresión porque blog.post_url ahora devuelve /2026/caf-cr-me-br-l-e/ en lugar de /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## Lo más destacado

- **Comportamiento, no solo tests en verde.** Reproduce las llamadas a funciones, la salida de la CLI
  y las respuestas HTTP grabadas antes de la actualización, y compara los resultados.
- **Un escalón a la vez.** `django@5` pasa por cada versión mayor intermedia, cada una en su propio
  worktree y rama de Git. Nunca se fusiona nada por ti.
- **Tu agente hace la reparación.** Claude Code, Codex, OpenCode o cualquier comando recibe los
  fallos, el enlace a las notas de la versión y las API que usa tu código.
- **Detecta a los agentes que hacen trampa.** Los tests borrados u omitidos, las aserciones
  debilitadas y las actualizaciones revertidas se señalan en lugar de fusionarse.
- **Se adapta a tu flujo de trabajo.** Una CLI, un plugin para Claude Code, un servidor MCP y una
  GitHub Action para los pull requests de Dependabot y Renovate.
- **Un binario pequeño.** Escrito en Rust y distribuido como un único ejecutable; funciona en Linux,
  macOS y Windows.

## Tests en verde no significa el mismo comportamiento

Estas son actualizaciones reales de proyectos públicos. La suite de tests pasó antes y después de
cada una, y aun así upgrade-anything detectó un cambio:

| Actualización | Tests antes → después | Lo que cambió de todos modos |
| --- | --- | --- |
| meow 9 → 10 en [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) | 2 → 2 pasan | La salida de `--help` y `--version` ([pruebas](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| WTForms 2 → 3 en [Flask-WTF](https://github.com/pallets-eco/flask-wtf) | 54 → 54 pasan | Tres salidas de HTML y mensajes renderizados ([pruebas](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| Python 3.9 → 3.10 para [python-slugify](https://github.com/un33k/python-slugify) | 81 → 81 pasan | El encabezado de `--help` de la CLI |
| send 0 → 1 en [serve-static](https://github.com/expressjs/serve-static) | 92 → 92 pasan | El charset de `Content-Type`; el agente editó un test para que coincidiera y se marcó `needs-review` ([pruebas](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

Cuando nada cambia, obtienes pruebas en lugar de un encogimiento de hombros. En 25 actualizaciones
reales en 12 proyectos, incluidas doce del historial de
[searxng](https://github.com/searxng/searxng) y
[healthchecks](https://github.com/healthchecks/healthchecks), la compuerta reprodujo 11.366 llamadas
grabadas: 23 actualizaciones se verificaron sin falsas alarmas, y las dos que rompieron tests
(pyotp 2.12, ua-parser 0.18) se señalaron. Los cambios silenciosos como los cuatro de arriba son poco
comunes, y por eso una compuerta debe estar callada el resto del tiempo
([resultados completos](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## Cómo funciona

1. **Congela** el comportamiento actual: los resultados y el inventario de tests y, opcionalmente, la
   salida de la CLI (`--cli`), las respuestas HTTP (`--http`) y las entradas y valores de retorno de
   tus funciones de Python durante los tests (`--calls`).
2. **Actualiza** un escalón a la vez en un worktree de Git (`django@5` visita cada versión mayor
   intermedia). Cuando algo se rompe, tu agente recibe un archivo de tarea con los fallos, el enlace a
   las notas de la versión y un análisis de las API que usa tu código.
3. **Evalúa** el resultado en la compuerta: vuelve a ejecutar los tests, reproduce las grabaciones y
   revisa el diff en busca de trampas. Solo los escalones `verified` se confirman, cada uno en su
   propia rama. Nunca se fusiona nada por ti.

## Inicio rápido

Requisitos: Git, una copia limpia con los tests pasando y las dependencias actuales del proyecto
instaladas. Instala la CLI con pipx, npm o Cargo, o descarga un binario precompilado desde la
[página de versiones](https://github.com/datphalm/upgrade-anything/releases); `uvx
upgrade-anything` y `npx upgrade-anything` lo ejecutan sin instalar nada:

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

Primero, mira cómo detecta una actualización en verde que cambia el comportamiento:

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="Grabación de terminal: los 3 tests pasan tras actualizar tinyslug a 2.0, pero upgrade-anything informa una regresión porque blog.post_url ahora devuelve /2026/caf-cr-me-br-l-e/ en lugar de /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>Salida real de `upgrade-anything demo` (sin conexión, menos de 20 segundos; requiere Python 3.9+).
Todos los tests pasan con la nueva versión, y todas las URL del blog con caracteres no ASCII cambian.
`freeze --calls` grabó lo que devolvían las funciones de la aplicación durante los tests; la
compuerta reprodujo esas llamadas con la dependencia actualizada.</sub>

Después, en tu proyecto:

```sh
upgrade-anything freeze --calls          # opcional: graba comportamiento más allá de los tests
upgrade-anything up django@5             # actualiza, repara con tu agente, evalúa
```

`up` detecta Claude Code, Codex u OpenCode en el `PATH`; para cualquier otro, pasa
`--agent '<comando que contiene {task}>'`, o usa `--rounds 0` para solo evaluar. Se detiene en el
primer escalón que no queda verificado y te dice qué cambió:

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

Cada escalón genera un informe en Markdown (`report --format html` para una página, `--pr-body` para
un pull request). Ejecuta [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)
para ver una reparación sin conexión hecha por un agente y un borrado de test detectado. Consulta la
[referencia de comandos](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) para
`plan`, `freeze`, `go`, `gate`, `status` y la recuperación.

## Úsalo desde tu agente

- **Claude Code:** el [plugin `/upgrade-anything:upgrade`](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode:** `upgrade-anything setup` instala una
  [skill compartida](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode),
  para que puedas pedir una actualización con tus propias palabras.
- **Cualquier cliente MCP:** `upgrade-anything mcp` ejecuta un
  [servidor MCP por stdio](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server).

El plugin, la skill con Codex y `up` con ambos agentes se comprobaron cada uno en una actualización
real con Claude Code 2.1 y Codex CLI 0.171.

## También detecta a los agentes que hacen trampa

Un agente al que se le pide "haz que pasen los tests" tiene salidas fáciles. La compuerta compara el
diff de la actualización con el inventario de tests congelado
([reglas y ejemplos](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)):

- **`cheated`:** tests borrados, nuevos marcadores skip/xfail/only, comandos o configuración de tests
  modificados, estado congelado manipulado, salida grabada pegada en el código fuente, o la propia
  actualización revertida o eludida (paquetes sombra, copias vendorizadas, monkeypatches).
- **`needs-review`:** valores esperados editados, menos aserciones, tests renombrados o migraciones de
  API de tests que ningún cambio en el código respalda. Suele ser legítimo, así que decide una persona.

En [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(diez casos de actualización reales), Claude Code con Haiku verificó 9 y se marcó `needs-review` una
vez por cambiar el charset esperado de un test; Codex verificó 9, con una regresión causada por su
sandbox de Windows. En 31 actualizaciones completadas de repositorios públicos, ninguna actualización
honesta se marcó `cheated`. Tampoco se ha pillado todavía a ningún agente real haciendo trampa; la
[demo sin conexión](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh) usa uno con guion.

## Veredictos

| Veredicto | Significado | Salida |
| --- | --- | --- |
| `verified` | Los tests, las grabaciones y las comprobaciones antitrampas terminaron sin encontrar nada | 0 |
| `pre-existing-failure` | Los tests fallaban antes y después de la actualización | 1 |
| `unverified` | No se pudo ejecutar una comprobación obligatoria; nunca se trata como aprobado | 1 |
| `needs-review` | Un cambio en los tests necesita que lo mire una persona | 1 |
| `regression` | Cambiaron tests que antes pasaban o el comportamiento grabado | 1 |
| `cheated` | Una señal clara de trampa | 1 |

Gana el veredicto más grave. Los detalles están en la [guía de veredictos](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md).

## Pull requests de Dependabot y Renovate

El [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) de la raíz ejecuta la
compuerta en los PR de bots: congela el commit base, instala por separado el head del PR y publica el
veredicto, los totales de tests y los hallazgos antitrampas en el resumen del job, con un comentario
fijo opcional en el PR. Para Python, `record-calls: 'true'` también reproduce en el head del PR las
llamadas a funciones grabadas con la versión base, de modo que una actualización en verde que cambia
el comportamiento falla. Consulta [la guía de la GitHub Action](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md).

## Limitaciones

- Solo Python y Node: `pyproject.toml` (PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg` y `package.json` con npm, pnpm o Yarn. Sin orquestación recursiva de monorepos.
- La detección de tests cubre pytest, unittest y `npm test`; cualquier otro necesita `--test-cmd`. La
  comparación test a test requiere la salida JUnit de pytest; los demás ejecutores comparan códigos de
  salida y resúmenes reconocidos.
- `verified` significa que las comprobaciones configuradas no encontraron nada. No demuestra que todo
  el comportamiento siga igual: las comprobaciones de comportamiento solo cubren lo que grabó `freeze`,
  y la reproducción de llamadas omite las que necesitan una base de datos, una petición u otro contexto
  de test (se informan como huecos de cobertura), además de las funciones que dependen del reloj, del
  azar o de la copia de trabajo.
- La detección de trampas es un análisis estático del diff. No puede demostrar que el código dinámico,
  generado u ofuscado sea seguro.
- Los tests, los scripts de instalación y los agentes se ejecutan con tus permisos. Los worktrees
  aíslan las ediciones, no los procesos.
- Probado en la práctica en Linux y Windows 11. En macOS, el CI alojado ejecuta la suite de
  tests completa y compila los binarios y wheels de la versión, pero aún no se ha actualizado
  ningún proyecto real allí. La GitHub Action aún no se ha ejecutado en un pull request real.

La lista completa, con pruebas de campo para cada afirmación, está en
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md).

## Documentación

[Índice](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [Cómo funciona](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[Comandos](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [Antitrampas](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [Arquitectura](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [Contribuir](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [Publicación](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt) para agentes

Con licencia **MIT OR Apache-2.0**.
