#!/usr/bin/env python3
"""Open the page at several window widths and say whether the positions fit
and whether their columns stay put when a filter changes the rows.

    python3 scripts/check_fit.py http://localhost:7777/ [cdp.py]

Runs scripts/check_fit.js in a headless browser through cyber/scripts/cdp.py.
"""
import os
import re
import subprocess
import sys

URL = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:7777/"
CDP = sys.argv[2] if len(sys.argv) > 2 else os.path.expanduser("~/cyber/cyber/scripts/cdp.py")
HERE = os.path.dirname(os.path.abspath(__file__))
JS = open(os.path.join(HERE, "check_fit.js")).read()

WIDTHS = [1120, 1280, 1440, 1512, 1728, 1920, 2560]

bad = 0
for width in WIDTHS:
    out = subprocess.run(
        [sys.executable, CDP, URL, "--size", f"{width}x900", "--eval", JS],
        capture_output=True, text=True, timeout=120,
    ).stdout
    line = re.search(r"(?:ok  |FAIL) \d+px[^\"\\]*", out)
    print(line.group(0) if line else f"FAIL {width}px: no answer — {out[:200]}")
    bad += 0 if line and line.group(0).startswith("ok") else 1

print("\nall fit" if not bad else f"\n{bad} width(s) do not fit")
sys.exit(1 if bad else 0)
