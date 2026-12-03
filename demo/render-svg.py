"""Render a captured demo transcript as an animated terminal SVG for the README.

Usage:
    CLICOLOR_FORCE=1 upgrade-anything demo > demo.ansi
    python3 demo/render-svg.py demo.ansi docs/assets/tests-pass.svg demo/tests-pass.txt

The transcript is captured with colors forced on, and the SVG keeps the colors the terminal
showed: commands are typed, output appears line by line, and the final frame stays on screen.
Nothing is added to the transcript except line wrapping. The optional third path receives the
transcript without colors.
"""

import html
import re
import sys

COLUMNS = 128
FONT_SIZE = 13
LINE_HEIGHT = 19
CHAR_WIDTH = 7.6  # approximate advance of common monospace fonts at FONT_SIZE
PADDING_X = 18
TOP = 46  # below the title bar
BOTTOM = 18

COLORS = {
    "background": "#0d1117",
    "bar": "#161b22",
    "text": "#c9d1d9",
    "dim": "#8b949e",
    "31": "#f85149",
    "32": "#3fb950",
    "33": "#d29922",
}

ANSI = re.compile(r"\x1b\[([0-9;]*)m")
PLAIN = (None, False, False)


def parse(line):
    """Split one line into its visible text and the (color, bold, dim) style of each character."""
    text, styles = [], []
    color, bold, dim = PLAIN
    position = 0
    for match in ANSI.finditer(line):
        chunk = line[position : match.start()]
        text.append(chunk)
        styles.extend([(color, bold, dim)] * len(chunk))
        for code in (match.group(1) or "0").split(";"):
            if code in ("", "0"):
                color, bold, dim = PLAIN
            elif code == "1":
                bold = True
            elif code == "2":
                dim = True
            elif code == "22":
                bold = dim = False
            elif code in ("31", "32", "33"):
                color = code
            elif code == "39":
                color = None
        position = match.end()
    chunk = line[position:]
    text.append(chunk)
    styles.extend([(color, bold, dim)] * len(chunk))
    return "".join(text), styles


def wrap(text, styles):
    """Split a long line into chunks; continuation chunks keep the line's indentation."""
    if len(text) <= COLUMNS:
        return [(text, styles)]
    indent = len(text) - len(text.lstrip()) + 4
    chunks, start = [], 0
    while len(text) - start > COLUMNS - (indent if chunks else 0):
        room = COLUMNS - (indent if chunks else 0)
        cut = text.rfind(" ", start, start + room)
        cut = cut if cut > start else start + room
        piece = (text[start:cut], styles[start:cut])
        if chunks:
            piece = (" " * indent + piece[0], [PLAIN] * indent + piece[1])
        chunks.append(piece)
        start = cut
        while start < len(text) and text[start] == " ":
            start += 1
    chunks.append((" " * indent + text[start:], [PLAIN] * indent + styles[start:]))
    return chunks


def styled(text, styles):
    """The chunk as SVG text, one tspan per run of characters in the same style."""
    parts, start = [], 0
    for index in range(1, len(text) + 1):
        if index < len(text) and styles[index] == styles[start]:
            continue
        color, bold, dim = styles[start]
        attributes = ""
        if color:
            attributes += f' fill="{COLORS[color]}"'
        elif dim:
            attributes += f' fill="{COLORS["dim"]}"'
        if bold:
            attributes += ' font-weight="700"'
        escaped = html.escape(text[start:index], quote=False)
        parts.append(f"<tspan{attributes}>{escaped}</tspan>" if attributes else escaped)
        start = index
    return "".join(parts)


def main():
    source, target = sys.argv[1:3]
    with open(source, encoding="utf-8") as stream:
        transcript = [parse(line.rstrip("\n")) for line in stream]
    while transcript and not transcript[0][0].strip():
        transcript.pop(0)
    if len(sys.argv) > 3:
        with open(sys.argv[3], "w", encoding="utf-8", newline="\n") as stream:
            stream.write("".join(text + "\n" for text, _ in transcript))

    rows = []  # (text, styles, is_command, delay)
    clock = 0.4
    previous = ""
    for text, styles in transcript:
        command = text.startswith("$ ")
        if command:
            clock += 0.9 if rows else 0.0
        elif rows and rows[-1][2]:
            clock += 0.5  # the command runs
        elif "running the tests" in previous:
            clock += 1.4  # the gate runs the upgraded tests and replays the calls
        elif "call drift" in text:
            clock += 0.45
        else:
            clock += 0.12
        for chunk, chunk_styles in wrap(text, styles):
            rows.append((chunk, chunk_styles, command, clock))
        if command:
            clock += 0.035 * len(text)  # typing time
        previous = text

    width = int(PADDING_X * 2 + COLUMNS * CHAR_WIDTH)
    height = TOP + LINE_HEIGHT * len(rows) + BOTTOM
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-label="Terminal recording: tests pass after a dependency upgrade, upgrade-anything reports the function calls whose results changed">',
        "<style>",
        "text{white-space:pre}",
        ".row{opacity:0;animation:show 0.01s linear forwards}",
        "@keyframes show{to{opacity:1}}",
        ".curtain{animation-fill-mode:forwards}",
        "KEYFRAMES",
        "@media (prefers-reduced-motion: reduce){.row{animation:none;opacity:1}.curtain{display:none}}",
        "</style>",
        f'<rect width="{width}" height="{height}" rx="8" fill="{COLORS["background"]}"/>',
        f'<rect width="{width}" height="30" rx="8" fill="{COLORS["bar"]}"/>',
        f'<rect y="22" width="{width}" height="8" fill="{COLORS["bar"]}"/>',
    ]
    for index, color in enumerate(("#ff5f56", "#ffbd2e", "#27c93f")):
        parts.append(f'<circle cx="{18 + index * 20}" cy="15" r="6" fill="{color}"/>')
    parts.append(
        f'<text x="{width / 2}" y="19" text-anchor="middle" font-family="ui-sans-serif,system-ui,sans-serif" font-size="12" fill="{COLORS["dim"]}">$ upgrade-anything demo</text>'
    )
    parts.append(
        f'<g font-family="ui-monospace,SFMono-Regular,Menlo,Consolas,\'Liberation Mono\',monospace" font-size="{FONT_SIZE}" fill="{COLORS["text"]}" xml:space="preserve">'
    )
    keyframes = []
    for index, (text, styles, command, delay) in enumerate(rows):
        y = TOP + LINE_HEIGHT * index
        parts.append(
            f'<g class="row" style="animation-delay:{delay:.2f}s"><text x="{PADDING_X}" y="{y}">{styled(text, styles)}</text>'
        )
        if command:
            span_width = CHAR_WIDTH * (len(text) + 1)
            typing = 0.035 * len(text)
            parts.append(
                f'<rect class="curtain" x="{PADDING_X + CHAR_WIDTH * 2:.1f}" y="{y - LINE_HEIGHT + 5}" width="{span_width:.1f}" height="{LINE_HEIGHT}" fill="{COLORS["background"]}" style="animation-name:type{index};animation-duration:{typing:.2f}s;animation-delay:{delay:.2f}s;animation-timing-function:steps({max(len(text) - 2, 1)})"/>'
            )
            # A literal distance per line: some renderers ignore custom properties in keyframes.
            keyframes.append(f"@keyframes type{index}{{to{{transform:translateX({span_width:.1f}px)}}}}")
        parts.append("</g>")
    parts.append("</g></svg>")
    parts[parts.index("KEYFRAMES")] = "\n".join(keyframes)
    with open(target, "w", encoding="utf-8", newline="\n") as stream:
        stream.write("\n".join(parts) + "\n")
    print(f"{target}: {len(rows)} rows, {width}x{height}, {rows[-1][3]:.1f}s")


if __name__ == "__main__":
    main()
