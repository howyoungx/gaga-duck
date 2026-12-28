"""From a font to strokes: sharp corners again, bars and stems apart, few points. For make.py, which tells why."""
import math, sys
from multiprocessing import Pool
import numpy as np
from fontTools.ttLib import TTFont
from make import COARSE, FINE, ROUND, Pen, pack, tell

# A piece of an outline is [start, handle or None, end]. Outlines run so that the ink is on their right.


def bend(u, v):
    """The angle from one direction to another in degrees; to the left is more."""
    return math.degrees(math.atan2(u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]))


def leaves(s):
    return (s[2] if s[1] is None else s[1]) - s[0]


def arrives(s):
    return s[2] - (s[0] if s[1] is None else s[1])


def size(v):
    return math.hypot(v[0], v[1])


def unit(v):
    return v / max(size(v), 1e-9)


def pieces(points, on):
    """TrueType leaves out points halfway between two handles."""
    q, n = [], len(points)
    for i in range(n):
        a, b = points[i], points[(i + 1) % n]
        q.append((np.array(a, float), on[i] & 1))
        if not on[i] & 1 and not on[(i + 1) % n] & 1:
            q.append(((np.array(a, float) + b) / 2, 1))
    k = next(i for i, p in enumerate(q) if p[1])
    q, out, i = q[k:] + q[:k], [], 0
    while i < len(q):
        nxt = q[(i + 1) % len(q)]
        if nxt[1]:
            if size(nxt[0] - q[i][0]) > 0.01:
                out.append([q[i][0], None, nxt[0]])
            i += 1
        else:
            out.append([q[i][0], nxt[0], q[(i + 2) % len(q)][0]])
            i += 2
    return out


def sharpen(ring):
    """Takes the rounding off the corners: the handle of such a small curve is where the corner was."""
    n, turn = len(ring), [0.0] * len(ring)
    for i, s in enumerate(ring):
        if s[1] is None:
            continue
        t = bend(leaves(s), arrives(s))
        smooth = abs(bend(arrives(ring[i - 1]), leaves(s))) <= 14 and abs(bend(arrives(s), leaves(ring[(i + 1) % n]))) <= 14
        if abs(t) >= 14 and smooth and max(size(leaves(s)), size(arrives(s))) <= (ROUND + 1.5 if t < 0 else 7.5):
            turn[i] = t
    # Many small turns the same way are a real curve, like a full stop.
    soft = [-62 < t < 0 for t in turn]
    for i in range(n):
        if soft[i] and soft[(i + 1) % n] and soft[(i + 2) % n]:
            for k in range(3):
                turn[(i + k) % n] = 0.0
    out = []
    for i, s in enumerate(ring):
        out += [[s[0], None, s[1]], [s[1], None, s[2]]] if turn[i] else [s]
    return straight(out)


def straight(ring):
    """Joins straight pieces that go on the same way."""
    ring = [s for s in ring if size(s[2] - s[0]) > 0.5 or s[1] is not None]
    i = 0
    while i < len(ring) and len(ring) > 2:
        a, b = ring[i - 1], ring[i]
        if a[1] is None and b[1] is None and abs(bend(arrives(a), leaves(b))) < 2.5:
            u = b[2] - a[0]
            if abs(u[0] * leaves(a)[1] - u[1] * leaves(a)[0]) / max(size(u), 1e-6) < 2.0:
                ring[i - 1] = [a[0], None, b[2]]
                del ring[i]
                i = 0
                continue
        i += 1
    return ring


def walk(s, n):
    if s[1] is None:
        t = np.linspace(0, 1, max(2, int(size(s[2] - s[0]) / 12) + 1))[:, None]
        return s[0] * (1 - t) + s[2] * t
    t = np.linspace(0, 1, n)[:, None]
    return s[0] * (1 - t) ** 2 + 2 * s[1] * t * (1 - t) + s[2] * t * t


def polygon(ring):
    return np.concatenate([(np.array([s[0]]) if s[1] is None else walk(s, 8)[:-1]) for s in ring])


# ---- a rough picture, to see what is ink ----

K, SIDE = 0.32, 400


def dot(p):
    return (p[0] + 120) * K, (1000 - p[1]) * K


def ink(rings):
    w = np.zeros((SIDE, SIDE + 1), np.int32)
    for r in rings:
        p = polygon(r)
        x, y = dot(p.T)
        x2, y2 = np.roll(x, -1), np.roll(y, -1)
        lo, hi = np.minimum(y, y2), np.maximum(y, y2)
        a = np.clip(np.ceil(lo - 0.5), 0, SIDE).astype(int)
        n = np.clip(np.ceil(hi - 0.5), 0, SIDE).astype(int) - a
        k = np.repeat(np.arange(len(p)), n)
        rows = a[k] + np.arange(len(k)) - np.repeat(np.cumsum(n) - n, n)
        with np.errstate(divide="ignore", invalid="ignore"):
            xs = x[k] + (rows + 0.5 - y[k]) * (x2[k] - x[k]) / (y2[k] - y[k])
        np.add.at(w, (rows, np.clip(np.ceil(xs - 0.5).astype(int), 0, SIDE)), np.where(y2[k] > y[k], 1, -1))
    return np.cumsum(w, 1)[:, :SIDE] != 0


def hit(m, p):
    x, y = dot(p)
    return 0 <= x < SIDE and 0 <= y < SIDE and m[int(y), int(x)]


def area(ring):
    p = polygon(ring)
    q = np.roll(p, -1, 0)
    return float(np.sum(p[:, 0] * q[:, 1] - q[:, 0] * p[:, 1]) / 2)


# ---- strokes ----

def apart(rings):
    """Cuts where the edge of a bar goes on behind something that is joined to it; then stems that a bar had cut in two
    are put together again, and all other cut ends are pushed into the bar, where nobody sees them."""
    m = ink(rings)
    s, nxt, prv = [], [], []
    for r in rings:
        b, n = len(s), len(r)
        s += r
        nxt += [b + (i + 1) % n for i in range(n)]

    def link():
        prv[:] = [0] * len(s)
        for i, j in enumerate(nxt):
            prv[j] = i
    link()
    ends = set()
    while True:
        inner = [i for i in range(len(s)) if 18 < bend(arrives(s[prv[i]]), leaves(s[i])) < 175]
        best = None
        for a in inner:
            for b in inner:
                u = s[b][0] - s[a][0]
                far = size(u)
                if a == b or not 12 < far < 330:
                    continue
                t = max(abs(bend(arrives(s[prv[a]]), u)), abs(bend(u, leaves(s[b]))))
                if t > (3 if far > 60 else 5) or not all(hit(m, s[a][0] + u * k) for k in (0.12, 0.3, 0.5, 0.7, 0.88)):
                    continue
                cost = far * (1 + t * 0.2 + min(abs(u[0]), abs(u[1])) / far * 6)
                if best is None or cost < best[0]:
                    best = cost, a, b
        if best is None:
            break
        _, a, b = best
        pa, pb, i = prv[a], prv[b], len(s)
        s += [[s[a][0], None, s[b][0]], [s[b][0], None, s[a][0]]]
        nxt += [b, a]
        nxt[pa], nxt[pb] = i, i + 1
        ends.add(i + 1)
        link()
    while True:
        best = None
        for i in ends:
            for j in ends:
                if j <= i:
                    continue
                bad = False
                for p, q, d, e in ((s[i][0], s[j][2], s[prv[i]], s[nxt[j]]), (s[j][0], s[i][2], s[prv[j]], s[nxt[i]])):
                    v, d, e = q - p, unit(arrives(d)), unit(leaves(e))
                    bad |= size(v) > 330 or abs(bend(d, e)) > 11 or d @ v < -3 or abs(d[0] * v[1] - d[1] * v[0]) > 3 + 0.1 * size(v)
                p, q = (s[i][0] + s[i][2]) / 2, (s[j][0] + s[j][2]) / 2
                if bad or not all(hit(m, p + (q - p) * k) for k in (0.2, 0.5, 0.8)):
                    continue
                if best is None or size(q - p) < best[0]:
                    best = size(q - p), i, j
        if best is None:
            break
        _, i, j = best
        ni, nj = nxt[i], nxt[j]
        s[i], s[j] = [s[i][0], None, s[j][2]], [s[j][0], None, s[i][2]]
        nxt[i], nxt[j] = nj, ni
        ends -= {i, j}
        link()
    for i in sorted(ends):
        b, a = s[i][0], s[i][2]
        w = unit(a - b)
        into = np.array([w[1], -w[0]])
        d, e = unit(arrives(s[prv[i]])), -unit(leaves(s[nxt[i]]))
        if into @ d < 0:
            into = -into
        k = 0
        while k < 84 and all(hit(m, (a + b) / 2 + w * size(a - b) * q + into * (k + 4)) for q in (-0.35, 0, 0.35)):
            k += 4
        if k < 8:
            continue
        d, e = (v if v @ into >= 0.5 else into for v in (d, e))
        b2, a2 = b + d * (k / (d @ into)), a + e * (k / (e @ into))
        if (a2 - b2) @ (a - b) <= 0:
            a2 = b2 = (a2 + b2) / 2
        n, j = nxt[i], len(s)
        s[i] = [b, None, b2]
        s += [[b2, None, a2], [a2, None, a]]
        nxt[i] = j
        nxt += [j + 1, n]
        link()
    out, seen = [], set()
    for i in range(len(s)):
        r = []
        while i not in seen:
            seen.add(i)
            r.append(s[i])
            i = nxt[i]
        if len(r) > 1:
            out.append(straight(r))
    return out, m


def nest(rings):
    """Every ring followed by its holes."""
    solid = [[r] for r in rings if area(r) < 0]
    for h in (r for r in rings if area(r) >= 0):
        hole = ink([h])
        around = [g for g in solid if (ink(g[:1]) & hole).sum() >= 0.9 * hole.sum()]
        if around:
            min(around, key=lambda g: ink(g[:1]).sum()).append(h)
    return solid


def handles(pts, far):
    """The fewest handles of a smooth curve (points halfway between them are left out) that stay within `far`."""
    a, b = pts[0], pts[-1]
    u = b - a
    if size(u) > 0 and np.max(np.abs((pts - a) @ np.array([-u[1], u[0]]) / size(u))) <= far * 0.6:
        return []
    along = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(pts, axis=0).T))])
    r, t = np.arange(len(pts)), np.linspace(0, 1, 17)
    best = None
    for n in range(1, 7):
        at = along / along[-1] * n
        for _ in range(8):
            k = np.minimum(at.astype(int), n - 1)
            q = at - k
            m, rest = np.zeros((len(pts), n)), np.zeros((len(pts), 2))
            m[r, k] += 2 * q * (1 - q)
            for edge, w, side, end in ((0, (1 - q) ** 2, -1, a), (n - 1, q * q, 1, b)):
                f = k == edge
                rest[f] += w[f][:, None] * end
                f = ~f
                m[r[f], k[f]] += w[f] / 2
                m[r[f], k[f] + side] += w[f] / 2
            c = np.linalg.lstsq(m, pts - rest, rcond=None)[0]
            on = [a] + [(c[i] + c[i + 1]) / 2 for i in range(n - 1)] + [b]
            line = np.concatenate([(np.outer((1 - t) ** 2, on[i]) + np.outer(2 * t * (1 - t), c[i]) + np.outer(t * t, on[i + 1]))[i > 0:] for i in range(n)])
            where = np.concatenate([(i + t)[i > 0:] for i in range(n)])
            d = np.diff(line, axis=0)
            f = np.clip(np.einsum("nij,ij->ni", pts[:, None] - line[None, :-1], d) / (np.einsum("ij,ij->i", d, d) + 1e-12), 0, 1)
            off = np.linalg.norm(pts[:, None] - (line[None, :-1] + f[..., None] * d[None]), axis=2)
            j = off.argmin(1)
            at = np.maximum.accumulate(where[j] + f[r, j] * (where[j + 1] - where[j]))
            at[0], at[-1] = 0, n
        worst = off[r, j].max()
        if best is None or worst < best[0]:
            best = worst, c
        if worst <= far:
            break
    return list(best[1])


def retell(ring, far):
    """Few points: corners, ends of long straight pieces, and the handles of what is curved between them."""
    n = len(ring)
    line = [size(s[2] - s[0]) if s[1] is None else 0 for s in ring]
    cut = [line[i - 1] and line[i] or abs(bend(arrives(ring[i - 1]), leaves(ring[i]))) > 14
           or (not line[i - 1]) != (not line[i]) and max(line[i - 1], line[i]) > 72 for i in range(n)]
    if not any(cut):
        cut[0] = cut[n // 2] = True
    k, out, i = next(i for i in range(n) if cut[i]), [], 0
    while i < n:
        run = [ring[(k + i) % n]]
        i += 1
        while i < n and not cut[(k + i) % n]:
            run.append(ring[(k + i) % n])
            i += 1
        out.append((*run[0][0], 1))
        if len(run) > 1 or run[0][1] is not None:
            out += [(*c, 0) for c in handles(np.concatenate([walk(s, 12)[j > 0:] for j, s in enumerate(run)]), far)]
    return out


def tidy(ring, grid):
    """Onto the grid; without points that no longer do anything. Begins behind the end of a stroke."""
    p = [(round(x / grid), round(y / grid), on) for x, y, on in ring]
    p = [q for i, q in enumerate(p) if q[:2] != p[i - 1][:2]]
    i = 0
    while i < len(p) and len(p) > 3:
        a, b, c = p[i - 1], p[i], p[(i + 1) % len(p)]
        if a[2] and b[2] and c[2] and (b[0] - a[0]) * (c[1] - b[1]) == (b[1] - a[1]) * (c[0] - b[0]):
            del p[i]
            i = 0
        else:
            i += 1

    def cost(i):
        a, b = p[i - 1], p[i]
        if not b[2]:
            return 999
        # The last piece need not be told: it goes back to where the ring began. Best if that is the end of a stroke.
        w = 99 if not a[2] else 0 if (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2 <= (125 / grid) ** 2 else 50
        return w - 4 * (a[0] != b[0] and a[1] != b[1]) + (b[0] + b[1]) * 0.001
    i = min(range(len(p)), key=cost)
    return p[i:] + p[:i]


def letter(rings, grid):
    """Pieces to points on the grid; and how much of the letter got lost on the way (dots of the rough picture)."""
    rings = [sharpen(r) for r in rings if len(r) > 1]
    parts, was = apart([list(r) for r in rings])
    groups, now = nest(parts), np.zeros((SIDE, SIDE), bool)
    for g in groups:
        now |= ink(g)
    # A hair's breadth along the edges does not count.
    d = now ^ was
    lost = int((d & np.roll(d, 1, 0) & np.roll(d, 1, 1) & np.roll(d, -1, 0) & np.roll(d, -1, 1)).sum())
    if lost > 12:
        groups = nest(rings)
    out = []
    for g in groups:
        g = [tidy(retell(r, max(grid, 4.0)), grid) for r in g]
        if len(g[0]) > 2:
            out += [r for r in g if len(r) > 2]
    return out, lost


def grid_of(c):
    return COARSE if ord(c) >= 0x3400 and not 0xFF00 <= ord(c) else FINE


CLOSE, OPEN = "，。！？、；：”’）》〉」』】〕", "“‘（《〈「『【〔"
FONT = None


def load(path):
    global FONT
    f = TTFont(path, lazy=True)
    FONT = f, f.getBestCmap(), f["glyf"], f["hmtx"]


def one(c):
    f, cmap, glyf, hmtx = FONT
    if ord(c) not in cmap:
        return c, None, None, 0
    g, grid = glyf[cmap[ord(c)]], grid_of(c)
    adv = round(hmtx[cmap[ord(c)]][0] / grid)
    if g.numberOfContours == 0:
        return c, adv, [], 0
    at, ends, on = g.getCoordinates(glyf)
    rings = [pieces(at[a:b], on[a:b]) for a, b in zip([0] + [e + 1 for e in ends], [e + 1 for e in ends])]
    rings, lost = letter(rings, grid)
    if grid == COARSE:
        assert adv == round(1000 / grid), c
        return c, None, rings, lost
    if c in CLOSE + OPEN:
        # These stand in one half of a square; the empty half is too much air between short words.
        x = [p[0] for r in rings for p in r]
        left, right = ((70, 230) if c in CLOSE else (230, 70))
        rings = [[(px - min(x) + round(left / grid), py, on) for px, py, on in r] for r in rings]
        adv = max(x) - min(x) + round((left + right) / grid)
    return c, adv, rings, lost


def letters(path, need, signs, common, kb):
    """All that must be there, then as much of the rest as goes into the file."""
    order = list(dict.fromkeys([*need, *signs, *common]))
    must, got, trial = set(need) | set(signs), [], Pen()
    with Pool(4, load, (path,)) as p:
        for c, adv, rings, lost in p.imap(one, order, chunksize=8):
            if rings is None:
                if c in need:
                    sys.exit(f"The font has no {c} ({need[c]})")
                print("not in the font:", c)
                continue
            if lost > 12:
                print(f"{c} is kept in one piece ({lost})")
            tell(trial, rings)
            if c not in must and len(trial.out) > kb * 1024:
                break
            got.append((c, adv, rings))
        p.terminate()
    while len(pack(sorted(got))) > kb * 1024:
        del got[-15:]
    return sorted(got)
