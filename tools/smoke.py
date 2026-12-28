#!/usr/bin/env python3
"""Everything GAGA can do, as pages of strips: one row per act. Look at them after every change.

    cargo build --profile quick -p studio && tools/smoke.py [NAME...]      ->  shots/smoke-1.png, shots/smoke-2.png, ...

A row is a film from left to right. An act that is missing, or that dies, is named on the screen and gives exit code 1.
"""
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COLS, CELL, ROWS = 10, 250, 7
# The one built last.
STUDIO = max((f"{HERE}/target/{kind}/studio" for kind in ("quick", "release")), key=lambda p: os.path.getmtime(p) if os.path.exists(p) else 0)

# name on the page: what the studio is asked for (seconds between two pictures = secs / COLS)
ACTS = {
    "idle": "idle secs=8",
    "cheek": "idle secs=1.6 drag=0.1:0.5,1.08>0.5:1.0,1.1>0.7:1.05,1.1",
    "belly": "idle secs=1.6 drag=0.1:0.05,0.55>0.4:0.3,0.45>0.6:0.3,0.45",
    "wing": "idle secs=2 tap=0.1:0.68,0.62",
    "beak": "idle secs=2 tap=0.1:0.0,1.12",
    "foot": "idle secs=1.6 drag=0.1:0.25,0.12>0.4:0.4,0.05>0.6:0.4,0.05",
    "rub": "idle secs=3 drag=0.1:-0.3,1.5>0.4:0.3,1.5>0.7:-0.3,1.5>1.0:0.3,1.5>1.3:-0.3,1.5>1.6:0.3,1.5>1.9:-0.3,1.5",
    "carry": "idle secs=3 drag=0.1:0.5,1.08>0.6:1.4,1.6>1.0:0.2,1.8>1.5:-0.6,1.6",
    "walk": "walk with=2,0 secs=5",
    "edge": "edge secs=6",
    "feed": "feed with=0 secs=8",
    "feed 4": "feed with=4 secs=8",
    "rope": "rope secs=14 tap=5:0,0.8 tap=6:0,0.8 tap=7:0,0.8 tap=8:0,0.8",
    "catch": "catch secs=14",
    "sleep": "sleep secs=20",
    "asleep": "sleep with=asleep secs=8 hour=23",
    "gloom": "gloom secs=10 mood=0",
    "sit": "sit secs=12 mood=20",
    "leave": "leave secs=16 mood=0",
    "away": "away secs=8",
    "back": "back secs=14 mood=50",
    "madeup": "madeup secs=6",
    "egg": "egg secs=10 tap=2:0,0.6 tap=4:0,0.6 tap=6:0,0.6",
    "hello": "hello secs=5",
    "bye": "bye secs=3",
    "peek": "peek date=12-31 secs=6.2",
    "midnight": "midnight date=1-1 hour=0 secs=8",
}


def films():
    """The gestures and the bigger things it does by itself have names of their own."""
    lists = {"gesture": (("ALL",), 3), "big": (("BAG", "RARE"), 18)}
    for kind, (tables, secs) in lists.items():
        acts = f"{HERE}/crates/core/src/acts/{kind}"
        src = open(f"{acts}.rs" if os.path.exists(f"{acts}.rs") else f"{acts}/mod.rs", encoding="utf-8").read()
        for table in tables:
            i = src.index(f"pub const {table}:")
            names = src[src.index("[", src.index("=", i)) : src.index("];", i)].split('"')[1::2]
            assert names, f"nothing in {kind}'s {table}"
            for n in names:
                ACTS[f"{kind} {n}"] = f"{kind} with={n} secs={secs}"


def draw(job):
    name, words = job
    out = f"{HERE}/shots/smoke/{name.replace(' ', '-')}.png"
    words = words.split()
    secs = float(next(w for w in words if w.startswith("secs="))[5:])
    cmd = [STUDIO, "act", *words, f"every={secs / COLS}", f"cols={COLS}", f"cell={CELL}", "size=0", f"out={out}"]
    if os.path.exists(out):
        os.remove(out)
    r = subprocess.run(cmd, cwd=HERE, capture_output=True, text=True, timeout=300)
    ok = r.returncode == 0 and os.path.exists(out)
    return name, out if ok else None, (r.stdout + r.stderr)[-400:]


def main():
    films()
    want = sys.argv[1:]
    jobs = [(n, w) for n, w in ACTS.items() if not want or any(n == x or n.split()[0] == x for x in want)]
    os.makedirs(f"{HERE}/shots/smoke", exist_ok=True)
    with ThreadPoolExecutor(6) as pool:
        done = list(pool.map(draw, jobs))
    bad = [(n, log) for n, out, log in done if not out]
    good = [(n, out) for n, out, _ in done if out]
    w = COLS * CELL
    for page in range(0, len(good), ROWS):
        rows = good[page : page + ROWS]
        sheet = Image.new("RGB", (w, len(rows) * CELL), (226, 232, 238))
        pen = ImageDraw.Draw(sheet)
        for i, (n, out) in enumerate(rows):
            sheet.paste(Image.open(out).crop((0, 0, w, CELL)), (0, i * CELL))
            pen.rectangle((0, i * CELL, 8 + 7 * len(n), i * CELL + 14), fill=(40, 44, 52))
            pen.text((4, i * CELL + 1), n, fill=(255, 255, 255))
        path = f"{HERE}/shots/smoke-{page // ROWS + 1}.png"
        sheet.resize((w * 3 // 4, len(rows) * CELL * 3 // 4), Image.LANCZOS).save(path)
        print(path, " ".join(n for n, _ in rows))
    for n, log in bad:
        print("MISSING OR DEAD:", n, "|", log.strip().replace("\n", " / "))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
