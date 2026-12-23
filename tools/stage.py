#!/usr/bin/env python3
"""Update one stage's status in docs/stages.md and log it in docs/worklog.md.

Usage: python3 tools/stage.py ID STATUS [note]
  STATUS is one of: todo, doing, done, blocked
Times are India Standard Time. Do not put the | character in a note.
"""
import datetime, pathlib, re, sys, zoneinfo

ROOT = pathlib.Path(__file__).resolve().parent.parent
STAGES = ROOT / "docs" / "stages.md"
WORKLOG = ROOT / "docs" / "worklog.md"
OK = {"todo", "doing", "done", "blocked"}

def main(argv):
    if len(argv) < 3 or argv[2] not in OK:
        sys.exit(__doc__)
    sid, status, note = argv[1], argv[2], " ".join(argv[3:])
    if "|" in note:
        sys.exit("note must not contain |")
    now = datetime.datetime.now(zoneinfo.ZoneInfo("Asia/Kolkata")).strftime("%Y-%m-%d %H:%M IST")
    text = STAGES.read_text()
    lines = text.split("\n")
    hit = [i for i, l in enumerate(lines) if l.startswith(f"| {sid} |")]
    if len(hit) != 1:
        sys.exit(f"stage {sid}: found {len(hit)} rows")
    cells = lines[hit[0]].split(" | ")
    cells[-1] = "todo |" if status == "todo" else f"{status} {now}" + (f" ({note})" if note else "") + " |"
    lines[hit[0]] = " | ".join(cells)
    text = "\n".join(lines)
    done = len(re.findall(r"^\| [A-Z]{1,2}\d\d \|.*\| done [^|]*\|$", text, re.M))
    total = len(re.findall(r"^\| [A-Z]{1,2}\d\d \|", text, re.M))
    text = re.sub(r"Total: \d+ stages in (\d+) groups\. Done: \d+\.", rf"Total: {total} stages in \1 groups. Done: {done}.", text, count=1)
    text = re.sub(r"Last updated: [^\n]+", f"Last updated: {now}", text, count=1)
    STAGES.write_text(text)
    w = WORKLOG.read_text()
    w = re.sub(r"Last updated: [^\n]+", f"Last updated: {now}", w, count=1).rstrip("\n")
    w += f"\n- {now[11:]} {sid} {status}" + (f": {note}" if note else "") + "\n"
    WORKLOG.write_text(w)
    print(f"{sid} -> {status}. Done: {done} of {total}")

main(sys.argv)
