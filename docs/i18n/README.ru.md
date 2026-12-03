<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>Обновление прошло CI. Но делает ли ваше приложение то же, что и раньше?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="Статус CI"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="Версия на crates.io"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="Версия на PyPI"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="Версия на npm"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="Лицензия: MIT или Apache-2.0"></a>
</p>

<p align="center">
  <a href="#быстрый-старт">Быстрый старт</a> ·
  <a href="#как-это-работает">Как это работает</a> ·
  <a href="#использование-из-агента">Агенты</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">Документация</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <b>Русский</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>Этот перевод может отставать от [английской версии](https://github.com/datphalm/upgrade-anything/blob/main/README.md). Подробная документация пока есть только на английском.</sub>

upgrade-anything обновляет зависимость Python или Node по одной ступени версии за раз, даёт вашему
агенту для программирования (Claude Code, Codex, OpenCode) исправить то, что сломалось, а затем
сверяет результат с тем, что ваш код делал *до* обновления: те же тесты, то же записанное поведение,
и ни один тест не был тихо удалён, пропущен или ослаблен по пути.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="После обновления tinyslug до 2.0 все 3 теста проходят, но upgrade-anything сообщает о регрессии, потому что blog.post_url теперь возвращает /2026/caf-cr-me-br-l-e/ вместо /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## Главное

- **Поведение, а не только зелёные тесты.** Воспроизводит вызовы функций, вывод CLI и HTTP-ответы,
  записанные до обновления, и сравнивает результаты.
- **По одной ступени.** `django@5` проходит через каждую промежуточную мажорную версию, каждую в
  отдельном Git worktree и ветке. Ничего не сливается за вас.
- **Исправляет ваш агент.** Claude Code, Codex, OpenCode или любая команда получает ошибки, ссылку на
  примечания к выпуску и API, которые использует ваш код.
- **Ловит жульничающих агентов.** Удалённые или пропущенные тесты, ослабленные проверки и откаченные
  обновления помечаются, а не сливаются.
- **Встраивается в ваш процесс.** CLI, плагин для Claude Code, MCP-сервер и GitHub Action для
  pull request'ов от Dependabot и Renovate.
- **Один небольшой бинарник.** Написан на Rust и поставляется одним исполняемым файлом; работает в
  Linux, macOS и Windows.

## Зелёные тесты не означают то же поведение

Это реальные обновления публичных проектов. Набор тестов проходил до и после каждого из них, и всё
же upgrade-anything обнаружил изменение:

| Обновление | Тесты до → после | Что всё равно изменилось |
| --- | --- | --- |
| meow 9 → 10 в [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) | 2 → 2 прошли | Вывод `--help` и `--version` ([доказательства](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| WTForms 2 → 3 в [Flask-WTF](https://github.com/pallets-eco/flask-wtf) | 54 → 54 прошли | Три фрагмента отрисованного HTML и сообщений ([доказательства](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| Python 3.9 → 3.10 для [python-slugify](https://github.com/un33k/python-slugify) | 81 → 81 прошли | Заголовок `--help` в CLI |
| send 0 → 1 в [serve-static](https://github.com/expressjs/serve-static) | 92 → 92 прошли | Charset в `Content-Type`; агент подправил тест под результат и получил `needs-review` ([доказательства](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

Когда ничего не изменилось, вы получаете доказательства, а не пожимание плечами. В 25 реальных
обновлениях в 12 проектах, включая двенадцать из истории
[searxng](https://github.com/searxng/searxng) и
[healthchecks](https://github.com/healthchecks/healthchecks), гейт воспроизвёл 11 366 записанных
вызовов: 23 обновления подтверждены без ложных срабатываний, а два, сломавших тесты (pyotp 2.12,
ua-parser 0.18), были помечены. Тихие изменения вроде четырёх выше встречаются редко, поэтому всё
остальное время гейт должен молчать
([полные результаты](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## Как это работает

1. **Freeze (заморозка)** текущего поведения: результаты и перечень тестов, а также, по желанию, вывод
   CLI (`--cli`), HTTP-ответы (`--http`) и входные данные и возвращаемые значения ваших функций Python
   во время тестов (`--calls`).
2. **Upgrade (обновление)** по одной ступени в Git worktree (`django@5` проходит каждую промежуточную
   мажорную версию). Когда что-то ломается, ваш агент получает файл задачи с ошибками, ссылкой на
   примечания к выпуску и обзором API, которые использует ваш код.
3. **Gate (проверка)** результата: тесты запускаются заново, записи воспроизводятся, а diff
   проверяется на жульничество. Коммитятся только ступени со статусом `verified`, каждая в своей ветке.
   Ничего не сливается за вас.

## Быстрый старт

Требования: Git, чистая рабочая копия с проходящими тестами и установленные текущие зависимости
проекта. Установите CLI через pipx, npm или Cargo либо скачайте готовый бинарник со [страницы
выпусков](https://github.com/datphalm/upgrade-anything/releases); `uvx upgrade-anything` и `npx
upgrade-anything` запускают его без установки:

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

Сначала посмотрите, как он ловит «зелёное», но изменившее поведение обновление:

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="Запись терминала: после обновления tinyslug до 2.0 все 3 теста проходят, но upgrade-anything сообщает о регрессии, потому что blog.post_url теперь возвращает /2026/caf-cr-me-br-l-e/ вместо /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>Реальный вывод `upgrade-anything demo` (без сети, меньше 20 секунд; нужен Python 3.9+).
На новой версии все тесты проходят, но меняется каждый URL блога с символами вне ASCII.
`freeze --calls` записал, что возвращали функции приложения во время тестов; гейт воспроизвёл эти
вызовы на обновлённой зависимости.</sub>

Затем в своём проекте:

```sh
upgrade-anything freeze --calls          # по желанию: записать поведение сверх тестов
upgrade-anything up django@5             # обновить, исправить агентом, проверить
```

`up` находит Claude Code, Codex или OpenCode в `PATH`; для любого другого передайте
`--agent '<команда с {task}>'` или используйте `--rounds 0`, чтобы только оценить. Он
останавливается на первой ступени, которая не подтверждена, и сообщает, что изменилось:

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

Для каждой ступени создаётся отчёт в Markdown (`report --format html` для страницы, `--pr-body` для
pull request'а). Запустите [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh),
чтобы увидеть исправление агентом без сети и пойманное удаление теста. Описание `plan`, `freeze`, `go`,
`gate`, `status` и восстановления есть в
[справочнике команд](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md).

## Использование из агента

- **Claude Code:** [плагин `/upgrade-anything:upgrade`](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode:** `upgrade-anything setup` устанавливает
  [общий навык](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode),
  так что обновление можно попросить обычными словами.
- **Любой MCP-клиент:** `upgrade-anything mcp` запускает
  [MCP-сервер через stdio](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server).

Плагин, навык с Codex и `up` с обоими агентами проверены на реальном обновлении с Claude Code 2.1 и
Codex CLI 0.171.

## Он также ловит жульничающих агентов

У агента, которому сказали «сделай так, чтобы тесты прошли», есть лёгкие лазейки. Гейт сравнивает
diff обновления с замороженным перечнем тестов
([правила и примеры](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)):

- **`cheated`:** удалённые тесты, новые маркеры skip/xfail/only, изменённые команды или конфигурация
  тестов, подделанное замороженное состояние, записанный вывод, вставленный в исходный код, или само
  обновление, откаченное либо обойдённое (теневые пакеты, вендоренные копии, monkeypatch).
- **`needs-review`:** изменённые ожидаемые значения, меньше проверок, переименованные тесты или
  миграции API тестов, которые не подтверждаются изменениями в коде. Часто это законно, поэтому
  решает человек.

В [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(десять реальных случаев обновления) Claude Code с Haiku получил подтверждение в 9 случаях и один раз
был помечен `needs-review` за изменение ожидаемого charset в тесте; Codex получил подтверждение в 9,
одна регрессия была вызвана его песочницей в Windows. Среди 31 завершённого обновления публичных
репозиториев ни одно честное обновление не было помечено `cheated`. Ни одного реального агента пока
не поймали на жульничестве;
[офлайн-демо](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh) использует агента
со сценарием.

## Вердикты

| Вердикт | Значение | Код выхода |
| --- | --- | --- |
| `verified` | Тесты, записи и проверки на жульничество завершились и ничего не нашли | 0 |
| `pre-existing-failure` | Тесты падали и до, и после обновления | 1 |
| `unverified` | Обязательную проверку не удалось выполнить; никогда не считается успехом | 1 |
| `needs-review` | Изменение в тестах должен посмотреть человек | 1 |
| `regression` | Изменились ранее проходившие тесты или записанное поведение | 1 |
| `cheated` | Явный признак жульничества | 1 |

Побеждает самый серьёзный вердикт. Подробности — в
[руководстве по вердиктам](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md).

## Pull request'ы от Dependabot и Renovate

[`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) в корне запускает гейт
на PR от ботов: замораживает базовый коммит, отдельно устанавливает head PR и публикует вердикт, итоги
тестов и находки проверки на жульничество в сводку job, по желанию — с закреплённым комментарием в PR.
Для Python `record-calls: 'true'` также воспроизводит на head PR вызовы функций, записанные на базовой
версии, поэтому «зелёное» обновление, меняющее поведение, не проходит. См.
[руководство по GitHub Action](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md).

## Ограничения

- Только Python и Node: `pyproject.toml` (PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg` и `package.json` с npm, pnpm или Yarn. Без рекурсивной оркестрации монорепозиториев.
- Автоопределение тестов поддерживает pytest, unittest и `npm test`; для остальных нужен `--test-cmd`.
  Для сравнения отдельных тестов нужен JUnit-вывод pytest; для других раннеров сравниваются коды выхода
  и распознанные сводки.
- `verified` означает, что настроенные проверки ничего не нашли. Это не доказывает, что всё поведение
  осталось прежним: проверки поведения охватывают только то, что записал `freeze`, а воспроизведение
  пропускает вызовы, которым нужны база данных, запрос или другой контекст теста (они отмечаются как
  пробелы в покрытии), а также функции, зависящие от часов, случайности или рабочей копии.
- Проверка на жульничество — это статический анализ diff. Она не может доказать безопасность
  динамического, сгенерированного или обфусцированного кода.
- Тесты, установочные скрипты и агенты выполняются с вашими правами. Worktree изолируют правки, а не
  процессы.
- Проверено на практике в Linux и Windows 11. В macOS CI на хостинге запускает полный набор
  тестов и собирает бинарники и wheel-пакеты выпуска, но реальные проекты там ещё не обновлялись.
  GitHub Action ещё не запускалась на настоящем pull request.

Полный список с полевыми доказательствами для каждого утверждения — в
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md).

## Документация

[Оглавление](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [Как это работает](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[Команды](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [Антижульничество](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [Архитектура](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [Участие](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [Выпуск](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt) для агентов

Лицензия **MIT OR Apache-2.0**.
