"""Rebuilds assets/fonts/Phosphor*.ttf with only the icons downrust uses.

Needs fontTools (pip install fonttools). Add a name to REGULAR/FILL, run, then add its
constant to src/ui/icons.rs (the codepoint is printed).
"""

import re
import sys
import tempfile
import urllib.request
from pathlib import Path

from fontTools import subset

VERSION = "2.1.1"
REGULAR = ["star", "gear-six", "arrow-clockwise", "pause", "play", "x", "folder-open", "check", "trash"]
FILL = ["star"]
OUT = Path(__file__).resolve().parent.parent / "assets" / "fonts"


def fetch(path: str) -> bytes:
    url = f"https://cdn.jsdelivr.net/npm/@phosphor-icons/web@{VERSION}/src/{path}"
    with urllib.request.urlopen(url) as r:
        return r.read()


def build(style: str, font: str, names: list[str]) -> None:
    css = fetch(f"{style}/style.css").decode()
    codes = {}
    for n in names:
        m = re.search(rf"\.ph-{re.escape(n)}:before\s*\{{\s*content:\s*\"\\([0-9a-f]+)\"", css)
        if not m:
            sys.exit(f"unknown icon: {n}")
        codes[n] = int(m.group(1), 16)
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / font
        src.write_bytes(fetch(f"{style}/{font}"))
        out = OUT / font
        subset.main([str(src), f"--unicodes={','.join(f'U+{c:04X}' for c in codes.values())}", f"--output-file={out}", "--no-hinting", "--layout-features=", "--name-IDs=*"])
    for n, c in codes.items():
        print(f"{style:8} {n:18} \\u{{{c:04x}}}")
    print(f"{out.name}: {out.stat().st_size} bytes")


build("regular", "Phosphor.ttf", REGULAR)
build("fill", "Phosphor-Fill.ttf", FILL)
