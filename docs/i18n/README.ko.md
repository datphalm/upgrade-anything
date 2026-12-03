<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>업그레이드는 CI를 통과했습니다. 그런데 앱은 여전히 똑같이 동작할까요?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="CI 상태"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="crates.io 버전"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="PyPI 버전"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="npm 버전"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="라이선스: MIT 또는 Apache-2.0"></a>
</p>

<p align="center">
  <a href="#빠른-시작">빠른 시작</a> ·
  <a href="#동작-방식">동작 방식</a> ·
  <a href="#에이전트에서-사용하기">에이전트</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">문서</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <b>한국어</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>이 번역은 [영어 원문](https://github.com/datphalm/upgrade-anything/blob/main/README.md)보다 늦게 갱신될 수 있습니다. 자세한 문서는 현재 영어로만 제공됩니다.</sub>

upgrade-anything은 Python 또는 Node 의존성을 버전 단계(rung)마다 한 단계씩 업그레이드하고,
코딩 에이전트(Claude Code, Codex, OpenCode)가 깨진 부분을 고치게 한 다음, 그 결과를 업그레이드
*이전*의 코드 동작과 대조합니다. 같은 테스트, 같은 기록된 동작, 그리고 그 과정에서 테스트가 슬쩍
삭제되거나 건너뛰어지거나 약해지지 않았는지를 확인합니다.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="tinyslug를 2.0으로 올린 뒤에도 테스트 3개가 모두 통과하지만, blog.post_url이 /2026/cafe-creme-brulee/ 대신 /2026/caf-cr-me-br-l-e/를 반환하므로 upgrade-anything이 회귀를 보고함" width="100%">
  </picture>
</p>

## 주요 특징

- **초록색 테스트만이 아니라 동작을 확인합니다.** 업그레이드 전에 기록한 함수 호출, CLI 출력,
  HTTP 응답을 재생하고 결과를 비교합니다.
- **한 번에 한 단계씩.** `django@5`는 사이에 있는 모든 메이저 버전을 차례로 거치며, 단계마다 별도의
  Git worktree와 브랜치에서 작업합니다. 아무것도 대신 머지하지 않습니다.
- **수정은 여러분의 에이전트가 맡습니다.** Claude Code, Codex, OpenCode 또는 어떤 명령이든 실패 내용,
  릴리스 노트 링크, 코드가 사용하는 API를 전달받습니다.
- **꼼수를 쓰는 에이전트를 잡아냅니다.** 삭제되거나 건너뛴 테스트, 약해진 단언, 되돌린 업그레이드는
  표시되며 머지되지 않습니다.
- **기존 워크플로에 그대로.** CLI, Claude Code 플러그인, MCP 서버, 그리고 Dependabot과 Renovate의
  풀 리퀘스트를 위한 GitHub Action을 제공합니다.
- **작은 단일 바이너리.** Rust로 작성되어 실행 파일 하나로 배포되며, Linux, macOS, Windows에서 동작합니다.

## 테스트가 초록색이라고 동작이 같은 것은 아닙니다

다음은 공개 프로젝트에서 실제로 진행한 업그레이드입니다. 업그레이드 전후 모두 테스트 스위트가
통과했지만, upgrade-anything은 여전히 변화를 잡아냈습니다:

| 업그레이드 | 테스트 전 → 후 | 그래도 바뀐 것 |
| --- | --- | --- |
| [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli)의 meow 9 → 10 | 2 → 2 통과 | `--help`와 `--version` 출력([증거](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| [Flask-WTF](https://github.com/pallets-eco/flask-wtf)의 WTForms 2 → 3 | 54 → 54 통과 | 렌더링된 HTML과 메시지 출력 3건([증거](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| [python-slugify](https://github.com/un33k/python-slugify)의 Python 3.9 → 3.10 | 81 → 81 통과 | CLI `--help`의 제목 |
| [serve-static](https://github.com/expressjs/serve-static)의 send 0 → 1 | 92 → 92 통과 | `Content-Type`의 charset. 에이전트가 테스트를 고쳐 맞췄기 때문에 `needs-review`로 표시됨([증거](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

아무것도 바뀌지 않았을 때는 "아마 괜찮겠지" 대신 증거를 받게 됩니다. 12개 프로젝트에서 진행한 실제
업그레이드 25건([searxng](https://github.com/searxng/searxng)과
[healthchecks](https://github.com/healthchecks/healthchecks)의 이력에서 가져온 12건 포함)에서 게이트는
기록된 호출을 11,366번 재생했습니다. 23건은 오탐 없이 검증되었고, 테스트를 깨뜨린 2건(pyotp 2.12,
ua-parser 0.18)은 표시되었습니다. 위의 네 사례 같은 조용한 변화는 흔하지 않기 때문에, 게이트는 나머지
시간에는 조용해야 합니다([전체 결과](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## 동작 방식

1. **Freeze(고정)**: 현재 동작을 기록합니다. 테스트 결과와 테스트 목록, 그리고 선택적으로 CLI 출력
   (`--cli`), HTTP 응답(`--http`), 테스트 실행 중 Python 함수의 입력과 반환값(`--calls`).
2. **Upgrade(업그레이드)**: Git worktree 안에서 한 단계씩 올립니다(`django@5`는 사이의 모든 메이저를
   거칩니다). 무언가 깨지면 에이전트는 실패 내용, 릴리스 노트 링크, 코드가 사용하는 API를 스캔한 결과가
   담긴 작업 파일을 받습니다.
3. **Gate(판정)**: 테스트를 다시 실행하고, 기록을 재생하고, diff에 꼼수가 있는지 검사합니다. `verified`인
   단계만 각자의 브랜치에 커밋됩니다. 아무것도 대신 머지하지 않습니다.

## 빠른 시작

필요한 것: Git, 테스트가 통과하는 깨끗한 체크아웃, 프로젝트의 현재 의존성 설치. CLI는 pipx,
npm 또는 Cargo로 설치하거나 [릴리스
페이지](https://github.com/datphalm/upgrade-anything/releases)에서
미리 빌드된 바이너리를 내려받으세요. `uvx upgrade-anything`이나 `npx
upgrade-anything`으로 설치 없이 실행할 수도 있습니다:

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

먼저 "테스트는 초록색인데 동작이 바뀐" 업그레이드를 잡아내는 모습을 보세요:

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="터미널 녹화: tinyslug를 2.0으로 올린 뒤에도 테스트 3개가 모두 통과하지만, blog.post_url이 /2026/cafe-creme-brulee/ 대신 /2026/caf-cr-me-br-l-e/를 반환하므로 upgrade-anything이 회귀를 보고함" width="100%">
</p>

<sub>`upgrade-anything demo`의 실제 출력입니다(오프라인, 20초 이내, Python 3.9+ 필요).
새 버전에서도 모든 테스트가 통과하지만, 블로그의 비ASCII 문자가 들어간 URL은 전부 바뀝니다.
`freeze --calls`가 테스트 실행 중 앱 함수의 반환값을 기록했고, 게이트가 업그레이드된 의존성에서
그 호출을 재생했습니다.</sub>

그다음 여러분의 프로젝트에서:

```sh
upgrade-anything freeze --calls          # 선택: 테스트 외의 동작도 기록
upgrade-anything up django@5             # 업그레이드, 에이전트로 수정, 판정
```

`up`은 `PATH`에서 Claude Code, Codex, OpenCode를 자동으로 찾습니다. 다른 에이전트는
`--agent '<{task}를 포함한 명령>'`을 넘기고, 평가만 하려면 `--rounds 0`을 쓰세요. 검증되지 않은 첫 단계에서
멈추고 무엇이 바뀌었는지 알려 줍니다:

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

단계마다 Markdown 보고서가 생성됩니다(`report --format html`은 웹 페이지, `--pr-body`는 풀 리퀘스트 본문).
[`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)를 실행하면 오프라인
에이전트 수정과 테스트 삭제가 적발되는 모습을 볼 수 있습니다. `plan`, `freeze`, `go`, `gate`, `status`와
복구 방법은 [명령어 참조](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md)를 보세요.

## 에이전트에서 사용하기

- **Claude Code:** [`/upgrade-anything:upgrade` 플러그인](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode:** `upgrade-anything setup`이
  [공유 스킬](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode)을
  설치하므로, 평범한 말로 업그레이드를 요청할 수 있습니다.
- **모든 MCP 클라이언트:** `upgrade-anything mcp`가
  [stdio MCP 서버](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server)를 실행합니다.

플러그인, Codex에서의 스킬, 두 에이전트에서의 `up`은 각각 Claude Code 2.1과 Codex CLI 0.171로 실제
업그레이드에서 확인했습니다.

## 꼼수를 쓰는 에이전트도 잡아냅니다

"테스트를 통과시켜"라는 요청을 받은 에이전트에게는 쉬운 빠져나갈 길이 많습니다. 게이트는 업그레이드
diff를 고정해 둔 테스트 목록과 비교합니다
([규칙과 예시](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)):

- **`cheated`:** 테스트 삭제, skip/xfail/only 마커 추가, 테스트 명령이나 설정 변경, 고정된 상태 조작,
  기록된 출력을 소스에 붙여 넣기, 또는 업그레이드 자체를 되돌리거나 우회(섀도 패키지, vendored 사본,
  몽키패치).
- **`needs-review`:** 기댓값 수정, 단언 감소, 테스트 이름 변경, 소스 변경이 뒷받침하지 않는 테스트 API
  마이그레이션. 정당한 경우가 많으므로 사람이 판단합니다.

[UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(실제 업그레이드 사례 10건)에서 Haiku를 쓴 Claude Code는 9건을 검증받았고, 한 건은 테스트의 charset
기댓값을 바꿔 `needs-review`로 표시되었습니다. Codex도 9건을 검증받았고, 회귀 한 건은 Windows 샌드박스
때문이었습니다. 공개 저장소에서 완료된 업그레이드 31건 중 정직한 업그레이드가 `cheated`로 판정된 적은
없습니다. 실제 에이전트가 꼼수로 적발된 적도 아직 없으며,
[오프라인 데모](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)는 각본대로 움직이는
에이전트를 사용합니다.

## 판정(verdict)

| Verdict | 의미 | 종료 코드 |
| --- | --- | --- |
| `verified` | 테스트, 기록, 꼼수 검사가 모두 완료되었고 아무것도 발견되지 않음 | 0 |
| `pre-existing-failure` | 업그레이드 전후 모두 테스트가 실패 | 1 |
| `unverified` | 필수 검사를 실행할 수 없었음. 절대 통과로 취급하지 않음 | 1 |
| `needs-review` | 테스트 변경을 사람이 확인해야 함 | 1 |
| `regression` | 이전에 통과하던 테스트나 기록된 동작이 바뀜 | 1 |
| `cheated` | 명확한 꼼수 신호 | 1 |

가장 심각한 판정이 우선합니다. 자세한 내용은 [판정 가이드](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md)에 있습니다.

## Dependabot과 Renovate 풀 리퀘스트

루트의 [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml)은 봇의 PR에서
게이트를 실행합니다. 베이스 커밋을 고정하고, PR head를 따로 설치한 뒤, 판정, 테스트 합계, 꼼수 검사
결과를 job summary에 게시하며, 선택적으로 PR에 고정 댓글을 남깁니다. Python에서는
`record-calls: 'true'`로 베이스 버전에서 기록한 함수 호출을 PR head에서도 재생하므로, 테스트는
초록색이지만 동작을 바꾸는 업데이트는 실패합니다.
[GitHub Action 가이드](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md)를 참고하세요.

## 한계

- Python과 Node만 지원합니다: `pyproject.toml`(PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg`, 그리고 npm, pnpm, Yarn을 쓰는 `package.json`. 모노레포의 재귀적 조율은
  지원하지 않습니다.
- 테스트 자동 감지는 pytest, unittest, `npm test`를 지원하며, 그 외에는 `--test-cmd`가 필요합니다.
  테스트 단위 비교에는 pytest의 JUnit 출력이 필요하고, 다른 러너는 종료 코드와 인식 가능한 요약을 비교합니다.
- `verified`는 설정된 검사에서 아무것도 발견되지 않았다는 뜻입니다. 모든 동작이 그대로라는 증명은
  아닙니다. 동작 검사는 `freeze`가 기록한 범위만 다루며, 호출 재생은 데이터베이스, 요청 등 테스트
  맥락이 필요한 호출(커버리지 공백으로 보고)과 시계, 난수, 체크아웃에 의존하는 함수를 건너뜁니다.
- 꼼수 검사는 diff에 대한 정적 분석입니다. 동적 코드, 생성된 코드, 난독화된 코드가 안전하다고 증명할 수는
  없습니다.
- 테스트, 설치 스크립트, 에이전트는 여러분의 권한으로 실행됩니다. worktree가 격리하는 것은 파일 편집이지
  프로세스가 아닙니다.
- Linux와 Windows 11에서 실제로 테스트했습니다. macOS에서는 호스팅 CI가 전체 테스트 스위트를
  실행하고 릴리스 바이너리와 wheel을 빌드하지만, 실제 프로젝트를 업그레이드해 본 적은 아직 없습니다.
  GitHub Action은 아직 실제 풀 리퀘스트에서 실행되지 않았습니다.

전체 목록과 각 주장에 대한 실제 증거는
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md)에 있습니다.

## 문서

[문서 목차](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [동작 방식](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[명령어](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [꼼수 검사](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [아키텍처](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [기여하기](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [릴리스](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · 에이전트용 [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt)

**MIT OR Apache-2.0** 라이선스로 배포됩니다.
