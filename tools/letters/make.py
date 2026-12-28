#!/usr/bin/env python3
"""Packs the letters GAGA speaks with into crates/core/assets/letters.bin.

From nothing (Linux, about three minutes; all but the last line only once):

    curl -L -o rhr-cn.7z https://github.com/CyanoHao/Resource-Han-Rounded/releases/download/v0.990/RHR-CN-0.990.7z
    7z e rhr-cn.7z -o/tmp/letters -r ResourceHanRoundedCN-Medium.ttf
    python3 -m venv /tmp/letters/venv && /tmp/letters/venv/bin/pip install fonttools numpy
    /tmp/letters/venv/bin/python -I tools/letters/make.py /tmp/letters/ResourceHanRoundedCN-Medium.ttf

Run it again whenever new words need new letters; a test of the core and `make.py --check` tell when.

    --kb 160            how big the file may get
    --also FILE.rs ...  letters of words that are not in crates/core/src yet
    --check             only looks whether the file holds every letter our words need (any python3 will do)

Letters come in this order until the file is full: everything that stands in a string of crates/core/src (a letter the
font does not have is an error), the signs below, then common.txt, which begins with what a duck talks about and goes on
with the characters people use most.

How a letter gets small. The font has rounded corners, but every one of them follows the same rule, so the corners are
made sharp again here and rounded by the program (text/fit.rs). Then the outline is taken apart into the strokes it was
once drawn with: a bar and a stem that cross are two plain boxes, not one ring with twelve corners. That also lets the
program move every stroke onto whole pixels. Curves are told again with as few points as will do, places are rounded to
a grid, and what is left goes through a range coder that learns as it goes (the same model as in text/letters.rs).
"""
import argparse, math, pathlib, re, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "crates/core/assets/letters.bin"
SIGNS = ("".join(map(chr, range(0x20, 0x7F))) +
         "，。！？、；：“”‘’（）《》〈〉「」『』【】〔〕—…～·￥％＋－×÷＝±°℃→←↑↓●○◎◆◇■□▲△▼▽☆✓♡♫♪♥★")
# The grid places are rounded to, in thousandths of the letter's size: fine for signs, which are also shown big.
FINE, COARSE = 2, 6
ROUND = 60.0  # how far the font's corners are rounded


# ---- which letters ----

def strings(src):
    """All characters inside the string literals of a piece of Rust."""
    out, i, n = set(), 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            i = src.find("\n", i)
            if i < 0:
                break
        elif src.startswith("/*", i):
            i = src.find("*/", i) + 2
        elif (m := re.compile(r'b?r(#*)"').match(src, i)) and not (i and (src[i - 1].isalnum() or src[i - 1] == "_")):
            end = src.index('"' + m[1], m.end())
            out |= set(src[m.end():end])
            i = end + 1 + len(m[1])
        elif c == '"':
            j = i + 1
            while src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            words = re.sub(r"\\u\{([0-9a-fA-F_]+)\}", lambda m: chr(int(m[1].replace("_", ""), 16)), src[i + 1:j])
            out |= set(re.sub(r"\\(.)", "", words, flags=re.S))
            i = j + 1
        elif m := re.compile(r"b?'(\\u\{[0-9a-fA-F]+\}|\\.[^']*|[^'\\])'").match(src, i):
            if len(m[1]) == 1:
                out.add(m[1])
            i = m.end()
        else:
            i += 1
    return {c for c in out if c.isprintable()}


def needed(also=()):
    """Every letter that our own words use, and the file that uses it."""
    out = {}
    for f in [*sorted((ROOT / "crates/core/src").rglob("*.rs")), *map(pathlib.Path, also)]:
        # Tests talk about letters that are missing on purpose.
        for c in strings(f.read_text(encoding="utf8").split("#[cfg(test)]")[0]):
            out.setdefault(c, f.name)
    return out


def common():
    return "".join((HERE / "common.txt").read_text(encoding="utf8").split())


# ---- the model: how a letter is told. text/letters.rs reads it back with the same steps ----

class Pen:
    """A binary range coder with odds that learn. Writes when it is given no bytes, else reads."""

    def __init__(self, data=None):
        self.odds, self.seen = {}, {}
        self.range = 0xFFFFFFFF
        self.data = data
        if data is None:
            self.low, self.out, self.cache, self.wait = 0, bytearray(), None, 0
        else:
            self.code, self.at = int.from_bytes(data[:4], "big"), 4

    def shift(self):
        if self.low < 0xFF000000 or self.low > 0xFFFFFFFF:
            carry = self.low >> 32
            if self.cache is not None:
                self.out.append((self.cache + carry) & 255)
            self.out += bytes([(255 + carry) & 255]) * self.wait
            self.wait, self.cache = 0, (self.low >> 24) & 255
        else:
            self.wait += 1
        self.low = (self.low & 0x00FFFFFF) << 8

    def bit(self, k, b=0):
        p, n = self.odds.get(k, 32768), self.seen.get(k, 0)
        cut = (self.range >> 12) * max(p >> 4, 1)
        if self.data is not None:
            b = int(self.code < cut)
        if b:
            self.range = cut
        else:
            self.range -= cut
            if self.data is None:
                self.low += cut
            else:
                self.code -= cut
        # It learns fast at first, then calmly.
        self.odds[k] = p + (((65535 if b else 0) - p) * (40960 // (10 * n + 16)) >> 12)
        self.seen[k] = min(n + 1, 62)
        while self.range < 1 << 24:
            self.range <<= 8
            if self.data is None:
                self.shift()
            else:
                self.code = (self.code << 8 | (self.data[self.at] if self.at < len(self.data) else 0)) & 0xFFFFFFFF
                self.at += 1
        return b

    def tree(self, k, bits, v=0):
        m = 1
        for i in reversed(range(bits)):
            m = m * 2 + self.bit((k, m), v >> i & 1)
        return m - (1 << bits)

    def size(self, k, v=0):
        """A whole number from 1 up: how many digits it has, then the digits; the two highest are worth learning."""
        n = self.tree(("digits", k), 4, v.bit_length() - 1)
        a, m = 1, 1
        for i in reversed(range(n)):
            b = self.bit(("high", k[0], n, m) if n - i <= 2 else "low", v >> i & 1)
            a, m = a * 2 + b, m * 2 + b
        return a

    def end(self):
        for _ in range(5):
            self.shift()
        return bytes(self.out)


def sign(v):
    return (v > 0) - (v < 0)


def tell(pen, rings=None):
    """One letter. A ring is a list of (x, y, on): on the outline, or the handle of a curve."""
    out, last = [], (0, 0)
    for r in range(99):
        ring = rings[r] if rings and r < len(rings) else None
        way = pen.tree(("start", 0, r > 0), 2, 3 if ring is None else sign(ring[0][0] - last[0]) + 1)
        if way == 3:
            return out
        at = [last[0], last[1]]
        for a in (0, 1):
            if a:
                way = pen.tree(("start", 1, r > 0), 2, sign(ring[0][1] - last[1]) + 1 if ring else 0)
            if way != 1:
                at[a] += (way - 1) * pen.size((8 + a, r > 0), abs(ring[0][a] - last[a]) if ring else 0)
        last = tuple(at)
        got, steps, cap, was, length = [(at[0], at[1], 1)], [(0, 0)], 0, 0, 0
        while True:
            i = len(got)
            # Behind the end of a stroke its outline runs back beside the way it came.
            back = steps[2 * cap - i] if cap and 1 <= 2 * cap - i else None
            hint = (1 + (sign(-back[0]) + 1) * 3 + sign(-back[1]) + 1) if back else 0
            sym = 0
            if ring and i < len(ring):
                d = (ring[i][0] - at[0], ring[i][1] - at[1])
                sym = 1 + (sign(d[0]) + 1) * 3 + sign(d[1]) + 1 + (0 if ring[i][2] else 9)
            sym = pen.tree(("way", was, length, hint), 5, sym)
            if sym == 0:
                break
            on = sym <= 9
            ways = ((sym - 1) % 9 // 3 - 1, (sym - 1) % 3 - 1)
            kind = 3 if not on else 0 if ways[1] == 0 else 1 if ways[0] == 0 else 2
            step = [0, 0]
            for a in (0, 1):
                if ways[a] == 0:
                    continue
                want = abs(d[a]) if ring else 0
                size = None
                if back and sign(back[a]) == -ways[a]:
                    b = abs(back[a])
                    if pen.bit(("near", kind, min(b >> 3, 3)), int(-16 <= want - b < 16)):
                        size = b + pen.tree(("off", kind), 5, want - b + 16) - 16
                if size is None:
                    size = pen.size((a + 2 * max(kind - 1, 0), length if kind < 2 else 3 + (was > 9)), want)
                step[a] = ways[a] * size
            at = [at[0] + step[0], at[1] + step[1]]
            got.append((at[0], at[1], int(on)))
            steps.append(tuple(step))
            short = step[0] ** 2 + step[1] ** 2 <= 21 ** 2
            if on and short and i > 1 and got[i - 1][2]:
                cap = i
            was, length = sym, 1 if short else 2
        out.append(got)
    return out


def pack(letters):
    """letters: [(char, advance, rings)], sorted. Advances and places are whole numbers on the letter's grid."""
    pen, last = Pen(), 0
    head = len(letters).to_bytes(2, "little")
    for c, adv, rings in letters:
        pen.size((10, 0), ord(c) - last)
        last = ord(c)
        if not pen.bit("wide", int(adv is None)):
            pen.size((11, 0), adv)
        tell(pen, rings)
    return head + pen.end()


def unpack(data):
    pen, last, out = Pen(data[2:]), 0, []
    for _ in range(int.from_bytes(data[:2], "little")):
        last += pen.size((10, 0))
        adv = None if pen.bit("wide") else pen.size((11, 0))
        out.append((chr(last), adv, tell(pen)))
    return out


def check(also=()):
    if not OUT.exists():
        sys.exit(f"{OUT.relative_to(ROOT)} is not there yet")
    have = {c for c, _, _ in unpack(OUT.read_bytes())}
    gaps = {c: f for c, f in needed(also).items() if c not in have}
    if gaps:
        sys.exit("No letters for " + " ".join(f"{c} ({f})" for c, f in sorted(gaps.items())) + ": run tools/letters/make.py again")
    print(f"{len(have)} letters, none missing")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("font", nargs="?")
    ap.add_argument("--kb", type=float, default=160)
    ap.add_argument("--also", nargs="+", default=[])
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    if a.check:
        check(a.also)
    elif a.font:
        sys.path.insert(0, str(HERE))
        import outline
        want = needed(a.also)
        letters = outline.letters(a.font, want, SIGNS, common(), a.kb)
        data = pack(letters)
        assert unpack(data) == letters, "what was written cannot be read"
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_bytes(data)
        print(f"{len(letters)} letters, {len(data) / 1024:.1f} KB")
        check(a.also)
    else:
        ap.print_help()
