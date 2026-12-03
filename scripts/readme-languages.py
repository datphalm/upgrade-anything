"""Write the same language row into the English README and every translation in docs/i18n.

Run it after adding a translation to LANGUAGES: python3 scripts/readme-languages.py
"""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
BLOB = "https://github.com/datphalm/upgrade-anything/blob/main/"
LANGUAGES = [
    ("README.md", "English"),
    ("docs/i18n/README.zh-CN.md", "简体中文"),
    ("docs/i18n/README.zh-TW.md", "繁體中文"),
    ("docs/i18n/README.ja.md", "日本語"),
    ("docs/i18n/README.ko.md", "한국어"),
    ("docs/i18n/README.es.md", "Español"),
    ("docs/i18n/README.pt-BR.md", "Português"),
    ("docs/i18n/README.ru.md", "Русский"),
    ("docs/i18n/README.de.md", "Deutsch"),
    ("docs/i18n/README.fr.md", "Français"),
    ("docs/i18n/README.vi.md", "Tiếng Việt"),
]
BLOCK = re.compile(r'<p align="center">\n(?:(?!</p>).)*English(?:(?!</p>).)*</p>', re.S)

for path, _ in LANGUAGES:
    entries = [
        f"<b>{name}</b>" if other == path else f'<a href="{BLOB}{other}">{name}</a>'
        for other, name in LANGUAGES
    ]
    row = '<p align="center">\n  ' + " ·\n  ".join(entries) + "\n</p>"
    file = ROOT / path
    text = file.read_text(encoding="utf-8")
    new, count = BLOCK.subn(lambda _: row, text, count=1)
    assert count == 1, path
    file.write_text(new, encoding="utf-8", newline="\n")
    print("updated", path)
