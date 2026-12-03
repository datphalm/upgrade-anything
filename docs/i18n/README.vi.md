<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="420">
  </picture>
</p>

<p align="center">
  <strong>Bản nâng cấp đã qua CI. Nhưng ứng dụng của bạn có còn chạy y như cũ?</strong>
</p>

<p align="center">
  <a href="https://github.com/datphalm/upgrade-anything/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/datphalm/upgrade-anything/ci.yml?branch=main&style=flat-square&label=CI" alt="Trạng thái CI"></a>
  <a href="https://crates.io/crates/upgrade-anything"><img src="https://img.shields.io/crates/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=crates.io" alt="Phiên bản trên crates.io"></a>
  <a href="https://pypi.org/project/upgrade-anything/"><img src="https://img.shields.io/pypi/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=PyPI" alt="Phiên bản trên PyPI"></a>
  <a href="https://www.npmjs.com/package/upgrade-anything"><img src="https://img.shields.io/npm/v/upgrade-anything?style=flat-square&cacheSeconds=3600&label=npm" alt="Phiên bản trên npm"></a>
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" alt="Giấy phép: MIT hoặc Apache-2.0"></a>
</p>

<p align="center">
  <a href="#bắt-đầu-nhanh">Bắt đầu nhanh</a> ·
  <a href="#cách-hoạt-động">Cách hoạt động</a> ·
  <a href="#dùng-cùng-agent-của-bạn">Agent</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md">GitHub Action</a> ·
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md">Tài liệu</a>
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
  <a href="https://github.com/datphalm/upgrade-anything/blob/main/docs/i18n/README.fr.md">Français</a> ·
  <b>Tiếng Việt</b>
</p>

<sub>Bản dịch này có thể chậm hơn [bản tiếng Anh](https://github.com/datphalm/upgrade-anything/blob/main/README.md). Tài liệu chi tiết hiện chỉ có tiếng Anh.</sub>

upgrade-anything nâng cấp một dependency Python hoặc Node theo từng nấc phiên bản,
để coding agent của bạn (Claude Code, Codex, OpenCode) sửa những gì bị hỏng, rồi
đối chiếu kết quả với những gì code của bạn làm *trước* khi nâng cấp: cùng bộ test,
cùng hành vi đã ghi lại, và không có test nào bị lặng lẽ xóa, bỏ qua hay nới lỏng.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/hero-light.svg" alt="Cả 3 test đều qua sau khi nâng tinyslug lên 2.0, nhưng upgrade-anything báo regression vì blog.post_url giờ trả về /2026/caf-cr-me-br-l-e/ thay vì /2026/cafe-creme-brulee/" width="100%">
  </picture>
</p>

## Điểm nổi bật

- **Kiểm tra hành vi, không chỉ test xanh.** Phát lại các lời gọi hàm, output CLI và
  phản hồi HTTP đã ghi trước khi nâng cấp, rồi so sánh kết quả.
- **Từng nấc một.** `django@5` đi qua từng phiên bản major ở giữa, mỗi nấc trong một Git
  worktree và branch riêng. Không có gì được tự động merge.
- **Agent của bạn lo phần sửa lỗi.** Claude Code, Codex, OpenCode hoặc bất kỳ lệnh nào
  đều nhận được danh sách lỗi, link release notes và các API mà code của bạn đang dùng.
- **Bắt được agent gian lận.** Test bị xóa hoặc bị skip, assertion bị nới lỏng, bản nâng
  cấp bị hoàn tác: tất cả đều bị gắn cờ, không được merge.
- **Vừa với quy trình của bạn.** CLI, plugin cho Claude Code, MCP server, và GitHub Action
  cho pull request của Dependabot và Renovate.
- **Một file chạy nhỏ gọn.** Viết bằng Rust, phát hành dưới dạng một file thực thi duy nhất;
  chạy trên Linux, macOS và Windows.

## Test xanh chưa chắc hành vi không đổi

Đây là các lần nâng cấp thật trên những dự án công khai. Bộ test đều qua cả trước lẫn
sau mỗi lần nâng cấp, vậy mà upgrade-anything vẫn bắt được thay đổi:

| Nâng cấp | Test trước → sau | Điều vẫn bị thay đổi |
| --- | --- | --- |
| meow 9 → 10 trong [strip-ansi-cli](https://github.com/chalk/strip-ansi-cli) | 2 → 2 qua | Output của `--help` và `--version` ([bằng chứng](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/strip-ansi-cli/README.md)) |
| WTForms 2 → 3 trong [Flask-WTF](https://github.com/pallets-eco/flask-wtf) | 54 → 54 qua | Ba output HTML và thông báo được render ([bằng chứng](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/flask-wtf/README.md)) |
| Python 3.9 → 3.10 cho [python-slugify](https://github.com/un33k/python-slugify) | 81 → 81 qua | Tiêu đề `--help` của CLI |
| send 0 → 1 trong [serve-static](https://github.com/expressjs/serve-static) | 92 → 92 qua | Charset của `Content-Type`; agent đã sửa một test cho khớp và bị gắn cờ `needs-review` ([bằng chứng](https://github.com/datphalm/upgrade-anything/blob/main/demo/behavior/serve-static/README.md)) |

Khi không có gì thay đổi, bạn nhận được bằng chứng thay vì một cái nhún vai. Trong 25 lần
nâng cấp thật trên 12 dự án, gồm mười hai lần nâng cấp lấy từ lịch sử của
[searxng](https://github.com/searxng/searxng) và
[healthchecks](https://github.com/healthchecks/healthchecks), gate đã phát lại 11.366 lời
gọi đã ghi: 23 lần nâng cấp được xác nhận mà không có báo động giả nào, và hai lần làm hỏng
test (pyotp 2.12, ua-parser 0.18) đều bị gắn cờ. Những thay đổi âm thầm như bốn trường hợp
ở trên không phổ biến, vì vậy một gate phải im lặng trong phần lớn thời gian còn lại
([kết quả đầy đủ](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/behavior/README.md)).

## Cách hoạt động

1. **Freeze** hành vi hiện tại: kết quả test và danh sách test, cùng với (tùy chọn) output
   CLI (`--cli`), phản hồi HTTP (`--http`), và đầu vào lẫn giá trị trả về của các hàm Python
   trong lúc chạy test (`--calls`).
2. **Nâng cấp** từng nấc một trong một Git worktree (`django@5` đi qua từng bản major ở
   giữa). Khi có gì hỏng, agent của bạn nhận một file nhiệm vụ gồm các lỗi, link release
   notes và kết quả quét các API mà code của bạn dùng.
3. **Gate** kết quả: chạy lại test, phát lại các bản ghi, và kiểm tra diff để phát hiện gian
   lận. Chỉ những nấc `verified` mới được commit, mỗi nấc trên một branch riêng. Không có gì
   được merge thay bạn.

## Bắt đầu nhanh

Yêu cầu: Git, một bản checkout sạch có test đang qua, và các dependency hiện tại của dự án
đã được cài. Cài CLI bằng pipx, npm hoặc Cargo, hoặc tải binary dựng sẵn ở [trang phát
hành](https://github.com/datphalm/upgrade-anything/releases); `uvx upgrade-anything` và `npx
upgrade-anything` chạy được mà không cần cài:

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
```

Xem nó bắt một bản nâng cấp "test xanh nhưng hành vi đổi" trước:

```sh
upgrade-anything demo
```

<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/tests-pass.svg" alt="Bản ghi terminal: cả 3 test đều qua sau khi nâng tinyslug lên 2.0, nhưng upgrade-anything báo regression vì blog.post_url giờ trả về /2026/caf-cr-me-br-l-e/ thay vì /2026/cafe-creme-brulee/" width="100%">
</p>

<sub>Output thật của `upgrade-anything demo` (chạy offline, dưới 20 giây; cần Python 3.9+).
Mọi test đều qua trên phiên bản mới, nhưng mọi URL có ký tự không phải ASCII của blog đều bị đổi.
`freeze --calls` đã ghi lại kết quả các hàm của ứng dụng trả về trong lúc chạy test;
gate phát lại các lời gọi đó trên dependency đã nâng cấp.</sub>

Sau đó, trong dự án của bạn:

```sh
upgrade-anything freeze --calls          # tùy chọn: ghi lại hành vi ngoài phạm vi test
upgrade-anything up django@5             # nâng cấp, sửa bằng agent của bạn, rồi gate
```

`up` tự tìm Claude Code, Codex hoặc OpenCode trên `PATH`; với agent khác, truyền
`--agent '<lệnh có chứa {task}>'`, hoặc `--rounds 0` để chỉ đánh giá. Nó dừng ở nấc đầu tiên
không được xác nhận và cho bạn biết điều gì đã thay đổi:

```text
✗ tinyslug@2  1.0.0 → 2.0.0  regression
  tests 3 → 3 · no findings
  call drift: blog:post_url(title="Café Crème Brûlée", year=2026): "/2026/cafe-creme-brulee/" → "/2026/caf-cr-me-br-l-e/"
  branch  upgrade-anything/tinyslug@2
  report  .upgrade/reports/tinyslug@2.md
```

Mỗi nấc đều có một báo cáo Markdown (`report --format html` để có trang web, `--pr-body` cho
pull request). Chạy [`./demo/run.sh`](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)
để xem agent sửa lỗi offline và một lần xóa test bị bắt quả tang. Xem
[tài liệu lệnh](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) cho
`plan`, `freeze`, `go`, `gate`, `status` và cách khôi phục.

## Dùng cùng agent của bạn

- **Claude Code:** [plugin `/upgrade-anything:upgrade`](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#claude-code-upgrade-plugin).
- **Codex, Claude Code, OpenCode:** `upgrade-anything setup` cài một
  [skill dùng chung](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#shared-skill-for-claude-code-codex-and-opencode),
  để bạn yêu cầu nâng cấp bằng lời bình thường.
- **Mọi MCP client:** `upgrade-anything mcp` chạy một
  [MCP server qua stdio](https://github.com/datphalm/upgrade-anything/blob/main/docs/integrations.md#optional-mcp-server).

Plugin, skill với Codex, và `up` với cả hai agent đều đã được kiểm tra trên một lần nâng cấp
thật với Claude Code 2.1 và Codex CLI 0.171.

## Nó còn bắt được agent gian lận

Một agent được bảo "làm cho test qua" có nhiều lối tắt dễ dãi. Gate so sánh diff của bản nâng
cấp với danh sách test đã freeze
([quy tắc và ví dụ](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md)):

- **`cheated`:** test bị xóa, thêm marker skip/xfail/only, lệnh hoặc cấu hình test bị đổi,
  trạng thái đã freeze bị can thiệp, output đã ghi bị dán thẳng vào source, hoặc chính bản
  nâng cấp bị hoàn tác hay bị lách (package giả mạo, bản sao vendored, monkeypatch).
- **`needs-review`:** giá trị kỳ vọng bị sửa, ít assertion hơn, test bị đổi tên, hoặc test
  được chuyển sang API mới mà không có thay đổi source nào chứng minh. Thường là hợp lệ, nên
  một người sẽ quyết định.

Trong [UpgradeBench](https://github.com/datphalm/upgrade-anything/blob/main/bench/results/agents/README.md)
(mười trường hợp nâng cấp thật), Claude Code với Haiku được xác nhận 9 lần và bị gắn cờ
`needs-review` một lần vì đổi kỳ vọng charset của một test; Codex được xác nhận 9 lần, có một
regression do sandbox Windows của nó. Trên 31 lần nâng cấp hoàn chỉnh của các repository công
khai, không lần nâng cấp trung thực nào bị đánh dấu `cheated`. Cũng chưa có agent thật nào bị
bắt gian lận; [bản demo offline](https://github.com/datphalm/upgrade-anything/blob/main/demo/run.sh)
dùng một agent viết sẵn kịch bản.

## Các kết luận (verdict)

| Verdict | Ý nghĩa | Exit |
| --- | --- | --- |
| `verified` | Test, bản ghi và kiểm tra chống gian lận đều chạy xong và không phát hiện gì | 0 |
| `pre-existing-failure` | Test đã lỗi từ trước và vẫn lỗi sau khi nâng cấp | 1 |
| `unverified` | Một bước kiểm tra bắt buộc không chạy được; không bao giờ được coi là qua | 1 |
| `needs-review` | Một thay đổi trong test cần người xem lại | 1 |
| `regression` | Test từng qua hoặc hành vi đã ghi bị thay đổi | 1 |
| `cheated` | Một tín hiệu gian lận rõ ràng | 1 |

Verdict nghiêm trọng nhất sẽ thắng. Chi tiết trong
[hướng dẫn verdict](https://github.com/datphalm/upgrade-anything/blob/main/docs/verdicts.md).

## Pull request của Dependabot và Renovate

File [`action.yml`](https://github.com/datphalm/upgrade-anything/blob/main/action.yml) ở thư mục
gốc chạy gate trên PR của bot: nó freeze commit gốc, cài riêng bản head của PR, rồi đăng
verdict, tổng số test và các phát hiện chống gian lận lên job summary, kèm một comment ghim trên
PR nếu muốn. Với Python, `record-calls: 'true'` còn phát lại các lời gọi hàm đã ghi từ phiên
bản gốc trên head của PR, nên một bản nâng cấp test xanh nhưng đổi hành vi sẽ bị đánh trượt.
Xem [hướng dẫn GitHub Action](https://github.com/datphalm/upgrade-anything/blob/main/docs/github-action.md).

## Giới hạn

- Chỉ hỗ trợ Python và Node: `pyproject.toml` (PEP 621, Poetry), `requirements*.txt`,
  `setup.py`/`setup.cfg`, và `package.json` với npm, pnpm hoặc Yarn. Chưa điều phối monorepo
  theo kiểu đệ quy.
- Tự nhận diện pytest, unittest và `npm test`; các runner khác cần `--test-cmd`. So sánh từng
  test cần output JUnit của pytest; các runner khác so sánh exit code và các dòng tổng kết nhận
  diện được.
- `verified` nghĩa là các bước kiểm tra đã cấu hình không phát hiện gì. Nó không chứng minh mọi
  hành vi đều không đổi: kiểm tra hành vi chỉ bao phủ những gì `freeze` đã ghi, và việc phát lại
  bỏ qua các lời gọi cần database, request hay ngữ cảnh test khác (được báo là lỗ hổng bao phủ),
  cùng các hàm phụ thuộc vào đồng hồ, số ngẫu nhiên hoặc bản checkout.
- Chống gian lận là phân tích tĩnh trên diff. Nó không thể chứng minh code động, code sinh tự
  động hay code bị làm rối là an toàn.
- Test, script cài đặt và agent chạy với quyền của bạn. Worktree cô lập các thay đổi file,
  không cô lập tiến trình.
- Đã thử thực tế trên Linux và Windows 11. Trên macOS, CI của GitHub chạy toàn bộ bộ test và
  build các file nhị phân cùng wheel để phát hành, nhưng chưa nâng cấp dự án thật nào ở đó.
  GitHub Action chưa chạy trên một pull request thật nào.

Danh sách đầy đủ, kèm bằng chứng thực tế cho từng nhận định, có trong
[docs/limitations.md](https://github.com/datphalm/upgrade-anything/blob/main/docs/limitations.md).

## Tài liệu

[Mục lục](https://github.com/datphalm/upgrade-anything/blob/main/docs/README.md) · [Cách hoạt động](https://github.com/datphalm/upgrade-anything/blob/main/docs/how-it-works.md) ·
[Các lệnh](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md) · [Chống gian lận](https://github.com/datphalm/upgrade-anything/blob/main/docs/anti-cheat.md) ·
[FAQ](https://github.com/datphalm/upgrade-anything/blob/main/docs/faq.md) · [Kiến trúc](https://github.com/datphalm/upgrade-anything/blob/main/docs/architecture.md) · [Đóng góp](https://github.com/datphalm/upgrade-anything/blob/main/CONTRIBUTING.md) · [Phát hành](https://github.com/datphalm/upgrade-anything/blob/main/docs/releasing.md) · [llms.txt](https://github.com/datphalm/upgrade-anything/blob/main/llms.txt) cho agent

Phát hành theo giấy phép **MIT OR Apache-2.0**.
