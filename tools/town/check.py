#!/usr/bin/env python3
"""Looks whether GAGA would open its door to a card, or take a slip (docs/town/门牌格式.md). Nothing but Python itself is needed.

    python3 tools/town/check.py FILE.json      a file; a link; or "-": what comes in at the standard input
    python3 tools/town/check.py --link FILE    writes the link for it
    python3 tools/town/check.py --open LINK    writes what is in a link

It ends with 0 if the door would open. The rules are those of crates/core/src/town/card.rs, and a test holds both to the same examples.
"""
import base64, json, math, pathlib, re, sys

WORDS = json.loads((pathlib.Path(__file__).resolve().parents[2] / "docs/town/words.json").read_text("utf-8"))
PAGE, MARK, LETTERS = WORDS["page"], "v1.", WORDS["letters"]
MOST_BYTES, MOST_DEEP, MOST_ITEMS, MOST_LINK = 512, 3, 32, 2048


class Shut(Exception):
    """Why the door stays shut."""


def once(pairs):
    names = [k for k, _ in pairs]
    for k in names:
        if names.count(k) > 1:
            raise Shut(f"`{k}` 写了两遍")
    return dict(pairs)


def never(what):
    raise Shut(f"`{what}` 不是数")


def size(j, deep=1):
    """How many values there are in it; and it is not too deep."""
    if isinstance(j, float) and not math.isfinite(j):
        raise Shut("有个数大得没边")
    if not isinstance(j, (dict, list)):
        return 1
    if deep > MOST_DEEP:
        raise Shut(f"一层套一层，最多 {MOST_DEEP} 层")
    return 1 + sum(size(q, deep + 1) for q in (j.values() if isinstance(j, dict) else j))


def need(j, name, where=""):
    if name not in j:
        raise Shut(f"少了 `{where}{name}`")
    return j[name]


def word(w, where):
    if not isinstance(w, str):
        raise Shut(f"`{where}` 要写一个词")
    if not re.fullmatch(r"[a-z0-9_]{1,16}", w):
        raise Shut(f"`{where}` 只能用小写字母、数字和下划线，1 到 16 个")
    return w


def words(j, name, most):
    if name in j:
        if not isinstance(j[name], list) or len(j[name]) > most:
            raise Shut(f"`{name}` 要写成一串词，最多 {most} 个")
        [word(w, name) for w in j[name]]


def number(n, where, most=9999):
    if isinstance(n, bool) or not isinstance(n, (int, float)) or n != int(n) or not 0 <= n <= most:
        raise Shut(f"`{where}` 要写 0 到 {most} 的整数")


def code(t, where, long):
    if not isinstance(t, str) or len(t) != long or any(c not in LETTERS for c in t):
        raise Shut(f"`{where}` 要写 {long} 位，只用 {LETTERS}")


def pet(j, where=""):
    if not isinstance(j, dict):
        raise Shut(f"`{where.rstrip('.')}` 要写在花括号里")
    word(need(j, "species", where), where + "species")
    n = need(j, "name", where)
    if not isinstance(n, list) or len(n) != 2:
        raise Shut(f"`{where}name` 要写两个号，像 [5,14]")
    [number(k, where + "name") for k in n]


def read(text):
    """The paper that this text is, or Shut."""
    if len(text.encode("utf-8", "surrogatepass")) > MOST_BYTES:
        raise Shut(f"太长了，最多 {MOST_BYTES} 字节")
    try:
        j = json.loads(text, object_pairs_hook=once, parse_constant=never)
    except (ValueError, RecursionError) as e:
        raise Shut(f"不是一段完整的 JSON（{getattr(e, 'msg', '套得太深')}）") from None
    try:
        json.dumps(j, ensure_ascii=False).encode()
    except UnicodeEncodeError:
        raise Shut("有半个字") from None
    if size(j) > MOST_ITEMS:
        raise Shut(f"东西太多了，最多 {MOST_ITEMS} 个值")
    if not isinstance(j, dict):
        raise Shut("整张要写在花括号里")
    v = need(j, "v")
    if isinstance(v, bool) or v != 1:
        raise Shut("`v` 现在只有 1")
    kind = need(j, "kind")
    if kind == "card":
        pet(j)
        look = j.get("look", {})
        if not isinstance(look, dict):
            raise Shut("`look` 要写在花括号里")
        for k in ("wear", "stage"):
            if k in look:
                word(look[k], "look." + k)
        if "temper" in j:
            word(j["temper"], "temper")
        words(j, "can", 8)
        code(need(j, "door"), "door", 6)
        if "visit" in j:
            code(j["visit"], "visit", 4)
    elif kind == "slip":
        code(need(j, "to"), "to", 6)
        code(need(j, "visit"), "visit", 4)
        pet(need(j, "host"), "host.")
        words(j, "did", 4)
        if "gift" in j:
            word(j["gift"], "gift")
        if "say" in j:
            number(j["say"], "say")
    else:
        raise Shut('`kind` 要写 "card" 或 "slip"')
    return j


def unfold(link):
    """The text in a link, or in what stands behind its "#"."""
    link = link.strip()
    if len(link) > MOST_LINK:
        raise Shut("链接太长了")
    tail = link.split("#", 1)[-1]
    if not tail.startswith(MARK):
        raise Shut(f"链接里 # 后面要从 {MARK} 开始")
    tail = tail[len(MARK):]
    if not re.fullmatch(r"[A-Za-z0-9_-]*", tail) or len(tail) % 4 == 1:
        raise Shut("链接断了，或者混进了别的字")
    raw = base64.urlsafe_b64decode(tail + "=" * (-len(tail) % 4))
    if base64.urlsafe_b64encode(raw).decode().rstrip("=") != tail:
        raise Shut("链接断了，或者混进了别的字")
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        raise Shut("链接断了，或者混进了别的字") from None


def fold(j):
    text = json.dumps(j, ensure_ascii=False, separators=(",", ":"))
    return PAGE + "#" + MARK + base64.urlsafe_b64encode(text.encode()).decode().rstrip("=")


def fetch(what):
    """A link stays one; a file is read; "-" is the standard input."""
    if what != "-" and ("#" + MARK in what or what.startswith(MARK)):
        return unfold(what)
    try:
        raw = sys.stdin.buffer.read() if what == "-" else pathlib.Path(what).read_bytes()
    except OSError:
        raise Shut("没有这个文件") from None
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        raise Shut("不是 UTF-8 的文字") from None
    return unfold(text) if "#" + MARK in text or text.startswith(MARK) else text


def name(n):
    """How it is called."""
    a, b = (int(k) for k in n)
    return WORDS["first"][a] + WORDS["second"][b] if a < len(WORDS["first"]) and b < len(WORDS["second"]) else WORDS["far"]


def main(args):
    how = args.pop(0) if args and args[0] in ("--link", "--open") else ""
    if len(args) != 1 or args[0] in ("-h", "--help"):
        print(__doc__.strip())
        return 2
    try:
        j = read(fetch(args[0]))
    except Shut as why:
        print(f"不开门：{why}", file=sys.stderr if how else sys.stdout)
        return 1
    if how == "--link":
        print(fold(j))
    elif how == "--open":
        print(json.dumps(j, ensure_ascii=False, separators=(",", ":")))
    elif j["kind"] == "card":
        known = j["species"] in WORDS["species"]
        print(f"能开门：{name(j['name'])}来了。" + ("" if known else "（没见过这种，坐纸箱来。）"))
    else:
        print(f"能收下：{name(j['host']['name'])}写来的回条。")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
