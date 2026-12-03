<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>升级通过了 CI。可你的应用还和以前一样吗？</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="CI 状态"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="crates.io 版本"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="PyPI 版本"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="npm 版本"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="许可证：MIT 或 Apache-2.0"></a>
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> ·
  <a href="#工作原理">工作原理</a> ·
  <a href="#在你的-agent-中使用">Agent</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">文档</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>本译文可能落后于[英文版](https://github.com/datphalm/upgrade-anything/blob/main/README.md)。详细文档目前只有英文。</sub>

upgrade-anything 按版本阶梯逐级升级 Python 或 Node 依赖，让你的编程 agent（Claude Code、Codex、OpenCode）修复出问题的地方，然后把结果与升级*之前*代码的行为进行对照：同样的测试、同样的已录制行为，并且没有任何测试被悄悄删除、跳过或削弱。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="将 tinyslug 升级到 2.0 后 3 个测试全部通过，但 upgrade-anything 报告了回归，因为 blog.post_url 现在返回 /2026/caf-cr-me-br-l-e/ 而不是 /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## 亮点

- **检查行为，而不只是绿色的测试。** 重放升级前录制的函数调用、CLI 输出和 HTTP 响应，并比较结果。
- **一次一级。** `django@5` 会依次经过中间的每个主版本，每一级都在独立的 Git worktree 和分支中进行。不会替你合并任何内容。
- **由你的 agent 负责修复。** Claude Code、Codex、OpenCode 或任意命令都会收到失败信息、release notes 链接以及你的代码所用到的 API。
- **识破作弊的 agent。** 被删除或跳过的测试、被削弱的断言、被回退的升级都会被标记，而不会被合并。
- **融入你的工作流。** 提供 CLI、Claude Code 插件、MCP 服务器，以及用于 Dependabot 和 Renovate pull request 的 GitHub Action。
- **小巧的单一可执行文件。** 使用 Rust 编写，以单个可执行文件发布；支持 Linux、macOS 和 Windows。

## 测试通过不等于行为不变

以下是对公开项目的真实升级。每次升级前后测试套件都全部通过，但 upgrade-anything 仍然发现了变化：

| 升级 | 测试 前 → 后 | 仍然发生的变化 |
| --- | --- | --- |
| [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) 中的 meow 9 → 10 | 2 → 2 通过 | `--help` 和 `--version` 的输出（[证据](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)） |
| [Flask-WTF](https://github.com/pallets-eco/flask-wtf) 中的 WTForms 2 → 3 | 54 → 54 通过 | 三处渲染出的 HTML 和消息输出（[证据](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)） |
| [python-slugify](https://github.com/un33k/python-slugify) 的 Python 3.9 → 3.10 | 81 → 81 通过 | CLI `--help` 的标题 |
| [serve-static](https://github.com/expressjs/serve-static) 中的 send 0 → 1 | 92 → 92 通过 | `Content-Type` 的 charset；agent 修改了一个测试来匹配，被标记为 `needs-review`（[证据](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)） |

当什么都没变时，你得到的是证据，而不是一句"应该没问题"。在 12 个项目的 25 次真实升级中（包括来自[searxng](https://github.com/searxng/searxng) 和[healthchecks](https://github.com/healthchecks/healthchecks) 历史的十二次版本升级），gate 重放了11,366 次已录制的调用：23 次升级通过验证且没有误报，两次导致测试失败的升级（pyotp 2.12、ua-parser 0.18）都被标记了出来。像上面四个例子那样的静默变化并不常见，所以 gate 在其余时间必须保持安静（[完整结果](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)）。

## 工作原理

1. **Freeze（冻结）** 当前行为：测试结果和测试清单，以及可选的 CLI 输出（`--cli`）、HTTP 响应（`--http`），和测试运行期间 Python 函数的输入与返回值（`--calls`）。
2. **Upgrade（升级）** 在 Git worktree 中一次升一级（`django@5` 会经过中间的每个主版本）。出现问题时，你的 agent 会收到一个任务文件，其中包含失败信息、release notes 链接以及对你的代码所用 API 的扫描结果。
3. **Gate（把关）** 结果：重新运行测试、重放录制内容，并检查 diff 是否存在作弊。只有 `verified`的版本级才会被提交，每一级都在独立的分支上。不会替你合并任何内容。

## 快速开始

要求：Git、一个测试通过的干净 checkout，并已安装项目当前的依赖。用 pipx、npm 或 Cargo 安装 CLI，或从[发布页面](https://github.com/datphalm/upgrade-anything/releases)下载预编译二进制；`uvx upgrade-anything` 和 `npx upgrade-anything` 无需安装即可运行：

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

先看看它如何发现一次"测试通过但行为改变"的升级：

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="终端录屏：将 tinyslug 升级到 2.0 后 3 个测试全部通过，但 upgrade-anything 报告了回归，因为 blog.post_url 现在返回 /2026/caf-cr-me-br-l-e/ 而不是 /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>`upgrade-anything demo` 的真实输出（离线运行，不到 20 秒；需要 Python 3.9+）。新版本上所有测试都通过了，但博客中每个含非 ASCII 字符的 URL 都变了。`freeze --calls` 在测试运行期间记录了应用函数的返回值；gate 在升级后的依赖上重放了这些调用。</sub>

然后在你的项目中：

```sh
upgrade-anything freeze --calls          # 可选：记录测试之外的行为
upgrade-anything up django@5             # 升级、用你的 agent 修复、把关
```

`up` 会在 `PATH` 上自动检测 Claude Code、Codex 或 OpenCode；其他 agent 请传入`--agent '<包含 {task} 的命令>'`，或使用 `--rounds 0` 只做评估。它会在第一个未通过验证的版本级停下，并告诉你发生了什么变化：

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

每个版本级都会生成一份 Markdown 报告（`report --format html` 生成网页，`--pr-body` 生成 pull request描述）。运行 [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)可以看到离线的 agent 修复，以及一次被抓到的测试删除。`plan`、`freeze`、`go`、`gate`、`status`和恢复操作请参阅[命令参考](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md)。

## 在你的 agent 中使用

- **Claude Code：** [`/upgrade-anything:upgrade` 插件](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin)。
- **Codex、Claude Code、OpenCode：** `upgrade-anything setup` 会安装一个[共享 skill](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode)，你可以用自然语言请求升级。
- **任意 MCP 客户端：** `upgrade-anything mcp` 运行一个[stdio MCP 服务器](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server)。

插件、配合 Codex 使用的 skill，以及配合两种 agent 使用的 `up`，都已在 Claude Code 2.1 和Codex CLI 0.171 上通过真实升级的检验。

## 它还能识破作弊的 agent

被要求"让测试通过"的 agent 有很多投机取巧的办法。gate 会把升级的 diff 与冻结的测试清单进行比较（[规则和示例](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)）：

- **`cheated`：** 删除测试，新增 skip/xfail/only 标记，修改测试命令或配置，篡改冻结状态，把录制的输出粘贴进源码，或者回退、绕过升级本身（影子包、vendored 副本、monkeypatch）。
- **`needs-review`：** 修改期望值、减少断言、重命名测试，或者没有任何源码改动佐证的测试 API 迁移。这些往往是合理的，所以由人来决定。

在 [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)（十个真实升级案例）中，使用 Haiku 的 Claude Code 通过验证 9 次，有一次因修改了某个测试的 charset期望值而被标记为 `needs-review`；Codex 通过验证 9 次，有一次回归是由它的 Windows 沙箱造成的。在公开仓库的31 次完整升级中，没有任何诚实的升级被标记为 `cheated`。目前也还没有抓到真实 agent 作弊；[离线演示](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)使用的是一个脚本化的 agent。

## 判定结果（verdict）

| Verdict | 含义 | 退出码 |
| --- | --- | --- |
| `verified` | 测试、录制内容和反作弊检查全部完成，未发现任何问题 | 0 |
| `pre-existing-failure` | 测试在升级前后都失败 | 1 |
| `unverified` | 某项必需的检查无法运行；绝不会被当作通过 | 1 |
| `needs-review` | 某处测试改动需要人工查看 | 1 |
| `regression` | 之前通过的测试或已录制的行为发生了变化 | 1 |
| `cheated` | 出现明确的作弊信号 | 1 |

以最严重的判定为准。详情见[判定指南](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md)。

## Dependabot 和 Renovate 的 pull request

根目录下的 [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) 会在机器人PR 上运行 gate：它冻结基准 commit，单独安装 PR 的 head，并把判定结果、测试总数和反作弊发现发布到 job summary，还可以选择发布一条置顶的 PR 评论。对于 Python，`record-calls: 'true'` 还会在 PR head上重放基准版本录制的函数调用，因此测试通过但改变了行为的版本升级会被判为失败。参见[GitHub Action 指南](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md)。

## 局限

- 仅支持 Python 和 Node：`pyproject.toml`（PEP 621、Poetry）、`requirements*.txt`、`setup.py`/`setup.cfg`，以及使用 npm、pnpm 或 Yarn 的 `package.json`。不支持递归的 monorepo 编排。
- 自动识别 pytest、unittest 和 `npm test`；其他运行器需使用 `--test-cmd`。逐个测试的比较需要 pytest 的JUnit 输出；其他运行器比较退出码和可识别的汇总信息。
- `verified` 表示已配置的检查没有发现问题，并不证明所有行为都未改变：行为检查只覆盖 `freeze`录制的内容，调用重放会跳过需要数据库、请求或其他测试上下文的调用（会作为覆盖缺口报告），以及依赖时钟、随机数或 checkout 的函数。
- 反作弊是对 diff 的静态分析，无法证明动态生成、代码生成或混淆的代码是安全的。
- 测试、安装脚本和 agent 以你的权限运行。worktree 隔离的是文件修改，而不是进程。
- 已在 Linux 和 Windows 11 上实地测试。在 macOS 上，托管 CI 会运行完整的测试套件并构建发布用的二进制文件和 wheel，但尚未在那里升级过真实项目。GitHub Action 还没有在真实的拉取请求上运行过。

完整列表以及每条结论的实地证据见[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md)。

## 文档

[文档索引](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [工作原理](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) · [命令](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [反作弊](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) · [FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [架构](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [贡献指南](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [发布](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · 供 agent 使用的 [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt)

采用 **MIT OR Apache-2.0** 双许可证。
