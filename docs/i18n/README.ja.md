<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>アップグレードは CI を通った。でも、アプリの動きは本当に同じですか？</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="CI ステータス"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="crates.io のバージョン"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="PyPI のバージョン"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="npm のバージョン"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="ライセンス：MIT または Apache-2.0"></a>
</p>

<p align="center">
  <a href="#クイックスタート">クイックスタート</a> ·
  <a href="#仕組み">仕組み</a> ·
  <a href="#エージェントから使う">エージェント</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">ドキュメント</a>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/README.md">English</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ko.md">한국어</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.es.md">Español</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.pt-BR.md">Português</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.ru.md">Русский</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.de.md">Deutsch</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.vi.md">Tiếng Việt</a>
</p>

<sub>この翻訳は[英語版](https://github.com/datphalm/upgrade-anything/blob/main/README.md)より古い場合があります。詳しいドキュメントは現在英語のみです。</sub>

upgrade-anything は Python または Node の依存関係をバージョンの段（rung）ごとに一段ずつアップグレードし、コーディングエージェント（Claude Code、Codex、OpenCode）に壊れた箇所を修正させたうえで、その結果をアップグレード*前*のコードの振る舞いと照合します。同じテスト、同じ記録済みの振る舞い、そして途中でテストがこっそり削除・スキップ・弱体化されていないこと、を確かめます。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="tinyslug を 2.0 に上げても 3 つのテストはすべて通るが、blog.post_url が /2026/cafe-creme-brulee/ ではなく /2026/caf-cr-me-br-l-e/ を返すようになったため upgrade-anything はリグレッションを報告する" width="100%">
  </picture>
</p>

## 特長

- **緑のテストだけでなく、振る舞いを確認。** アップグレード前に記録した関数呼び出し、CLI 出力、HTTP レスポンスを再生し、結果を比較します。
- **一段ずつ。** `django@5` は間にある各メジャーバージョンを順にたどり、それぞれ専用の Git worktree とブランチで作業します。勝手にマージはしません。
- **修正はあなたのエージェントが担当。** Claude Code、Codex、OpenCode、または任意のコマンドが、失敗内容、リリースノートへのリンク、コードが使っている API を受け取ります。
- **ズルをするエージェントを見抜く。** 削除・スキップされたテスト、弱められたアサーション、元に戻されたアップグレードはフラグが立ち、マージされません。
- **いつものワークフローに。** CLI、Claude Code プラグイン、MCP サーバー、そして Dependabot とRenovate のプルリクエスト向けの GitHub Action。
- **小さな単一バイナリ。** Rust 製で、単一の実行ファイルとして配布。Linux、macOS、Windows で動作します。

## テストが緑でも、振る舞いが同じとは限らない

以下は公開プロジェクトでの実際のアップグレードです。いずれもアップグレードの前後でテストスイートはすべて通りましたが、upgrade-anything は変化を検出しました：

| アップグレード | テスト 前 → 後 | それでも変わったもの |
| --- | --- | --- |
| [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) の meow 9 → 10 | 2 → 2 成功 | `--help` と `--version` の出力（[証拠](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)） |
| [Flask-WTF](https://github.com/pallets-eco/flask-wtf) の WTForms 2 → 3 | 54 → 54 成功 | レンダリングされた HTML とメッセージの出力 3 件（[証拠](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)） |
| [python-slugify](https://github.com/un33k/python-slugify) の Python 3.9 → 3.10 | 81 → 81 成功 | CLI の `--help` の見出し |
| [serve-static](https://github.com/expressjs/serve-static) の send 0 → 1 | 92 → 92 成功 | `Content-Type` の charset。エージェントがテストを書き換えて合わせたため `needs-review` に（[証拠](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)） |

何も変わっていないときは、あいまいな「たぶん大丈夫」ではなく証拠が得られます。12 プロジェクトでの25 件の実際のアップグレード（[searxng](https://github.com/searxng/searxng) と[healthchecks](https://github.com/healthchecks/healthchecks) の履歴からの 12 件を含む）で、ゲートは記録済みの呼び出しを 11,366 回再生しました。23 件は誤検知なしで検証され、テストを壊した 2 件（pyotp 2.12、ua-parser 0.18）にはフラグが立ちました。上の 4 件のような静かな変化はまれです。だからこそ、ゲートはそれ以外のときは静かでなければなりません（[全結果](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)）。

## 仕組み

1. **Freeze（凍結）**：現在の振る舞いを記録します。テスト結果とテスト一覧に加え、オプションで CLI 出力（`--cli`）、HTTP レスポンス（`--http`）、テスト実行中の Python 関数の入力と戻り値（`--calls`）。
2. **Upgrade（アップグレード）**：Git worktree の中で一段ずつ上げます（`django@5` は間の各メジャーをたどります）。何かが壊れると、エージェントは失敗内容、リリースノートへのリンク、コードが使う API のスキャン結果を含むタスクファイルを受け取ります。
3. **Gate（判定）**：テストを再実行し、記録を再生し、差分にズルがないか調べます。`verified` の段だけがそれぞれ専用のブランチにコミットされます。勝手にマージはしません。

## クイックスタート

必要なもの：Git、テストが通るクリーンなチェックアウト、プロジェクトの現在の依存関係がインストール済みであること。CLI は pipx、npm、Cargo でインストールするか、[リリースページ](https://github.com/datphalm/upgrade-anything/releases)からビルド済みバイナリをダウンロードします。`uvx upgrade-anything` や `npx upgrade-anything` ならインストールせずに実行できます：

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

まずは「テストは緑なのに振る舞いが変わった」アップグレードを検出する様子を見てみましょう：

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="ターミナルの録画：tinyslug を 2.0 に上げても 3 つのテストはすべて通るが、blog.post_url が /2026/cafe-creme-brulee/ ではなく /2026/caf-cr-me-br-l-e/ を返すようになったため upgrade-anything はリグレッションを報告する" width="100%">
</p>

<sub>`upgrade-anything demo` の実際の出力（オフライン、20 秒以内、Python 3.9+ が必要）。新しいバージョンでもテストはすべて通りますが、ブログの非 ASCII を含む URL はすべて変わってしまいます。`freeze --calls` がテスト実行中にアプリの関数が返した値を記録し、ゲートがアップグレード後の依存関係でその呼び出しを再生しました。</sub>

次に、あなたのプロジェクトで：

```sh
upgrade-anything freeze --calls          # オプション：テスト以外の振る舞いも記録
upgrade-anything up django@5             # アップグレード、エージェントで修正、判定
```

`up` は `PATH` 上の Claude Code、Codex、OpenCode を自動で見つけます。それ以外は`--agent '<{task} を含むコマンド>'` を渡すか、評価だけなら `--rounds 0` を使います。検証されなかった最初の段で止まり、何が変わったかを示します：

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

各段には Markdown のレポートが作られます（`report --format html` で Web ページ、`--pr-body` でプルリクエスト本文）。[`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)を実行すると、オフラインでのエージェントによる修正と、テスト削除が検出される様子を見られます。`plan`、`freeze`、`go`、`gate`、`status` と復旧方法は[コマンドリファレンス](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md)を参照してください。

## エージェントから使う

- **Claude Code：** [`/upgrade-anything:upgrade` プラグイン](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin)。
- **Codex、Claude Code、OpenCode：** `upgrade-anything setup` で[共有スキル](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode)をインストールすると、普通の言葉でアップグレードを頼めます。
- **任意の MCP クライアント：** `upgrade-anything mcp` で[stdio の MCP サーバー](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server)が起動します。

プラグイン、Codex でのスキル、両エージェントでの `up` は、Claude Code 2.1 と Codex CLI 0.171 を使った実際のアップグレードでそれぞれ確認済みです。

## ズルをするエージェントも見抜く

「テストを通して」と頼まれたエージェントには、楽な抜け道がいくつもあります。ゲートはアップグレードの差分を凍結したテスト一覧と比較します（[ルールと例](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)）：

- **`cheated`：** テストの削除、skip/xfail/only マーカーの追加、テストコマンドや設定の変更、凍結した状態の改ざん、記録した出力のソースへの貼り付け、またはアップグレード自体の取り消しや回避（シャドウパッケージ、vendored コピー、モンキーパッチ）。
- **`needs-review`：** 期待値の変更、アサーションの減少、テスト名の変更、ソースの変更が裏付けないテスト API の移行。正当な場合も多いので、人が判断します。

[UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)（実際のアップグレード 10 件）では、Haiku を使った Claude Code は 9 件で検証に成功し、1 件はテストのcharset の期待値を変えたため `needs-review` になりました。Codex も 9 件で成功し、1 件のリグレッションはWindows のサンドボックスが原因でした。公開リポジトリでの完了済みアップグレード 31 件で、誠実なアップグレードが `cheated` と判定されたことはありません。本物のエージェントがズルで捕まった例もまだなく、[オフラインデモ](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)では台本どおりに動くエージェントを使っています。

## 判定（verdict）

| Verdict | 意味 | 終了コード |
| --- | --- | --- |
| `verified` | テスト、記録、ズル検出のチェックがすべて完了し、何も見つからなかった | 0 |
| `pre-existing-failure` | アップグレードの前後どちらでもテストが失敗 | 1 |
| `unverified` | 必須のチェックを実行できなかった。成功とは見なさない | 1 |
| `needs-review` | テストの変更を人が確認する必要がある | 1 |
| `regression` | 以前は通っていたテストや記録済みの振る舞いが変わった | 1 |
| `cheated` | 明確なズルのシグナル | 1 |

最も重い判定が優先されます。詳細は[判定ガイド](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md)にあります。

## Dependabot と Renovate のプルリクエスト

ルートの [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) は bot の PR でゲートを実行します。ベースのコミットを凍結し、PR の head を別にインストールし、判定、テストの合計、ズル検出の結果をジョブサマリーに出力します。PR に固定コメントを付けることもできます。Python では`record-calls: 'true'` により、ベースのバージョンで記録した関数呼び出しを PR の head でも再生するので、テストは緑でも振る舞いを変えるアップデートは失敗になります。[GitHub Action ガイド](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md)を参照してください。

## 制限事項

- 対応は Python と Node のみ：`pyproject.toml`（PEP 621、Poetry）、`requirements*.txt`、`setup.py`/`setup.cfg`、そして npm、pnpm、Yarn を使う `package.json`。モノレポの再帰的な制御は行いません。
- テストの自動検出は pytest、unittest、`npm test` に対応。それ以外は `--test-cmd` を指定します。テスト単位の比較には pytest の JUnit 出力が必要で、他のランナーでは終了コードと認識できるサマリーを比較します。
- `verified` は、設定されたチェックで何も見つからなかったという意味です。すべての振る舞いが不変だと証明するものではありません。振る舞いのチェックは `freeze` が記録した範囲だけを対象とし、呼び出しの再生ではデータベース、リクエスト、その他のテスト文脈が必要な呼び出し（カバレッジの欠落として報告）や、時計・乱数・チェックアウトに依存する関数はスキップされます。
- ズル検出は差分の静的解析です。動的なコード、生成されたコード、難読化されたコードの安全性は証明できません。
- テスト、インストールスクリプト、エージェントはあなたの権限で実行されます。worktree が分離するのはファイルの編集であり、プロセスではありません。
- Linux と Windows 11 で実地テスト済み。macOS ではホスト環境の CI がテストスイート全体を実行し、リリース用のバイナリと wheel をビルドしていますが、実際のプロジェクトのアップグレードはまだ行っていません。GitHub Action は実際のプルリクエストではまだ動かしていません。

全リストと各主張の実地での証拠は[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md) にあります。

## ドキュメント

[目次](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [仕組み](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) · [コマンド](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [ズル検出](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) · [FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [アーキテクチャ](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [コントリビュート](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [リリース](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · エージェント向けの [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt)

ライセンスは **MIT OR Apache-2.0**。
