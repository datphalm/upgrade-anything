<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>升級通過了 CI。可是你的應用程式還和以前一樣嗎？</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="CI 狀態"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="crates.io 版本"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="PyPI 版本"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="npm 版本"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="授權：MIT 或 Apache-2.0"></a>
</p>

<p align="center">
  <a href="#快速開始">快速開始</a> ·
  <a href="#運作原理">運作原理</a> ·
  <a href="#在你的-agent-中使用">Agent</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">文件</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ja.md">日本語</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>本譯文可能落後於[英文版](https://github.com/datphalm/upgrade-anything/blob/main/README.md)。詳細文件目前只有英文。</sub>

upgrade-anything 依照版本階梯逐級升級 Python 或 Node 相依套件，讓你的程式設計 agent（Claude Code、Codex、OpenCode）修復出問題的地方，再把結果和升級*之前*程式碼的行為對照：同樣的測試、同樣的已錄製行為，而且沒有任何測試被悄悄刪除、跳過或削弱。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="把 tinyslug 升級到 2.0 後 3 個測試全部通過，但 upgrade-anything 回報了回歸，因為 blog.post_url 現在回傳 /2026/caf-cr-me-br-l-e/ 而不是 /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## 亮點

- **檢查行為，而不只是綠色的測試。** 重播升級前錄製的函式呼叫、CLI 輸出和 HTTP 回應，並比較結果。
- **一次一級。** `django@5` 會依序經過中間的每個主版本，每一級都在獨立的 Git worktree 和分支中進行。不會替你合併任何東西。
- **由你的 agent 負責修復。** Claude Code、Codex、OpenCode 或任何指令都會收到失敗資訊、release notes 連結，以及你的程式碼用到的 API。
- **揪出作弊的 agent。** 被刪除或跳過的測試、被削弱的斷言、被還原的升級都會被標記，而不會被合併。
- **融入你的工作流程。** 提供 CLI、Claude Code 外掛、MCP 伺服器，以及用於 Dependabot 和 Renovate pull request 的 GitHub Action。
- **小巧的單一執行檔。** 以 Rust 撰寫，以單一執行檔發佈；支援 Linux、macOS 和 Windows。

## 測試通過不等於行為不變

以下是對公開專案的真實升級。每次升級前後測試套件都全部通過，但 upgrade-anything 仍然抓到了變化：

| 升級 | 測試 前 → 後 | 仍然發生的變化 |
| --- | --- | --- |
| [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) 中的 meow 9 → 10 | 2 → 2 通過 | `--help` 和 `--version` 的輸出（[證據](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)） |
| [Flask-WTF](https://github.com/pallets-eco/flask-wtf) 中的 WTForms 2 → 3 | 54 → 54 通過 | 三處算繪出的 HTML 和訊息輸出（[證據](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)） |
| [python-slugify](https://github.com/un33k/python-slugify) 的 Python 3.9 → 3.10 | 81 → 81 通過 | CLI `--help` 的標題 |
| [serve-static](https://github.com/expressjs/serve-static) 中的 send 0 → 1 | 92 → 92 通過 | `Content-Type` 的 charset；agent 修改了一個測試來配合，被標記為 `needs-review`（[證據](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)） |

什麼都沒變時，你拿到的是證據，而不是一句「應該沒問題」。在 12 個專案的 25 次真實升級中（包括來自[searxng](https://github.com/searxng/searxng) 和[healthchecks](https://github.com/healthchecks/healthchecks) 歷史的十二次版本升級），gate 重播了11,366 次已錄製的呼叫：23 次升級通過驗證且沒有誤報，兩次導致測試失敗的升級（pyotp 2.12、ua-parser 0.18）都被標記出來。像上面四個例子那樣的靜默變化並不常見，所以 gate 在其餘時間必須保持安靜（[完整結果](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)）。

## 運作原理

1. **Freeze（凍結）** 目前的行為：測試結果和測試清單，以及可選的 CLI 輸出（`--cli`）、HTTP 回應（`--http`），和測試執行期間 Python 函式的輸入與回傳值（`--calls`）。
2. **Upgrade（升級）** 在 Git worktree 中一次升一級（`django@5` 會經過中間的每個主版本）。出問題時，你的 agent 會收到一個任務檔，內含失敗資訊、release notes 連結，以及你的程式碼所用 API 的掃描結果。
3. **Gate（把關）** 結果：重新執行測試、重播錄製內容，並檢查 diff 是否有作弊。只有 `verified`的版本級才會被提交，每一級都在獨立的分支上。不會替你合併任何東西。

## 快速開始

需求：Git、一個測試通過的乾淨 checkout，並已安裝專案目前的相依套件。用 pipx、npm 或 Cargo 安裝 CLI，或從[發布頁面](https://github.com/datphalm/upgrade-anything/releases)下載預先建置的執行檔；`uvx upgrade-anything` 和 `npx upgrade-anything` 不需安裝即可執行：

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

先看看它如何抓到一次「測試通過但行為改變」的升級：

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="終端機錄影：把 tinyslug 升級到 2.0 後 3 個測試全部通過，但 upgrade-anything 回報了回歸，因為 blog.post_url 現在回傳 /2026/caf-cr-me-br-l-e/ 而不是 /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>`upgrade-anything demo` 的真實輸出（離線執行，不到 20 秒；需要 Python 3.9+）。新版本上所有測試都通過了，但部落格中每個含非 ASCII 字元的 URL 都變了。`freeze --calls` 在測試執行期間記錄了應用程式函式的回傳值；gate 在升級後的相依套件上重播了這些呼叫。</sub>

然後在你的專案中：

```sh
upgrade-anything freeze --calls          # 可選：記錄測試以外的行為
upgrade-anything up django@5             # 升級、用你的 agent 修復、把關
```

`up` 會在 `PATH` 上自動偵測 Claude Code、Codex 或 OpenCode；其他 agent 請傳入`--agent '<包含 {task} 的指令>'`，或用 `--rounds 0` 只做評估。它會在第一個未通過驗證的版本級停下，並告訴你發生了什麼變化：

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

每個版本級都會產生一份 Markdown 報告（`report --format html` 產生網頁，`--pr-body` 產生 pull request描述）。執行 [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)可以看到離線的 agent 修復，以及一次被抓到的測試刪除。`plan`、`freeze`、`go`、`gate`、`status`和復原操作請參考[指令參考](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md)。

## 在你的 agent 中使用

- **Claude Code：** [`/upgrade-anything:upgrade` 外掛](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin)。
- **Codex、Claude Code、OpenCode：** `upgrade-anything setup` 會安裝一個[共用 skill](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode)，讓你用自然語言要求升級。
- **任何 MCP 用戶端：** `upgrade-anything mcp` 會執行一個[stdio MCP 伺服器](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server)。

外掛、搭配 Codex 的 skill，以及搭配兩種 agent 的 `up`，都已在 Claude Code 2.1 和 Codex CLI 0.171上經過真實升級的驗證。

## 它還能揪出作弊的 agent

被要求「讓測試通過」的 agent 有很多投機取巧的辦法。gate 會把升級的 diff 和凍結的測試清單做比較（[規則與範例](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)）：

- **`cheated`：** 刪除測試，新增 skip/xfail/only 標記，修改測試指令或設定，竄改凍結狀態，把錄製的輸出貼進原始碼，或者還原、繞過升級本身（影子套件、vendored 副本、monkeypatch）。
- **`needs-review`：** 修改期望值、減少斷言、重新命名測試，或沒有任何原始碼變更佐證的測試 API 遷移。這些往往是合理的，所以由人來決定。

在 [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)（十個真實升級案例）中，使用 Haiku 的 Claude Code 通過驗證 9 次，有一次因修改某個測試的 charset期望值而被標記為 `needs-review`；Codex 通過驗證 9 次，有一次回歸是它的 Windows 沙箱造成的。在公開儲存庫的31 次完整升級中，沒有任何誠實的升級被標記為 `cheated`。目前也還沒抓到真正的 agent 作弊；[離線示範](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)用的是一個寫好腳本的 agent。

## 判定結果（verdict）

| Verdict | 意義 | 結束碼 |
| --- | --- | --- |
| `verified` | 測試、錄製內容和反作弊檢查全部完成，沒有發現任何問題 | 0 |
| `pre-existing-failure` | 測試在升級前後都失敗 | 1 |
| `unverified` | 某項必要的檢查無法執行；絕不會被當成通過 | 1 |
| `needs-review` | 某處測試變更需要人工檢視 | 1 |
| `regression` | 之前通過的測試或已錄製的行為發生了變化 | 1 |
| `cheated` | 出現明確的作弊訊號 | 1 |

以最嚴重的判定為準。詳情見[判定指南](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md)。

## Dependabot 和 Renovate 的 pull request

根目錄的 [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) 會在機器人PR 上執行 gate：它凍結基準 commit，另外安裝 PR 的 head，並把判定結果、測試總數和反作弊發現發佈到 job summary，也可以選擇發一則置頂的 PR 留言。對於 Python，`record-calls: 'true'` 還會在 PR head上重播基準版本錄製的函式呼叫，因此測試通過但改變了行為的版本升級會被判為失敗。請參考[GitHub Action 指南](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md)。

## 限制

- 只支援 Python 和 Node：`pyproject.toml`（PEP 621、Poetry）、`requirements*.txt`、`setup.py`/`setup.cfg`，以及使用 npm、pnpm 或 Yarn 的 `package.json`。不支援遞迴的 monorepo 協調。
- 自動辨識 pytest、unittest 和 `npm test`；其他執行器需要 `--test-cmd`。逐一比較每個測試需要 pytest 的JUnit 輸出；其他執行器比較結束碼和可辨識的摘要。
- `verified` 代表已設定的檢查沒有發現問題，並不證明所有行為都沒變：行為檢查只涵蓋 `freeze`錄製的內容，呼叫重播會略過需要資料庫、請求或其他測試情境的呼叫（會回報為涵蓋缺口），以及依賴時鐘、亂數或 checkout 的函式。
- 反作弊是對 diff 的靜態分析，無法證明動態、自動產生或混淆的程式碼是安全的。
- 測試、安裝腳本和 agent 以你的權限執行。worktree 隔離的是檔案修改，而不是行程。
- 已在 Linux 和 Windows 11 上實地測試。在 macOS 上，代管 CI 會執行完整的測試套件並建置發佈用的執行檔和 wheel，但尚未在那裡升級過真實專案。GitHub Action 還沒有在真實的拉取請求上執行過。

完整清單以及每項說法的實地證據見[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md)。

## 文件

[文件索引](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [運作原理](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) · [指令](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [反作弊](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) · [FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [架構](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [貢獻指南](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [發佈](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · 給 agent 使用的 [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt)

採用 **MIT OR Apache-2.0** 雙授權。
