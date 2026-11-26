#!/usr/bin/env python3
"""Make assets/xarantine-256.rgba, the apps' icon, from assets/xarantine.svg.

The Linux and Windows apps read that file (linux/src/icon.rs, windows/src/icon.rs) and
scale it down to each size they need. Run this again after changing the SVG:

    python3 scripts/icon_rgba.py

Needs Google Chrome (to draw the SVG) and Pillow. Chrome draws it at 512 x 512 on a
transparent background; Pillow scales that to 256 x 256 and writes the raw pixels:
256 * 256 * 4 bytes, RGBA, rows top to bottom, no header.
"""
import pathlib
import subprocess
import sys
import tempfile

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
SVG = ROOT / "assets" / "xarantine.svg"
OUT = ROOT / "assets" / "xarantine-256.rgba"
SIZE = 256

with tempfile.TemporaryDirectory() as tmp:
    shot = pathlib.Path(tmp) / "shot.png"
    # the window is taller than the drawing: headless Chrome's page is shorter than
    # the window it is given, and a 512 high window cuts the bottom off
    subprocess.run(
        ["google-chrome", "--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars",
         "--window-size=512,650", "--default-background-color=00000000",
         f"--screenshot={shot}", SVG.as_uri()],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    img = Image.open(shot).convert("RGBA").crop((0, 0, 512, 512))
    img = img.resize((SIZE, SIZE), Image.LANCZOS)
    OUT.write_bytes(img.tobytes())
print(f"{OUT}: {SIZE} x {SIZE} RGBA", file=sys.stderr)
