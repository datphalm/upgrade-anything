"""Render the README hero: what CI shows next to what upgrade-anything shows, from the demo."""
import pathlib

OUT = pathlib.Path(__file__).resolve().parent
SANS = "ui-sans-serif,-apple-system,'Segoe UI',Helvetica,Arial,sans-serif"
MONO = "ui-monospace,SFMono-Regular,Menlo,Consolas,'Liberation Mono',monospace"
THEMES = {
    "dark": dict(card="#161b22", border="#30363d", text="#e6edf3", dim="#8b949e", code="#0d1117",
                 good="#3fb950", bad="#f85149", on="#0d1117", rail="#484f58", mid="#7d8590"),
    "light": dict(card="#f6f8fa", border="#d0d7de", text="#1f2328", dim="#59636e", code="#ffffff",
                  good="#1a7f37", bad="#cf222e", on="#ffffff", rail="#d0d7de", mid="#8c959f"),
}
W, H = 1000, 392


def card(x, accent, c):
    clip = f"card{x}"
    return (f'<clipPath id="{clip}"><rect x="{x}" width="480" height="{H}" rx="12"/></clipPath>'
            f'<g clip-path="url(#{clip})"><rect x="{x}" width="480" height="{H}" fill="{c["card"]}"/>'
            f'<rect x="{x}" width="480" height="4" fill="{accent}"/></g>'
            f'<rect x="{x + .5}" y=".5" width="479" height="{H - 1}" rx="12" fill="none" stroke="{c["border"]}"/>')


def text(x, y, value, c, size=15, color="text", weight=400, font=SANS, anchor="start"):
    return (f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" font-weight="{weight}" '
            f'fill="{c[color]}" text-anchor="{anchor}">{value}</text>')


def badge(x, y, good, c):
    color = c["good"] if good else c["bad"]
    mark = (f'<path d="M{x - 6} {y}l4 4l8-8.5" stroke="{c["on"]}" stroke-width="2.6" fill="none" stroke-linecap="round" stroke-linejoin="round"/>'
            if good else
            f'<path d="M{x - 5} {y - 5}l10 10M{x + 5} {y - 5}l-10 10" stroke="{c["on"]}" stroke-width="2.6" stroke-linecap="round"/>')
    return f'<circle cx="{x}" cy="{y}" r="14" fill="{color}"/>{mark}'


def mark(x, y, c):
    """The logo mark at 0.45 scale."""
    return (f'<g transform="translate({x} {y}) scale(.42)" fill="none">'
            f'<path d="M12 52L28 36" stroke="{c["rail"]}" stroke-width="5" stroke-linecap="round"/>'
            f'<path d="M28 36L40 24" stroke="{c["mid"]}" stroke-width="5" stroke-linecap="round"/>'
            f'<circle cx="12" cy="52" r="6" fill="{c["rail"]}"/><circle cx="28" cy="36" r="6" fill="{c["mid"]}"/>'
            f'<circle cx="46" cy="18" r="14" fill="{c["good"]}"/>'
            f'<path d="M39.5 18.5L44.2 23.2L52.8 13.8" stroke="{c["on"]}" stroke-width="3.8" stroke-linecap="round" stroke-linejoin="round"/></g>')


def code_box(x, y, w, h, c):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="{c["code"]}" stroke="{c["border"]}"/>'


def left(c):
    x = 0
    parts = [card(x, c["good"], c),
             text(x + 28, 42, "WHAT CI SEES", c, size=12, color="dim", weight=600),
             badge(x + 42, 86, True, c),
             text(x + 68, 93, "All 3 tests passed", c, size=22, weight=650),
             text(x + 28, 128, "tinyslug 1.0.0 → 2.0.0", c, size=15, color="dim"),
             code_box(x + 28, 150, 424, 156, c),
             text(x + 46, 180, "$ python -m unittest", c, size=14, color="dim", font=MONO),
             text(x + 46, 206, "...", c, size=14, font=MONO),
             text(x + 46, 230, "-" * 34, c, size=14, color="dim", font=MONO),
             text(x + 46, 254, "Ran 3 tests in 0.000s", c, size=14, font=MONO),
             text(x + 46, 286, "OK", c, size=14, color="good", weight=700, font=MONO),
             text(x + 28, 350, "Green check. The upgrade looks safe to merge.", c, size=15, color="dim")]
    return "".join(parts)


def right(c):
    x = 520
    parts = [card(x, c["bad"], c),
             mark(x + 444, 22, c),
             text(x + 28, 42, "WHAT UPGRADE-ANYTHING SEES", c, size=12, color="dim", weight=600),
             badge(x + 42, 86, False, c),
             text(x + 68, 93, "Behavior changed", c, size=22, weight=650),
             text(x + 28, 128, "3 recorded calls now return something else", c, size=15, color="dim"),
             code_box(x + 28, 150, 424, 156, c),
             text(x + 46, 178, 'post_url("Café Crème Brûlée")', c, size=14, font=MONO),
             text(x + 46, 201, "- /2026/cafe-creme-brulee/", c, size=14, color="dim", font=MONO),
             text(x + 46, 223, "+ /2026/caf-cr-me-br-l-e/", c, size=14, color="bad", weight=700, font=MONO),
             text(x + 46, 251, 'tag_url("Résumé tips")', c, size=14, font=MONO),
             text(x + 46, 274, "- /tags/resume-tips/", c, size=14, color="dim", font=MONO),
             text(x + 46, 296, "+ /tags/r-sum-tips/", c, size=14, color="bad", weight=700, font=MONO),
             text(x + 28, 350, "Every accented URL breaks. Stopped before merging.", c, size=15, color="dim")]
    return "".join(parts)


for theme, colors in THEMES.items():
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" '
           f'aria-label="After upgrading tinyslug to 2.0, CI shows all 3 tests passing, while upgrade-anything shows that post_url and tag_url now return different URLs">'
           f'{left(colors)}{right(colors)}</svg>\n')
    (OUT / f"hero-{theme}.svg").write_text(svg, encoding="utf-8", newline="\n")
    print("wrote", f"hero-{theme}.svg")
