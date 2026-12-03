<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>A atualização passou no CI. Sua aplicação continua fazendo a mesma coisa?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="Status do CI"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="Versão no crates.io"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="Versão no PyPI"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="Versão no npm"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="Licença: MIT ou Apache-2.0"></a>
</p>

<p align="center">
  <a href="#início-rápido">Início rápido</a> ·
  <a href="#como-funciona">Como funciona</a> ·
  <a href="#use-pelo-seu-agente">Agentes</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">Documentação</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <b>Português</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>Esta tradução pode estar atrás da [versão em inglês](https://github.com/datphalm/upgrade-anything/blob/main/README.md). Por enquanto, a documentação detalhada existe só em inglês.</sub>

O upgrade-anything atualiza uma dependência Python ou Node um degrau de versão por vez, deixa seu
agente de programação (Claude Code, Codex, OpenCode) consertar o que quebrar e depois confere o
resultado com o que seu código fazia *antes* da atualização: os mesmos testes, o mesmo comportamento
gravado, e nenhum teste apagado, pulado ou enfraquecido em silêncio pelo caminho.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="Os 3 testes passam depois de atualizar o tinyslug para 2.0, mas o upgrade-anything relata uma regressão porque blog.post_url agora retorna /2026/caf-cr-me-br-l-e/ em vez de /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## Destaques

- **Comportamento, não só testes verdes.** Reproduz as chamadas de função, a saída da CLI e as
  respostas HTTP gravadas antes da atualização e compara os resultados.
- **Um degrau por vez.** `django@5` passa por cada versão major intermediária, cada uma em seu próprio
  worktree e branch do Git. Nada é mesclado por você.
- **Seu agente faz o conserto.** Claude Code, Codex, OpenCode ou qualquer comando recebe as falhas, o
  link das notas de versão e as APIs que seu código usa.
- **Pega agentes que trapaceiam.** Testes apagados ou pulados, asserções enfraquecidas e atualizações
  revertidas são sinalizados, não mesclados.
- **Encaixa no seu fluxo de trabalho.** Uma CLI, um plugin para o Claude Code, um servidor MCP e uma
  GitHub Action para pull requests do Dependabot e do Renovate.
- **Um binário pequeno.** Escrito em Rust e distribuído como um único executável; roda em Linux, macOS
  e Windows.

## Testes verdes não significam o mesmo comportamento

Estas são atualizações reais de projetos públicos. A suíte de testes passou antes e depois de cada
uma, e mesmo assim o upgrade-anything detectou uma mudança:

| Atualização | Testes antes → depois | O que mudou mesmo assim |
| --- | --- | --- |
| meow 9 → 10 no [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) | 2 → 2 passaram | A saída de `--help` e `--version` ([evidência](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| WTForms 2 → 3 no [Flask-WTF](https://github.com/pallets-eco/flask-wtf) | 54 → 54 passaram | Três saídas de HTML e mensagens renderizadas ([evidência](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| Python 3.9 → 3.10 para o [python-slugify](https://github.com/un33k/python-slugify) | 81 → 81 passaram | O título do `--help` da CLI |
| send 0 → 1 no [serve-static](https://github.com/expressjs/serve-static) | 92 → 92 passaram | O charset do `Content-Type`; o agente editou um teste para bater e foi marcado `needs-review` ([evidência](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

Quando nada muda, você recebe evidências em vez de um "deve estar tudo bem". Em 25 atualizações reais
em 12 projetos, incluindo doze do histórico do [searxng](https://github.com/searxng/searxng) e do
[healthchecks](https://github.com/healthchecks/healthchecks), o portão reproduziu 11.366 chamadas
gravadas: 23 atualizações foram verificadas sem alarmes falsos, e as duas que quebraram testes
(pyotp 2.12, ua-parser 0.18) foram sinalizadas. Mudanças silenciosas como as quatro acima são
incomuns, e é por isso que um portão precisa ficar quieto no resto do tempo
([resultados completos](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## Como funciona

1. **Congele** o comportamento atual: os resultados e o inventário de testes e, opcionalmente, a saída
   da CLI (`--cli`), as respostas HTTP (`--http`) e as entradas e valores de retorno das suas funções
   Python durante os testes (`--calls`).
2. **Atualize** um degrau por vez em um worktree do Git (`django@5` visita cada major intermediária).
   Quando algo quebra, seu agente recebe um arquivo de tarefa com as falhas, o link das notas de versão
   e uma varredura das APIs que seu código usa.
3. **Passe pelo portão**: rode os testes de novo, reproduza as gravações e verifique o diff em busca de
   trapaça. Só os degraus `verified` são commitados, cada um em seu próprio branch. Nada é mesclado
   por você.

## Início rápido

Requisitos: Git, um checkout limpo com os testes passando e as dependências atuais do projeto
instaladas. Instale a CLI com pipx, npm ou Cargo, ou baixe um binário pré-compilado na [página de
versões](https://github.com/datphalm/upgrade-anything/releases); `uvx upgrade-anything` e `npx
upgrade-anything` o executam sem instalar:

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

Primeiro, veja-o pegar uma atualização verde que muda o comportamento:

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="Gravação de terminal: os 3 testes passam depois de atualizar o tinyslug para 2.0, mas o upgrade-anything relata uma regressão porque blog.post_url agora retorna /2026/caf-cr-me-br-l-e/ em vez de /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>Saída real de `upgrade-anything demo` (offline, menos de 20 segundos; requer Python 3.9+).
Todos os testes passam na nova versão, e todas as URLs do blog com caracteres não ASCII mudam.
`freeze --calls` gravou o que as funções da aplicação retornaram durante os testes; o portão
reproduziu essas chamadas com a dependência atualizada.</sub>

Depois, no seu projeto:

```sh
upgrade-anything freeze --calls          # opcional: grava comportamento além dos testes
upgrade-anything up django@5             # atualiza, conserta com seu agente, passa pelo portão
```

`up` detecta Claude Code, Codex ou OpenCode no `PATH`; para qualquer outro, passe
`--agent '<comando contendo {task}>'`, ou use `--rounds 0` para apenas avaliar. Ele para no primeiro
degrau que não for verificado e diz o que mudou:

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

Cada degrau gera um relatório em Markdown (`report --format html` para uma página, `--pr-body` para um
pull request). Rode [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)
para ver um conserto offline feito por agente e uma exclusão de teste sendo pega. Veja a
[referência de comandos](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) para
`plan`, `freeze`, `go`, `gate`, `status` e recuperação.

## Use pelo seu agente

- **Claude Code:** o [plugin `/upgrade-anything:upgrade`](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode:** `upgrade-anything setup` instala uma
  [skill compartilhada](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode),
  para você pedir uma atualização com suas próprias palavras.
- **Qualquer cliente MCP:** `upgrade-anything mcp` roda um
  [servidor MCP via stdio](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server).

O plugin, a skill com o Codex e o `up` com os dois agentes foram verificados, cada um, em uma
atualização real com o Claude Code 2.1 e o Codex CLI 0.171.

## Ele também pega agentes que trapaceiam

Um agente instruído a "fazer os testes passarem" tem saídas fáceis. O portão compara o diff da
atualização com o inventário de testes congelado
([regras e exemplos](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)):

- **`cheated`:** testes apagados, novos marcadores skip/xfail/only, comandos ou configuração de testes
  alterados, estado congelado adulterado, saída gravada colada no código-fonte, ou a própria
  atualização revertida ou contornada (pacotes sombra, cópias vendorizadas, monkeypatches).
- **`needs-review`:** valores esperados editados, menos asserções, testes renomeados ou migrações de
  API de testes que nenhuma mudança no código confirma. Muitas vezes é legítimo, então uma pessoa decide.

No [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(dez casos reais de atualização), o Claude Code com Haiku verificou 9 e foi marcado `needs-review` uma
vez por mudar o charset esperado de um teste; o Codex verificou 9, com uma regressão causada pelo seu
sandbox do Windows. Em 31 atualizações concluídas de repositórios públicos, nenhuma atualização honesta
foi marcada `cheated`. Nenhum agente real foi pego trapaceando ainda; a
[demo offline](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh) usa um com roteiro.

## Veredictos

| Veredicto | Significado | Saída |
| --- | --- | --- |
| `verified` | Testes, gravações e verificações antitrapaça terminaram sem encontrar nada | 0 |
| `pre-existing-failure` | Os testes falhavam antes e depois da atualização | 1 |
| `unverified` | Uma verificação obrigatória não pôde rodar; nunca é tratada como aprovação | 1 |
| `needs-review` | Uma mudança nos testes precisa do olhar de uma pessoa | 1 |
| `regression` | Testes que passavam ou o comportamento gravado mudaram | 1 |
| `cheated` | Um sinal claro de trapaça | 1 |

Vale o veredicto mais grave. Os detalhes estão no [guia de veredictos](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md).

## Pull requests do Dependabot e do Renovate

O [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) da raiz roda o portão em
PRs de bots: congela o commit base, instala o head do PR separadamente e publica o veredicto, os totais
de testes e os achados antitrapaça no resumo do job, com um comentário fixo opcional no PR. Para Python,
`record-calls: 'true'` também reproduz no head do PR as chamadas de função gravadas na versão base, então
uma atualização verde que muda o comportamento falha. Veja
[o guia da GitHub Action](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md).

## Limitações

- Apenas Python e Node: `pyproject.toml` (PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg` e `package.json` com npm, pnpm ou Yarn. Sem orquestração recursiva de monorepos.
- A detecção de testes cobre pytest, unittest e `npm test`; qualquer outro precisa de `--test-cmd`. A
  comparação teste a teste exige a saída JUnit do pytest; os demais executores comparam códigos de saída
  e resumos reconhecidos.
- `verified` significa que as verificações configuradas não encontraram nada. Não prova que todo o
  comportamento continua igual: as verificações de comportamento cobrem só o que o `freeze` gravou, e a
  reprodução de chamadas pula as que precisam de banco de dados, de uma requisição ou de outro contexto
  de teste (relatadas como lacunas de cobertura), além das funções que dependem do relógio, de
  aleatoriedade ou do checkout.
- A antitrapaça é análise estática do diff. Não consegue provar que código dinâmico, gerado ou ofuscado
  é seguro.
- Testes, scripts de instalação e agentes rodam com as suas permissões. Worktrees isolam edições, não
  processos.
- Testado na prática em Linux e Windows 11. No macOS, o CI hospedado executa a suíte de testes
  completa e gera os binários e wheels da versão, mas nenhum projeto real foi atualizado lá ainda.
  A GitHub Action ainda não rodou em um pull request real.

A lista completa, com evidências de campo para cada afirmação, está em
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md).

## Documentação

[Índice](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [Como funciona](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[Comandos](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [Antitrapaça](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [Arquitetura](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [Contribuir](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [Publicação](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt) para agentes

Licenciado sob **MIT OR Apache-2.0**.
