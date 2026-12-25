#!/usr/bin/env python3
"""Show progress bars computed from docs/stages.md.

Usage: python3 tools/progress.py [GROUP ...]
  With no arguments: overall, first product version, then every group.
  With group codes (for example B or II): only those groups.
"""
import pathlib, re, sys

STAGES = pathlib.Path(__file__).resolve().parent.parent / "docs" / "stages.md"
FIRST_VERSION = list("ABCDEFGHIJKLM") + ["II"]  # D-010: group L needs II

def bar(done, total, width=24):
    filled = round(width * done / total) if total else 0
    return "[" + "#" * filled + "-" * (width - filled) + f"] {done}/{total} ({100 * done // total if total else 0}%)"

def main(argv):
    groups, title, order = {}, {}, []
    current = None
    for line in STAGES.read_text().split("\n"):
        m = re.match(r"^## ([A-Z]{1,2})\. (.+)", line)
        if m:
            current = m.group(1); title[current] = m.group(2); groups[current] = [0, 0]; order.append(current)
            continue
        m = re.match(r"^\| ([A-Z]{1,2})\d\d \|.*\| ([^|]*) \|$", line)
        if m and m.group(1) == current:
            groups[current][1] += 1
            if m.group(2).startswith("done"):
                groups[current][0] += 1
    def total(codes):
        return sum(groups[c][0] for c in codes), sum(groups[c][1] for c in codes)
    wanted = argv[1:] or None
    if wanted is None:
        print("All stages      ", bar(*total(order)))
        print("First version   ", bar(*total(FIRST_VERSION)), "(groups A to M and II)")
        print()
    for c in (wanted or order):
        if c not in groups:
            sys.exit(f"unknown group {c}")
        print(f"{c:>2}  {bar(*groups[c])}  {title[c]}")

main(sys.argv)
