"""The second half of clips.sh: the scenes, and how they become clips. It fails at the end when anything in them is cut off at a side.
Needs ffmpeg, Pillow and numpy."""
import json, re, subprocess, sys, tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
# The one built last.
STUDIO = max(ROOT.glob('target/*/studio'), key=lambda p: p.stat().st_mtime, default=ROOT / 'target/quick/studio')
CLIPS, IMG = ROOT / 'site/clips', ROOT / 'site/img'
FPS = 30
FADE = 9        # frames in which the end runs into the beginning
LATER = 1.5     # seconds: so much later than asked for a clip may end, where it looks most like its beginning

# name: colour behind it (as in site/style.css), width, height, pixels below its feet, from and to which second (before 0 it
# stands still: for scenes that begin at once),
# and what the studio is told. Places are duck units from between its feet: right, up.
# (Left alone it shifts its feet after half a second: a finger comes before that.)
# After a touch the pointer goes in front of its face (point=): then it looks ahead at the end as at the beginning. A pointer
# that comes and goes without pressing is hover=, and lead= if it is not to be seen because it holds something.
def rubs(since, till, x, y, wide):
    """To and fro over one place, twice a second: what a hand with a sponge does."""
    n = round((till - since) * 4)
    return '>'.join(f'{since + i / 4:.2f}:{x + wide * (i % 2 * 2 - 1):.2f},{y + 0.03 * (i % 3 - 1):.2f}' for i in range(n + 1))


SCENES = {
    'cheek':   ('cbdfc0', 720, 640, 56, -0.3, 3.85, 'idle zoom=2.3 drag=0.35:0.52,1.08>0.95:1.0,1.02>1.35:1.12,1.06>1.55:1.1,1.04'),
    'lift':    ('bfe0de', 560, 1080, 120, -0.3, 4.95, 'idle zoom=1.8 drag=0.35:0.04,1.72>0.75:0.1,2.4>1.25:0.35,3.5>1.75:-0.35,3.6>2.25:0.3,3.5>2.65:0,3.3>3.15:0.04,2.68>3.25:0.04,2.63 point=3.45:0,1.3'),
    # (With this seed it does not say anything: its bubble would stick out above.)
    'beak':    ('f7cdbd', 560, 500, 46, -0.3, 4.95, 'idle seed=6 zoom=1.7 tap=0.35:0,1.15 drag=1.85:0,1.15>2.65:0.03,1.15 point=2.85:0,1.3'),
    'belly':   ('cbdff0', 560, 500, 46, -0.3, 3.45, 'idle zoom=1.7 drag=0.35:0.1,0.5>0.65:0.02,0.62>0.95:0.05,0.6 point=1.15:0,1.3'),
    'wing':    ('f0e2c4', 560, 500, 46, -0.3, 3.25, 'idle zoom=1.7 drag=0.35:0.72,0.5>0.65:0.98,0.62>0.85:1.0,0.64 point=1.05:0,1.3'),
    'foot':    ('bfe0de', 560, 500, 46, -0.3, 3.25, 'idle zoom=1.7 drag=0.35:0.27,0.08>0.65:0.52,0.02>0.85:0.55,0.02 point=1.05:0,1.3'),
    # (With this seed it says thank you in its own way.)
    'feed':    ('cbdfc0', 560, 500, 46, -0.3, 7.0, 'feed with=0 seed=9 zoom=1.5 lead=0:2.2,1.9>0.55:1.35,1.9>0.9:1.3,1.15>1.25:1.3,1.2>1.8:2.2,1.6 point=5.5:0,1.3'),
    # Whatever it puts on it does not want: a hat, headphones, horns, and off with them.
    'dress':   ('cbdfc0', 560, 500, 46, -0.3, 11.0, 'idle seed=9 zoom=1.25 do=0.3:109 do=3.0:114 do=6.0:116 do=9.0:108'),
    # It leans back with the rope in its beak, the chicks help at its tail; then it says that it has won, and that opens the beak.
    'tug':     ('cbdff0', 800, 560, 74, 5.0, 16.5, 'do with=tug,row born=1 zoom=1.35 drag=1.8:-0.95,0.2>2.5:-1.75,0.8>30:-1.9,0.85'),
    # Somebody pushes the cart and lets go; it says how steadily they hold it, and then it looks behind.
    'bike':    ('bfe0de', 1000, 560, 60, 3.6, 11.6, 'do with=bike,sits born=1 zoom=1.25 drag=5.2:1.0,1.3>5.8:0.6,1.3>6.6:-0.8,1.3>7.5:-1.5,1.3'),
    # It pounds with its bottom, somebody turns the dough; then it sticks, sinks in, comes out again, and has a red dot.
    'cake':    ('cbdfc0', 800, 640, 78, 12.6, 25.0, 'do with=cake,dot born=1 zoom=1.2 tap=4:0,0.3 move=4.3:0,0.3>4.5:1.6,0.6 tap=5.5:0,0.3 move=5.8:0,0.3>5.9:1.6,0.6 tap=7:0,0.3 move=7.3:0,0.3>7.4:1.6,0.6 tap=8.5:0,0.3 move=8.8:0,0.3>8.9:1.6,0.6 tap=10:0,0.3 move=10.3:0,0.3>10.4:1.6,0.6 drag=14.6:0,0.4>15.1:0.1,0.9>15.6:0.1,1.5>16:0.1,1.6'),
    # So high as somebody holds the baton, so long is it.
    'sing':    ('f7cdbd', 800, 640, 60, 3.0, 11.6, 'do with=sing,runs did=sing:1,1,1 born=1 zoom=1.2 lead=2.5:1.1,1.0>3:1.1,2.1>4:1.1,2.1>4.6:1.1,0.4>5.6:1.1,0.4>6.4:1.1,1.5>7:1.1,1.0>8:1.0,2.0>9:1.1,0.6>10:1.0,1.9>11:1.1,1.2>12:1,2.0'),
    # Whoever keeps the pointer on its face stares with it. It has two paper eyes for that, and sleeps behind them.
    'stare':   ('cbdfc0', 800, 560, 60, 3.5, 17.0, 'daily with=stare zoom=1.6 move=0.2:0,1.3>9.6:0.1,1.25>10:0.9,1.7>10.5:-0.9,1.2>11:0.9,1.8 tap=15:0.34,1.27'),
    # Hung up at the upper edge it is a lamp, and its curl is the string for that. Not a lamp that does as it is told.
    'lamp':    ('f0e2c4', 800, 560, 268, 1.0, 13.5, 'lamp zoom=1.4 spot=800,214 drag=2:0,-0.12>2.2:0,-0.4>2.4:0,-0.4 drag=4:0,-0.12>4.2:0,-0.4>4.4:0,-0.4 drag=6:0,-0.12>6.2:0,-0.4>6.4:0,-0.4 drag=9.5:0,-0.12>9.7:0,-0.4>9.9:0,-0.4'),
    # A stroke of the pump, and it is a foot that grows. Press that flat, and it comes up somewhere else.
    'pump':    ('cbdff0', 800, 560, 60, 1.0, 17.0, 'do with=pump,leak born=1 seed=3 zoom=1.35 tap=2.2:1.1,0.9 tap=3.9:0.45,0.1 tap=7:1.1,0.9 tap=7.4:1.1,0.9 tap=7.8:1.1,0.9 tap=8.2:1.1,0.9 tap=8.6:1.1,0.9 tap=9:1.1,0.9 tap=9.4:1.1,0.9 tap=9.8:1.1,0.9 tap=10.2:1.1,0.9 tap=13:0,0.6'),
    # Three bowls and nothing under any of them. One of its cheeks is rather round.
    'bowls':   ('f7cdbd', 800, 560, 74, 1.0, 17.5, 'do with=bowls,caught born=1 zoom=1.4 tap=3.5:-0.85,0 tap=5:0,1.0 tap=6.5:0.5,1.1 tap=13:0.85,0 tap=14.6:0.5,1.1'),
    # It is perfect until somebody presses.
    'photo':   ('f0e2c4', 800, 640, 74, 0.8, 17.5, 'do with=photo born=1 zoom=1.25 tap=2.2:1.1,0.02 tap=4.6:1.1,0.02 tap=11.3:1.1,0.02'),
    # Every press is right on time (crates/core/src/acts/rope/rules.rs), and the one at 4.457 shows off: so the rope turns gold.
    'rope':    ('f0e2c4', 800, 560, 92, 2.5, 7.0, 'rope touch zoom=1.257 tap=1.9:1.05,0.75 tap=2.727:1.05,0.75 tap=3.527:1.05,0.75 tap=4.327:1.05,0.75 tap=4.457:1.05,0.75 tap=5.127:1.05,0.75 tap=5.885:1.05,0.75 tap=6.633:1.05,0.75 tap=7.382:1.05,0.75 tap=8.13:1.05,0.75'),
    # Nobody holds the pointer: it plays by itself. The bubble gum, and the ribbon for ten in a row.
    'catch':   ('f7cdbd', 1000, 526, 60, 10.0, 17.6, 'catch with=itself seed=1 zoom=1.1'),
    # Out comes the stick, and it says that there will be ten. Down with it, and let go: two honest ones, and then with every lift a
    # bite is gone. The cross, and there was nothing.
    'gym':     ('cbdfc0', 800, 560, 52, -0.3, 7.5, 'do with=gym did=gym:3,120 seed=5 zoom=1.5 drag=1.9:0,0.8>2.05:0,0.7 drag=2.75:0,0.8>2.9:0,0.7 drag=3.6:0,0.85>3.75:0,0.72 drag=4.5:0,0.85>4.65:0,0.72 drag=5.4:0,0.85>5.55:0,0.72 tap=6.95:1.35,2.05 point=7.1:0,1.3'),
    # An umbrella, seen from its side of the book, is a bowl. Then somebody turns the pages too fast, up to the fish; and once more, and
    # that lets go of its beak.
    'read':    ('cbdff0', 800, 560, 52, 1.9, 11.3, 'do with=read,umbrella+smile did=read:1,3 seed=9 zoom=1.65 tap=2.2:0.42,0.2 tap=6.1:0.42,0.2 tap=6.3:0.42,0.2 tap=6.5:0.42,0.2 tap=6.7:0.42,0.2 tap=6.9:0.42,0.2 tap=8.6:0.42,0.2'),
    # Its eyes are shut, so nobody can see it. Found all the same, it is a thing that lies on the desktop, and says that it is no duck.
    'hide':    ('f7cdbd', 800, 560, 62, 1.0, 9.2, 'do with=hide,box born=1 seed=3 zoom=1.5 tap=3.2:0.2,1.0 tap=6.2:0.0,0.3 tap=7.2:0.0,0.3'),
    # Leave for its left foot, and that goes on the desk. Then it wants to be approved itself.
    'work':    ('f0e2c4', 800, 560, 52, 0.4, 9.3, 'do with=work,none+给左脚放假+face did=work:2,9,1 born=1 zoom=1.6 tap=2.6:0.1,0.62 tap=6.25:0.05,1.40'),
    # Foam at its cheeks makes a lion of it, foam at its chin an old man.
    'bath':    ('bfe0de', 800, 560, 52, 4.0, 14.0, f'do with=bath,tower+stays+sinks did=bath:3,5,0 born=1 seed=2 zoom=1.6 lead={rubs(4.7, 6.7, 0.66, 1.15, 0.18)} lead={rubs(9.3, 11.55, 0, 0.95, 0.3)}'),
    # The crayon dots two eyes and leaves the mouth to a finger; and the mouth speaks at once. "The one upstairs is bragging." While that
    # hangs there the finger raises one of its eyebrows. "That's enough." "One more."
    'paint':   ('cbdfc0', 800, 560, 46, 0.3, 13.2, 'do with=belly,hush born=1 seed=1 zoom=1.3 drag=2.6:-0.31,0.53>2.7:-0.23,0.46>2.8:-0.15,0.41>2.9:-0.08,0.38>3.0:0,0.37>3.1:0.08,0.38>3.2:0.15,0.42>3.3:0.23,0.47>3.4:0.31,0.55 drag=8.6:0.13,0.92>8.7:0.19,0.98>8.8:0.26,1.0>8.9:0.34,0.99>9.0:0.42,0.93'),
    # The hand goes, and its head goes with it.
    'stuck':   ('bfe0de', 560, 500, 46, -0.3, 2.7, 'daily with=stuck,pops seed=9 zoom=1.6 hover=-0.2:0.25,1.9>0.05:0.3,1.92>0.5:1.2,2.05>0.8:1.45,2.2 point=1.6:0,1.3'),
    # It says no and turns its back, and its tail wags. Then its feet have set off, and the chicks come with the rope. One jump.
    'balk':    ('f0e2c4', 800, 520, 48, -0.3, 8.0, 'balk with=peeks,rope zoom=1.35 tap=4.6:1.05,0.75 tap=5.1:1.94,2.26 point=5.3:0,1.3'),
    # Its right side is the edge of the screen. Three times the pointer comes too near.
    'edge':    ('cbdff0', 640, 580, 46, -0.3, 14.2, 'edge with=right at=0.928125,0.667 zoom=1.75 hover=2.4:-2.0,1.5>2.6:-2.0,1.5>3.1:0.0,1.2>4.1:0.0,1.2>4.6:-1.9,1.5>5.5:-1.9,1.5>6.0:0.0,1.2>8.0:0.0,1.2>8.5:-1.9,1.5>9.3:-1.9,1.5>9.8:0.0,1.2>10.8:0.0,1.2>11.4:-2.0,1.5 point=13.2:0,1.3'),
    'morning': ('fbd8b6', 440, 640, 56, -0.3, 3.6, 'gesture with=wingsup hour=7.5 zoom=1.72'),
    'noon':    ('cde5dd', 440, 640, 56, -0.3, 4.6, 'gesture with=toes hour=11 zoom=1.72'),
    # Nobody has cared for it for hours: it sits there, sighs, looks up at whoever is there, and down again.
    'low':     ('e8dcb4', 440, 640, 56, 2.1, 13.4, 'wilt mood=62 zoom=1.6'),
    # Its bundle, its letter, a last look, and into the reeds; what stays behind.
    'leave':   ('f1b797', 440, 640, 68, 4.4, 20.8, 'leave mood=0 hour=15 at=0.55,0.667 zoom=1.4'),
    'back':    ('cba9ba', 440, 640, 68, 9.3, 23.4, 'back mood=50 hour=17 zoom=1.5'),
    # The bed drops in; its cap, up into the bed, out of the slippers, and the quilt up to its chin. (On a screen that is hardly wider than the
    # picture, as on a telephone: there the bed stands right behind it, and all of it is in the picture from the first moment. The second
    # screen is there because beside the last one it is dark.)
    'night':   ('323f6e', 440, 640, 124, 0.7, 19.6, 'sleep hour=22.6 zoom=1 screen=444,640 beside=300,640 spot=222,516'),
    # What it does when nobody looks: from one quiet moment to the next that looks like it.
    'butterfly': ('f7cdbd', 480, 500, 46, 2.4, 11.4, 'big with=butterfly zoom=1.6'),
    'book':      ('f0e2c4', 480, 500, 46, 5.9, 17.6, 'big with=book zoom=1.75'),
    'cocoa':     ('cbdfc0', 480, 500, 46, 5.33, 15.0, 'big with=cocoa zoom=1.75'),
    'flower':    ('cbdff0', 480, 500, 46, -0.3, 15.9, 'big with=flower zoom=1.6'),
    'bubbles':   ('f7cdbd', 480, 500, 46, -0.3, 17.6, 'big with=bubbles zoom=1.1'),
    'snow':      ('f0e2c4', 480, 500, 46, -0.3, 17.8, 'big with=snow zoom=1.02'),
    # (The whole pool, down to its near edge.)
    'upend':     ('bfe0de', 480, 500, 60, -0.3, 6.6, 'big with=upend zoom=1.6'),
}
# What stands there until the clip plays, or instead of it, is its first picture; here it is that of a better moment (seconds).
POSTER = {'cheek': 1.4, 'lift': 1.1, 'beak': 3.9, 'belly': 0.9, 'wing': 0.8, 'foot': 0.8, 'feed': 1.93, 'gym': 5.95, 'read': 7.4, 'hide': 2.66, 'work': 8.75, 'bath': 9.25, 'paint': 11.85, 'stuck': 0.4, 'balk': 0.9, 'flower': 14.3, 'bubbles': 13.6, 'snow': 11.0, 'upend': 2.6, 'night': 19.5}
# So far beside its spot is the middle of the picture (duck units); or when it is where, for a camera that goes along.
ASIDE = {
    'bike': -0.9,
    'low': 0.03, 'edge': -0.68, 'flower': 0.15, 'upend': 0.07,
    'leave': [(8.0, 0.1), (11.4, 1.75), (13.0, 1.85), (15.4, 2.6), (17.8, 2.6), (19.8, -0.34)],
    'back': [(12.0, -2.7), (16.6, 0.0)],
    'night': [(8.0, 0.085), (10.0, 0.31)],
    'bubbles': [(7.4, -0.25), (9.4, -0.7), (10.2, -0.7), (12.2, -0.25)],
}


# Whatever a clip shows is all in the picture: nothing comes nearer to a side than so many pixels, or it is cut off there. Except where the
# scene itself goes out through that side: the edge of the screen, the hand with the food, the way to the reeds and back.
CLEAR = 4
OPEN = {'edge': ['right'], 'lamp': ['top'], 'feed': ['right'], 'leave': ['left', 'right'], 'back': ['left', 'right']}
CUT = []        # what is cut off in the clips made so far


def aside(name, t):
    at = ASIDE.get(name, 0.0)
    if isinstance(at, float):
        return at
    when, where = zip(*at)
    i = int(np.clip(np.searchsorted(when, t), 1, len(when) - 1))
    k = np.clip((t - when[i - 1]) / (when[i] - when[i - 1]), 0, 1)
    return where[i - 1] + (where[i] - where[i - 1]) * k * k * (3 - 2 * k)


def way(path):
    """T:X,Y>T:X,Y... as three rows: when, right, up."""
    return np.array([[float(v) for v in q.replace(':', ',').split(',')] for q in path.split('>')]).T


def film(args, cell, secs, colour, to):
    """Lets the studio play a scene; returns what it has to say about sounds."""
    told = []
    for a in args.split():
        kind, _, path = a.partition('=')
        if kind in ('hover', 'lead'):
            t, x, y = way(path)
            told += [f'point={i / 60:.3f}:{np.interp(i / 60, t, x):.3f},{np.interp(i / 60, t, y):.3f}' for i in range(round(t[0] * 60), round(t[-1] * 60) + 1)]
        else:
            told.append(a)
    out = subprocess.run([STUDIO, 'act', *told, f'secs={secs}', 'every=999', 'cols=1', f'cell={cell}', f'bg={colour}', f'frames={to}', f'out={to}/sheet.png'],
                         check=True, capture_output=True, text=True).stdout
    if 'no act called' in out:
        sys.exit(f'{args}: {out.strip()}')
    return [[float(t), s, *map(float, how)] for t, s, *how in re.findall(r'([\d.]+)s (\w+) pitch ([\d.]+) gain ([\d.]+) pull ([\d.]+)', out)]


def finger(args, t):
    """Where the finger is in this moment (duck units), how firmly it presses, and how much of it is to be seen."""
    for kind, path in re.findall(r'(drag|tap|hover)=(\S+)', args):
        p = way(path)
        a, b = p[0][0], p[0][-1] + (0.12 if kind == 'tap' else 0)
        if not a - 0.35 < t < b + 0.35:
            continue
        x, y = (np.interp(t, p[0], q) for q in p[1:])
        press = np.clip((t - a + 0.08) / 0.08, 0, 1) * np.clip((b + 0.08 - t) / 0.08, 0, 1) * (kind != 'hover')
        return x, y, press, np.clip((t - a + 0.35) / 0.2, 0, 1) * np.clip((b + 0.35 - t) / 0.2, 0, 1)


def dot(im, x, y, r, seen):
    """A soft round fingertip: dark with a light rim, so that it shows on the white duck as on any colour behind it."""
    n, k = int(r * 2.6), 4

    def disc(**how):
        m = Image.new('L', (2 * n * k,) * 2)
        ImageDraw.Draw(m).ellipse([(n - r) * k, (n - r) * k, (n + r) * k, (n + r) * k], **how)
        return m.resize((2 * n,) * 2, Image.LANCZOS)

    tip, rim = disc(fill=255), disc(outline=255, width=int(k * r * 0.16))
    at = (int(x) - n, int(y) - n)
    for colour, mask, much in [((70, 45, 25), tip.filter(ImageFilter.GaussianBlur(r * 0.35)), 0.25), ((70, 45, 25), tip, 0.3), ((255, 253, 248), rim, 0.95)]:
        im.paste(colour, at, mask.point(lambda v: int(v * seen * much)))


def sides(frames, colour):
    """How far everything stays away from each side of the picture where it comes nearest (pixels), and in which picture that is."""
    back, near = np.array([int(colour[i:i + 2], 16) for i in (0, 2, 4)], np.float32), {}
    for i, f in enumerate(frames):
        there = np.abs(f - back).max(axis=2) > 10
        if not there.any():
            continue
        across, up = np.flatnonzero(there.any(axis=0)), np.flatnonzero(there.any(axis=1))
        for side, n in zip(('left', 'right', 'top', 'foot'), (across[0], f.shape[1] - 1 - across[-1], up[0], f.shape[0] - 1 - up[-1])):
            near[side] = min(near.get(side, (n, i)), (n, i))
    return near


def clip(name):
    colour, w, h, foot, start, end, args = SCENES[name]
    unit = 100 * float(re.search(r'zoom=([\d.]+)', args)[1])
    # The studio's pictures are square, with its feet a sixth above the lower edge.
    moments = np.arange(round(start * FPS), round((end + LATER) * FPS)) / FPS
    left = [round(aside(name, t) * unit) for t in moments]
    cell = max(w + 2 * max(map(abs, left)), -(-(h - foot) * 6 // 5), foot * 6)
    cell += cell % 2
    floor = cell - cell // 6
    with tempfile.TemporaryDirectory() as tmp:
        cues = film(args, cell, end + LATER + 0.1, colour, tmp)
        frames = []
        for t, x0 in zip(moments, left):
            im = Image.open(f'{tmp}/{max(round(t * FPS), 0):05}.png').convert('RGB')
            if f := finger(args, t):
                x, y, press, seen = map(float, f)
                dot(im, cell / 2 + x * unit, floor - y * unit, unit * (0.2 - 0.05 * press), seen)
            x0 += (cell - w) // 2
            frames.append(np.asarray(im.crop((x0, floor + foot - h, x0 + w, floor + foot)), np.float32))
    # It may end where its last pictures are most like the first ones.
    small = [f[::8, ::8] for f in frames]
    n = min(range(round((end - start) * FPS), len(frames) + 1), key=lambda n: sum(((small[n - FADE + i] - small[i]) ** 2).mean() for i in range(FADE)))
    frames, end = frames[:n], start + n / FPS
    near = sides(frames, colour)
    CUT.extend(f'{name}: the {side} at {start + i / FPS:.2f} s' for side, (n, i) in near.items() if n < CLEAR and side not in OPEN.get(name, ()))
    # The last pictures melt into the first ones, which are left out at the beginning: no jump when it starts over.
    for i in range(FADE):
        k = (i + 1) / (FADE + 1)
        frames[i - FADE] = frames[i - FADE] * (1 - k) + frames[i] * k
    frames = [np.rint(f).astype(np.uint8) for f in frames[FADE:]]
    CLIPS.mkdir(parents=True, exist_ok=True)
    out = CLIPS / f'{name}.mp4'
    # The games never stand still and the little scenes are long: drawn a little more coarsely, they cost no more than the
    # others.
    crf = '28' if w >= 800 or len(frames) > 8 * FPS else '24'
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-r', str(FPS), '-i', '-',
                    '-vf', 'scale=out_color_matrix=bt709:out_range=tv,format=yuv420p', '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709',
                    '-c:v', 'libx264', '-preset', 'slow', '-tune', 'animation', '-crf', crf, '-threads', '4', '-movflags', '+faststart', out],
                   input=b''.join(f.tobytes() for f in frames), check=True)
    late = start + FADE / FPS
    still = round((POSTER.get(name, late) - late) * FPS)
    Image.fromarray(frames[still]).save(CLIPS / f'{name}.webp', quality=84, method=6)
    print(f'{name}: {len(frames) / FPS:.1f} s, {w}x{h}, {out.stat().st_size / 1024:.0f} KB; free at the', ', '.join(f'{side} {n}' for side, (n, _) in near.items()))
    return [[round(t - late, 2), *what] for t, *what in cues if late <= t < end]


def cut_out(args, zoom, cell, at, pad):
    """A still without a background: drawn on black and on white, the difference tells how solid it is."""
    seen = []
    with tempfile.TemporaryDirectory() as tmp:
        for colour in ('000000', 'ffffff'):
            film(f'{args} zoom={zoom}', cell, at + 0.1, colour, tmp)
            seen.append(np.asarray(Image.open(f'{tmp}/{round(at * FPS):05}.png').convert('RGB'), np.float32))
    alpha = 1 - (seen[1] - seen[0]).mean(axis=2) / 255
    colour = seen[0] / np.maximum(alpha, 1 / 255)[..., None]
    im = Image.fromarray(np.rint(np.clip(np.dstack([colour, alpha * 255]), 0, 255)).astype(np.uint8), 'RGBA')
    box = im.getbbox()
    side = max(box[2] - box[0], box[3] - box[1]) + 2 * pad
    out = Image.new('RGBA', (side, side))
    out.paste(im, ((side - box[2] + box[0]) // 2 - box[0], side - pad - box[3]))
    return out


def pictures():
    IMG.mkdir(parents=True, exist_ok=True)
    whole = cut_out('idle', 4.0, 1100, 0.5, 20)
    whole.resize((900, 900), Image.LANCZOS).save(IMG / 'portrait.webp', quality=86, method=6)
    # For the taskbar and the browser's tab: its head, on a round piece of pond. Phones round the corners themselves.
    w = whole.width
    head = whole.crop((int(w * 0.14), int(-w * 0.05), int(w * 0.86), int(w * 0.67)))
    tile = Image.new('RGBA', head.size, '#a9dad8')
    tile.alpha_composite(head)
    tile.convert('RGB').resize((180, 180), Image.LANCZOS).save(IMG / 'icon-180.png', optimize=True)
    ring = Image.new('L', head.size)
    ImageDraw.Draw(ring).ellipse([0, 0, head.width - 1, head.height - 1], fill=255)
    tile.putalpha(ring)
    for n in (48, 192):
        tile.resize((n, n), Image.LANCZOS).save(IMG / f'icon-{n}.png', optimize=True)
    print('pictures: portrait, icons')


if __name__ == '__main__':
    want = sys.argv[1:] or [*SCENES, 'pictures']
    file = CLIPS / 'cues.json'
    for name in want:
        if name == 'pictures':
            pictures()
        else:
            heard = clip(name)
            # (Read again: another one of these may be at work beside it.)
            cues = json.loads(file.read_text()) if file.exists() else {}
            cues[name] = heard
            file.write_text(json.dumps({k: cues[k] for k in SCENES if k in cues}, separators=(',', ':')) + '\n')
    if CUT:
        sys.exit('cut off, so make it smaller or move it (SCENES, ASIDE):\n   ' + '\n   '.join(CUT))
