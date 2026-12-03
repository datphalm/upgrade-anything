"""Deterministic terminal rendering cases for the Rich field upgrade."""

import io
import json
import sys

from rich.console import Console
from rich.markdown import Markdown


CASES = {
    "blocks": "# Upgrade proof\n\nA **bold** word and *emphasis*.\n\n> A quoted paragraph.\n\n---\n\nLast line.",
    "lists": "1. First item\n2. Second item\n   - Nested **strong**\n   - Another entry\n\n- Unordered\n- Final item",
    "links": "[Documentation](https://example.invalid/docs) and `inline_code()`\n\n![Alt text](https://example.invalid/image.png)\n\nEscaped \\*asterisks\\* &amp; entities.",
    "code": "```python\ndef greet(name):\n    return f'Hello, {name}!'\n```\n\n    indented code\n    second line",
    "table": "| Name | Count |\n| :--- | ---: |\n| Alpha | 12 |\n| Beta | 345 |\n\nA long paragraph wraps across the fixed console width without relying on the real terminal size.",
}


def render(name):
    stream = io.StringIO()
    console = Console(file=stream, width=52, color_system=None,
                      force_terminal=False, legacy_windows=False)
    console.print(Markdown(CASES[name], hyperlinks=False))
    return stream.getvalue()


if __name__ == "__main__":
    print(json.dumps({"schema": "upgrade-anything/rich-behavior@1",
                      "case": sys.argv[1], "output": render(sys.argv[1])},
                     sort_keys=True))
