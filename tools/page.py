"""What the page promises, tried in a browser. In a window as low as a telephone held sideways the whole duck and its bar
are on the first screen. The yellow hint beside it covers nothing that is to be read. After a game that was cut short it walks
back to where it stood. While it is out, fingers still find its menu, beside the nest, and no letter that is open lies over that.
Whatever it is doing, a card that is pressed is what comes, and Esc ends a game as its cross does. A game that was begun from a
card stands where it stands when it was begun from the buttons. The first picture of the page has the colours and the time of the
hour, and the egg in it is as big as its own one. The page promises nothing that is not so. And of two pages the one on which
people last did something for it decides what it remembers.

The hints go on when people have done what they say. Hidden, it leaves word beside the head that brings it back, also when the
window gets another size meanwhile. On a telephone the report is there only where it lies over nothing, and where people
choose how it feels, everything can be read and pressed from the first moment on, with the whole duck below. On a small computer no button of
the bar is cut off, and neither a game nor what the page tells lies over the line about the download. No line of the notes ends
in the middle of a word. In its menu whatever is chosen has its tick, and no menu covers the face that reads along in it. Whatever
people ask it to do together with them begins at once and is all in the window, and there is a way out of it, at any moment. Meanwhile
the card for it rests and says where to look, below its words, and pressed once more it is the way out, too. That sign goes with the duck,
whoever sends it to something else. While they catch snacks all over the page, the cards below that are pressed as ever. Up at the duck a
telephone has a way back to the card, and no button that would cut short what people have chosen since. Turned round in the middle of
something, it shows that beside the words. And nobody finds a button there that cannot be pressed, or a word about the download that cannot
be read. Whoever goes through the page with the keyboard sees the ring round whatever they are at: whole, and in a colour that stands out.
Every letter comes out of the page's own fonts. And how a new duck takes the place of the old one is written wherever people look for it.

   python3 tools/page.py [low] [hint] [steps] [hides] [home] [away] [cards] [day] [games] [deeds] [small] [first] [keys] [words]
                         [report] [pick] [tabs] [menu] [ages] [site=FOLDER] [shots=FOLDER]
                         all, on site/, unless told otherwise; `cards` with all=1: every card there is; `signs`: the last part of
                         `deeds` by itself; `rings`: the last part of `keys` by itself

Needs gaga.wasm in the folder of the page and Playwright for Python (Chromium; `report` also asks WebKit, if that is there)."""
import base64, functools, http.server, math, re, sys, threading, time
from pathlib import Path

from playwright.sync_api import Error, sync_playwright

WORDS = [a for a in sys.argv[1:] if '=' not in a]
GIVEN = dict(a.split('=', 1) for a in sys.argv[1:] if '=' in a)
SITE = Path(GIVEN.get('site') or Path(__file__).resolve().parent.parent / 'site').resolve()
SHOTS = GIVEN.get('shots')
PARTS = WORDS or ['low', 'hint', 'steps', 'hides', 'home', 'away', 'cards', 'day', 'games', 'deeds', 'small', 'first', 'keys', 'words', 'report', 'pick', 'tabs', 'menu', 'ages']
SIZE, MEAL = 20, 41     # menu.rs

# Width, height, and whether it is a telephone.
WIDE = [(900, 600, 0), (1024, 768, 0), (1100, 640, 0), (1100, 720, 0), (1280, 720, 0), (1280, 800, 0), (1366, 650, 0), (1366, 768, 0), (1440, 900, 0), (1536, 864, 0), (1920, 1080, 0), (2560, 1440, 0), (1280, 525, 0), (1280, 500, 0), (1097, 500, 0), (900, 500, 0), (900, 420, 0), (1200, 420, 0), (700, 400, 0), (768, 1024, 1), (390, 844, 1), (360, 740, 1), (844, 390, 1)]
LOW = [(844, 390, 1), (667, 375, 1), (700, 400, 0), (900, 300, 0), (932, 370, 1), (740, 340, 1), (640, 304, 1), (568, 320, 1), (320, 480, 1), (500, 440, 0), (1200, 420, 0), (1366, 560, 0)]
# Small telephones, as low as the bars of their browser leave them.
SMALL = [(320, 568, 1), (320, 600, 1), (360, 560, 1), (360, 616, 1), (360, 660, 1), (375, 553, 1), (375, 600, 1), (375, 629, 1), (387, 600, 1), (390, 570, 1), (390, 600, 1), (430, 560, 1)]


class Quiet(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, '.js': 'text/javascript', '.wasm': 'application/wasm'}

    def log_message(self, *_):
        pass


def browser(kind):
    try:
        return kind.launch()
    except Error:
        shells = sorted(Path.home().glob('.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell'))
        if not shells:
            raise
        return kind.launch(executable_path=shells[-1])


checks = []


def check(what, good, more=''):
    checks.append(bool(good))
    print('ok  ' if good else 'FAIL', what, more, flush=True)
    return checks[-1]


def kept(mood=60, more=''):
    """A duck that they have had for forty days, as the page keeps it."""
    now = int(time.time())
    return f'gaga 1\nsize 1\nvolume 1\nborn {now - 40 * 86400}\nmood {mood}\nlast {now - 30}\nknows 255\ntouched 50\nmeals 7\n{more}'


def both(b):
    """This browser and, if that is there, the one of iPhones."""
    try:
        return b, p.webkit.launch()
    except Error:
        print('    no WebKit here')
        return b,


def seeded(b, text, **kind):
    """A browser that has been here before. What it keeps is laid down before the page itself runs."""
    c = b.new_context(**kind)
    c.add_init_script(f'if (!localStorage.seeded) Object.assign(localStorage, {{ seeded: 1, "gaga-steps": 9, gaga: {text!r} }})')
    return c


def visit(c, url):
    page = c.new_page()
    page.set_default_timeout(90000)
    page.complaints = []
    page.on('pageerror', lambda e: page.complaints.append(f'{e}'))
    page.goto(url)
    page.wait_for_selector('.stage[data-duck="here"]')
    return page


# The corners of what is really drawn of the duck, of its bar's first button, of the words. In pixels of the window.
BOXES = '''() => {
  const c = document.querySelector('canvas.duck'), r = c.getBoundingClientRect(), k = r.width / c.width
  const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
  let [l, t, right, b] = [1e9, 1e9, -1e9, -1e9]
  for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) if (d[(y * c.width + x) * 4 + 3] > 60) {
    l = Math.min(l, x); right = Math.max(right, x + 1); t = Math.min(t, y); b = Math.max(b, y + 1)
  }
  const box = e => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map(Math.round) }
  const button = [...document.querySelectorAll('.chips button')].find(b => b.offsetWidth), at = box(button)
  // And how much of the duck there is on them, in pixels.
  const on = ([left, top, right, foot]) => {
    let n = 0
    for (let y = Math.max(0, Math.round((top - r.top) / k)); y < Math.min(c.height, (foot - r.top) / k); y++) for (let x = Math.max(0, Math.round((left - r.left) / k)); x < Math.min(c.width, (right - r.left) / k); x++) n += d[(y * c.width + x) * 4 + 3] > 150
    return Math.round(n * k * k)
  }
  const words = [...document.querySelectorAll('h1 span, .who, .cta, .send, .fine')].filter(e => e.offsetWidth && !e.closest('.bar') && e.closest('.hello')).map(e => {
    const range = document.createRange()
    range.selectNodeContents(e)
    const at = e.matches('.cta, .send') ? box(e) : box(range)
    return [...at, on(at)]
  })
  return {
    duck: [r.left + l * k, r.top + t * k, r.left + right * k, r.top + b * k].map(Math.round), ledge: Math.round(gaga.state.y),
    bar: at, hit: button.contains(document.elementFromPoint((at[0] + at[2]) / 2, (at[1] + at[3]) / 2)), words, act: gaga.act, says: gaga.words,
  }
}'''


def low(b, url):
    for w, h, phone in LOW + SMALL:
        c = seeded(b, kept(70, 'talk 0\n'), viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone))
        page = visit(c, url)
        # Its greeting is over, and it says nothing.
        page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
        page.wait_for_timeout(400)
        s = page.evaluate(BOXES)
        if SHOTS:
            Path(SHOTS).mkdir(parents=True, exist_ok=True)
            page.screenshot(path=f'{SHOTS}/low-{w}x{h}.png')
        (l, t, r, foot), bar, words = s['duck'], s['bar'], s['words']
        name = f'{w} by {h}:'
        check(f'{name} the whole duck', l >= 0 and t >= 0 and r <= w and foot <= h, f'{s["duck"]}')
        check(f'{name} its bar', s['hit'] and bar[3] <= h, f'{bar}')
        # (On a small telephone it stands between them, and below: they lie in the same square, but it covers none.)
        over = [o for o in words if (o[4] if (w, h, phone) in SMALL else o[0] < r and o[2] > l and o[1] < foot and o[3] > t)]
        cut = [o for o in words if o[3] > s['ledge'] or o[2] > w]
        check(f'{name} the words beside it', not over and not cut, f'{over or cut or ""}')
        check(f'{name} no complaints', not page.complaints, ' '.join(page.complaints[:3]))
        c.close()


# The hint, and all around it that people read or press.
HINT = '''() => {
  const box = e => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map(Math.round) }
  const text = e => { const range = document.createRange(); range.selectNodeContents(e); return box(range) }
  const all = [['.hello h1 span, .hello .who, .hello .fine, .icons a', text], ['.hello .cta, .hello .send, .doc, .bar, .more', box]]
  // How much of the duck there is on its letters, in pixels. (Its wing may lie on the empty edge of the sign.)
  const on = ([left, top, right, foot]) => {
    const c = document.querySelector('canvas.duck'), r = c.getBoundingClientRect(), k = c.width / r.width, d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let n = 0
    for (let y = Math.max(0, Math.round((top - r.top) * k)); y < Math.min(c.height, (foot - r.top) * k); y++) for (let x = Math.max(0, Math.round((left - r.left) * k)); x < Math.min(c.width, (right - r.left) * k); x++) n += d[(y * c.width + x) * 4 + 3] > 150
    return Math.round(n / k / k)
  }
  return {
    hint: box(document.querySelector('.coach')), duck: on(text(document.querySelector('.coach'))),
    around: all.flatMap(([which, how]) => [...document.querySelectorAll(which)].filter(e => e.offsetWidth).map(e => [e.textContent.trim().slice(0, 12), ...how(e)])),
  }
}'''

# Somebody is here for the first time, and the duck comes in past the words: what lies under the hint, in any picture?
COMES = '''() => {
  const look = ''' + HINT + '''
  window.hint = { seen: 0, on: new Set() }
  const every = () => {
    requestAnimationFrame(every)
    const c = document.querySelector('.coach')
    hint.now = !c.hidden && getComputedStyle(c).visibility === 'visible'
    if (!hint.now) return
    hint.seen++
    const { hint: [l, t, r, foot], around } = look()
    for (const [text, left, top, right, bottom] of around) if (left < r && right > l && top < foot && bottom > t) hint.on.add(text)
  }
  every()
}'''


def hint(b, url):
    for w, h, phone in WIDE + SMALL:
        for step in range(3):
            c = seeded(b, kept(70, 'talk 0\n'), viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone))
            c.add_init_script(f'localStorage["gaga-steps"] = {step}')
            page = visit(c, url)
            for size in range(3):
                page.evaluate(f'gaga.command({SIZE + size})')
                page.wait_for_timeout(900)
                page.wait_for_selector('.coach:not([hidden])', state='attached')
                # (Beside the biggest duck there may be no room for it.)
                if size == 2 and phone and page.evaluate('getComputedStyle(document.querySelector(".coach")).visibility') == 'hidden':
                    check(f'{w} by {h}, size {size}, hint {step}: there is no room for it', w < 390, '')
                    continue
                page.wait_for_selector('.coach:not([hidden])')
                s = page.evaluate(HINT)
                if SHOTS:
                    Path(SHOTS).mkdir(parents=True, exist_ok=True)
                    page.screenshot(path=f'{SHOTS}/hint-{w}x{h}-{step}-{size}.png')
                # (It waves now and then, and the tip of its wing may pass over the last letter.)
                for _ in range(4):
                    if s['duck'] < 20:
                        break
                    page.wait_for_timeout(500)
                    s['duck'] = min(s['duck'], page.evaluate(HINT)['duck'])
                l, t, r, foot = s['hint']
                over = [o for o in s['around'] if o[1] < r and o[3] > l and o[2] < foot and o[4] > t]
                check(f'{w} by {h}, size {size}, hint {step}: it covers nothing, and the duck none of its letters', l >= 0 and t >= 0 and r <= w and foot <= h and not over and s['duck'] < 20, f'{s["hint"]} {over or ""} {s["duck"]}')
            c.close()
    for w, h, phone in LOW:
        c = b.new_context(viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone))
        c.add_init_script(f'addEventListener("DOMContentLoaded", {COMES})')
        page = visit(c, url)
        page.wait_for_function('gaga.act === "idle" && !gaga.words && !document.querySelector(".coach").hidden', timeout=60000)
        page.wait_for_timeout(400)
        over, seen = page.evaluate('[[...hint.on], hint.now && hint.seen]')
        check(f'{w} by {h}, on the first visit: it is there, and has covered nothing on the way', seen and not over, ' '.join(over))
        c.close()


def hand(page, fingers):
    """Takes hold of the duck, goes so far in duck units, and lets go. Returns what the duck was doing just before that."""
    if fingers:
        line = page.context.new_cdp_session(page)
        touch = lambda what, *at: line.send('Input.dispatchTouchEvent', dict(type=what, touchPoints=[dict(x=x, y=y) for x, y in at]))
        down, move, up = lambda *at: touch('touchStart', at), lambda *at: touch('touchMove', at), lambda: touch('touchEnd')
    else:
        down, move, up = lambda *at: (page.mouse.move(*at), page.mouse.down()), page.mouse.move, page.mouse.up

    def pull(at, *way):
        x, y, u = page.evaluate('(s => [s.left + gaga.state.x, s.top + gaga.state.y, gaga.state.unit])(document.querySelector(".stage").getBoundingClientRect())')
        x, y = x + at[0] * u, y + at[1] * u
        down(x, y)
        for dx, dy in way:
            page.wait_for_timeout(40)
            move(x + dx * u, y + dy * u)
        page.wait_for_timeout(150)
        act = page.evaluate('gaga.act')
        up()
        return act
    return pull


def steps(b, url):
    """The three hints, one after another. A pull is learnt by pulling, wherever it is soft, and not by a tap that slips a little."""
    soft = dict(cheek=(-0.45, -1.25), belly=(0, -0.55), wing=(0.52, -0.7), foot=(-0.22, -0.06), beak=(0, -1.12))
    for name, kind, food in (('a mouse', DESK, '点右键，有吃的'), ('fingers', PHONE, '点「⋯」，有吃的')):
        pages = []
        for _ in soft:
            c = seeded(b, kept(70, 'talk 0\n'), **kind)
            c.add_init_script('localStorage["gaga-steps"] = 0')
            pages.append(visit(c, url))
        for page, (part, at) in zip(pages, soft.items()):
            page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
            pull, known = hand(page, kind is PHONE), lambda: page.evaluate('+localStorage["gaga-steps"]')
            pull(at, (0.03, 0))
            tapped = known()
            page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
            act = pull(at, (-0.15, 0), (-0.3, 0), (-0.42, 0))
            check(f'{name}, {part}: a tap teaches nothing, a pull is the first step', [tapped, known(), act] == [0, 1, 'held'], f'{tapped} {known()} {act}')
        page = pages[0]
        says = lambda: (page.wait_for_function('!document.querySelector(".coach").hidden', timeout=60000), page.locator('.coach').inner_text())[1]
        second = says()
        hand(page, kind is PHONE)(soft['cheek'], (-0.4, -0.4), (-0.6, -0.9), (-0.6, -1.4), (-0.6, -1.7), (-0.6, -1.7))
        third = says()
        check(f'{name}: then the hint speaks of lifting it, and then of food', [second, third] == ['再拉远点，整只拎起来', food], f'{second} {third}')
        for page in pages:
            page.context.close()


def hides(b, url):
    """The line that says where it is hidden stands beside the head it speaks of, over no button, and in the window."""
    def beside(page, name, w, h):
        line, button, head, tip = page.evaluate("""() => {
          const all = ['.toast', '.peek', '.peek img'].map(q => (r => [r.left, r.top, r.right, r.bottom].map(Math.round))(document.querySelector(q).getBoundingClientRect()))
          return [...all, Math.round(all[0][0] + parseFloat(document.querySelector('.toast').style.getPropertyValue('--tip')))]
        }""")
        apart = button[1] - line[3] if w >= 900 else line[1] - button[3]
        check(f'{name}: the line stands beside the head', 0 < apart < 30 and line[0] <= head[0] <= tip <= head[2] <= line[2] and line[0] >= 0 and line[1] >= 0 and line[2] <= w and line[3] <= h, f'{line} {button}')

    for w, h, phone in ((1280, 800, 0), (1440, 900, 0), (900, 700, 0), (390, 844, 1), (320, 568, 1), (844, 390, 1)):
        kind = dict(viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone))
        for way, page in zip(('from the bar', 'from its menu'), ready(b, url, 2, kind)):
            if way == 'from the bar':
                page.click('.peek')
            else:
                if phone:
                    page.locator('.more').tap()
                else:
                    page.mouse.click(*page.evaluate('[gaga.state.x, gaga.state.y - 0.7 * gaga.state.unit]'), button='right')
                page.locator('.panel button', has_text='隐藏').first.click()
            page.wait_for_function('gaga.state.hidden && document.querySelector(".toast.up")', timeout=20000)
            page.wait_for_timeout(800)
            shot(page, f'hides-{w}x{h}-{way.split()[-1]}')
            beside(page, f'{w} by {h}, hidden {way}', w, h)
            page.context.close()
    # The window gets another size, or the telephone is turned round, while that can still be read.
    for (w, h), (then, high), phone in (((1440, 900), (1100, 900), 0), ((1100, 700), (1500, 900), 0), ((1024, 768), (768, 1024), 0), ((390, 844), (844, 390), 1), ((844, 390), (390, 844), 1)):
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone)))[0]
        page.click('.peek')
        page.wait_for_selector('.toast.up')
        page.wait_for_timeout(600)
        page.set_viewport_size(dict(width=then, height=high))
        page.wait_for_timeout(400)
        shot(page, f'hides-{w}x{h}-then-{then}x{high}')
        beside(page, f'{w} by {h}, then {then} by {high}', then, high)
        page.context.close()


def home(b, url):
    """A meal in the middle of a game, once with a mouse and once with fingers. On its stage it stands higher up.

    (While it grows back it swells too far for a moment. Where it is narrow it moves in for that by a tenth of its size, and
    stays there.)"""
    pages = []
    for name, kind in (('a mouse', dict(viewport=dict(width=1280, height=800))),
                       ('fingers', dict(viewport=dict(width=390, height=844), is_mobile=True, has_touch=True))):
        page = visit(seeded(b, kept(70, 'talk 0\n'), **kind), url)
        page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
        pages.append((name, page, page.evaluate('[gaga.state.x, gaga.state.y, gaga.state.unit]')))
    for name, page, _ in pages:
        fingers = name == 'fingers'
        press = lambda text: getattr(page.locator('.chips button', has_text=text).first, 'tap' if fingers else 'click')()
        press('跳绳')
        page.wait_for_function('gaga.state.plays')
        page.wait_for_timeout(1500)
        x, y = page.evaluate('''() => {
          const b = document.querySelector('.stage').getBoundingClientRect(), s = gaga.state
          return [b.left + s.x, b.top + s.y - 0.7 * s.unit]
        }''')
        (page.touchscreen.tap if fingers else page.mouse.click)(x, y)
        # They only look on for a while: longer than a finger that has been lifted counts as being there.
        page.wait_for_timeout(4000)
        press('喂玉米')
        page.wait_for_function('gaga.act === "feed"')
    for name, page, was in pages:
        page.wait_for_function('gaga.act !== "feed"')
        off = f'Math.hypot(gaga.state.x - {was[0]}, gaga.state.y - {was[1]}) / {was[2]}'
        there = page.evaluate('[gaga.state.x, gaga.state.y]')
        try:
            page.wait_for_function(f'gaga.act === "idle" && {off} < 0.15', timeout=100000)
        except Error:
            pass
        now = page.evaluate('[gaga.state.x, gaga.state.y]')
        check(f'fed in the middle of a game, with {name}: it walks back to where it stood', page.evaluate(off) < 0.15,
              ' -> '.join('{:.0f}, {:.0f}'.format(*q) for q in (was, there, now)))
        page.context.close()


# Its button in pixels of the window, and how many pixels are painted under it (it is round); how far it is from the duck's spot, in duck
# units.
UNDER = '''() => {
  const m = document.querySelector('.more'), b = m.getBoundingClientRect(), s = gaga.state
  if (m.hidden) return null
  const c = document.querySelector('canvas.duck'), r = c.getBoundingClientRect(), k = c.width / r.width
  const n = Math.round(b.width * k), d = c.getContext('2d').getImageData((b.left - r.left) * k, (b.top - r.top) * k, n, n).data
  let over = 0
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) over += d[(y * n + x) * 4 + 3] > 60 && Math.hypot(x + 0.5 - n / 2, y + 0.5 - n / 2) < n / 2
  return { box: [b.left, b.top, b.right, b.bottom].map(Math.round), over, far: Math.hypot(b.left + 22 - s.x, b.top + 22 - s.y) / s.unit }
}'''


# What the duck's canvas paints on the window, four pixels apart: where, and in which colour.
PAINTED = '''() => {
  const c = document.querySelector('canvas.duck'), r = c.getBoundingClientRect(), k = c.width / r.width, d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data, all = []
  for (let y = 2; y < innerHeight; y += 4) for (let x = 2; x < innerWidth; x += 4) {
    const i = Math.floor((x - r.left) * k), j = Math.floor((y - r.top) * k), at = (j * c.width + i) * 4
    if (i >= 0 && j >= 0 && i < c.width && j < c.height && d[at + 3] === 255) all.push([x, y, d[at], d[at + 1], d[at + 2]])
  }
  return all
}'''
# `later(s)`: the clock of the page goes on by so many seconds.
CLOCK = '''{
  const D = Date
  let ahead = 0
  window.later = s => { ahead += s * 1000 }
  window.Date = class extends D { constructor(...a) { a.length ? super(...a) : super(D.now() + ahead) } static now() { return D.now() + ahead } }
}'''


def lump(points):
    """The largest group of them that hangs together: a sheet of paper, and no flame that jumps in the lamp beside it."""
    left, best = {tuple(q[:2]) for q in points}, []
    while left:
        group = [left.pop()]
        for x, y in group:
            near = left & {(x - 4, y), (x + 4, y), (x, y - 4), (x, y + 4)}
            left -= near
            group.extend(near)
        best = max(best, group, key=len)
    return best


def reads(page, name, w, size):
    """A sheet that is held up to be read leaves the button free. A tap on its lowest corner on the right puts it away, and from the
    button it is answered while it is still open."""
    s = page.evaluate('({ ...gaga.state })')
    u = s['unit']
    # (Where it is narrow, what is to be read is no smaller beside a large one than beside one of middle size: `NARROW` in away/camp.rs.)
    inch = max(1 / (74, 100, 134)[size], 0.01 if w < 5 * u else 0)
    x, board = s['x'] + max(1.52 * u - s['x'], 0) + min(w - 1.42 * u - s['x'], 0), min(max(120 * inch, 1), 1.6)
    # Under its stone; and on the sign, where a seal says that mail has come.
    stone, sign = (x - 0.42 * u, s['y'] + 0.20 * u), (x + (0.40 * board - 1.44) * u, s['y'] - 0.66 * board * u)
    for what, at in (('its letter', stone), ('its answer', sign), ('its postcard', sign), ("its aunt's note", sign)):
        if what == 'its answer':
            # Nine minutes after it has left everything has come. They do not pass all at once.
            for n in range(1, 28):
                page.evaluate('n => later(Math.max(0, 20 * n - (Date.now() - left) / 1000))', n)
                page.wait_for_timeout(40)
            page.wait_for_timeout(1200)
        before = {(q[0], q[1]): q[2:] for q in page.evaluate(PAINTED)}
        new = lambda: lump(q for q in page.evaluate(PAINTED) if max(abs(i - j) for i, j in zip(q[2:], before.get((q[0], q[1]), (999, 0, 0)))) > 40)
        page.touchscreen.tap(*at)
        page.wait_for_timeout(900)
        sheet, under = new(), page.evaluate(UNDER)
        right = max((q[0] for q in sheet), default=0)
        low = max((q[1] for q in sheet if q[0] > right - 12), default=0)
        if SHOTS:
            page.screenshot(path=f'{SHOTS}/reads-{name.split(",")[0].replace(" by ", "x")}-{size}-{what.split()[-1]}.png')
        free = check(f'{name} {what} is open, and the button free', len(sheet) > 300 and under and under['over'] == 0, f'{len(sheet) * 16} pixels of paper, {under}')
        if free and what == "its aunt's note":
            page.locator('.more').tap()
            for text in ('寄封信', '不急'):
                page.locator('.menu .panel:not([hidden]) button', has_text=text).first.tap()
                page.wait_for_timeout(300)
        else:
            page.touchscreen.tap(right - 13, low - 11)
        page.wait_for_timeout(900)
        menu = page.evaluate('!!document.querySelector(".menu:not(.leaving)")')
        check(f'{name} {what} is put away, by ' + ('a tap on its corner' if what != "its aunt's note" else 'an answer from the button'), not menu and len(new()) < 0.4 * len(sheet), f'{len(new()) * 16} pixels are left; menu: {menu}')
        page.keyboard.press('Escape')
        page.wait_for_timeout(300)


def away(b, url):
    """Nobody has cared for three days, and it goes out. There are only fingers: behind the button beside its nest is all that people
    can do for it meanwhile. It lies over nothing, neither before they have put anything down nor afterwards."""
    pages = []
    for w, h, size in ((360, 640, 1), (360, 780, 1), (390, 844, 0), (390, 844, 1), (390, 844, 2), (430, 932, 1), (844, 390, 1), (768, 1024, 2), (1180, 820, 1)):
        c = seeded(b, kept(70, f'talk 0\nsize {size}\n'), viewport=dict(width=w, height=h), is_mobile=True, has_touch=True)
        c.add_init_script(CLOCK)
        page = visit(c, url)
        page.wait_for_function('gaga.act === "idle"', timeout=60000)
        page.locator('.chips button', has_text='三天没理它').first.tap()
        page.evaluate('window.left = Date.now()')
        pages.append((f'{w} by {h}, size {size}, it is out:', w, size, page))
    for name, w, size, page in pages:
        page.wait_for_function('gaga.act === "away"')
        page.wait_for_timeout(1500)
        s = page.evaluate(UNDER)
        check(f'{name} the button is beside the nest', s and s['far'] < 1.9 and s['box'][0] >= 0 and s['box'][2] <= w, f'{s}')
        if s:
            check(f'{name} it covers nothing', s['over'] == 0, f'{s}')
            for line in (['寄封信', '想你了'], ['放点吃的'], ['留盏灯']):
                page.locator('.more').tap()
                for text in line:
                    page.locator('.menu .panel:not([hidden]) button', has_text=text).first.tap()
                    page.wait_for_timeout(300)
            page.wait_for_timeout(1500)
            page.locator('.more').tap()
            lines = page.locator('.menu .panel').first.inner_text()
            page.keyboard.press('Escape')
            check(f'{name} letter, snack and lamp are there', '吃的放好了' in lines and '灯亮着' in lines, lines.replace('\n', ' '))
            s = page.evaluate(UNDER)
            check(f'{name} it covers none of that', s and s['over'] == 0, f'{s}')
            if SHOTS:
                Path(SHOTS).mkdir(parents=True, exist_ok=True)
                page.wait_for_timeout(400)
                page.screenshot(path=f'{SHOTS}/away-{name.split(",")[0].replace(" by ", "x")}-{name[name.index("size ") + 5]}.png')
            reads(page, name, w, size)
        page.context.close()
    # On a small telephone the line under the buttons makes room for the sign and for what is heard there.
    page = ready(b, url, 1, {**PHONE, 'viewport': dict(width=390, height=610)})[0]
    seen = lambda: page.evaluate('(e => e.offsetWidth ? getComputedStyle(e).visibility : "gone")(document.querySelector(".hello .fine"))')
    was = seen()
    page.evaluate('gaga.command(101)')
    page.wait_for_function('gaga.act === "away"', timeout=120000)
    out = seen()
    shot(page, 'away-390x610')
    page.evaluate('gaga.command(105)')
    page.wait_for_function('gaga.state.away < 0', timeout=60000)
    page.wait_for_timeout(300)
    check('390 by 610: while it is out nothing is said across the line under the buttons', [was, out, seen()] == ['visible', 'hidden', 'visible'], f'{was} {out} {seen()}')
    page.context.close()


DESK = dict(viewport=dict(width=1280, height=800))
PHONE = dict(viewport=dict(width=390, height=844), is_mobile=True, has_touch=True)
# Every card of the page, and what the duck does then. Those of `TILES` are too far down for a telephone to see it: there the
# clip in the card does it.
TILES = dict(cheek='react', lift='react', beak='react', belly='react', wing='react', foot='react', edge='edge')
CARDS = {**TILES, 'feed': 'feed', 'morning': 'wingsup', 'noon': 'toes', 'low': 'wilt', 'leave': 'gloom', 'back': 'back', 'night': 'sleep', 'gym': 'gym', 'read': 'read', 'hide': 'hide', 'work': 'work', 'bath': 'bath', 'paint': 'belly', 'stuck': 'stuck', 'balk': 'balk', 'flower': 'flower', 'bubbles': 'bubbles',
         'snow': 'snow', 'cocoa': 'cocoa', 'butterfly': 'butterfly', 'book': 'book', 'upend': 'upend'}
NOTES = """() => {
  window.did = []
  gaga.on('act', a => did.push(a))
  window.said = []
  const toast = document.querySelector('.toast')
  new MutationObserver(() => said.push(toast.firstChild?.textContent)).observe(toast, { childList: true })
}"""


def press(page, card):
    """(A card gets its clip when it comes into view, or the portrait of the duck as long as there is no clip for it.)"""
    page.locator(f'[data-clip="{card}"] > button').evaluate('b => b.scrollIntoView({ block: "center", behavior: "instant" })')
    page.wait_for_selector(f'[data-clip="{card}"] video, [data-clip="{card}"].bare', state='attached')
    page.locator(f'[data-clip="{card}"] > button').evaluate('b => b.click()')


def shown(page, what, secs=4):
    """Does it do that within so many seconds?"""
    try:
        page.wait_for_function(f'did.includes({what!r})', timeout=secs * 1000)
        return True
    except Error:
        return False


def ready(b, url, n, kind, more=''):
    """So many people who all have the page open, with a duck that has said hello."""
    pages = [visit(seeded(b, kept(70, 'talk 0\n' + more), **kind), url) for _ in range(n)]
    for page in pages:
        page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
        page.evaluate(NOTES)
    return pages


def cards(b, url):
    """A game is on, or it sleeps, or it eats: whatever card people press then, they see that, and not the game any more."""
    few = ('beak', 'edge', 'noon', 'low', 'gym', 'balk', 'flower', 'book')
    for name, kind in (('desk', DESK), ('phone', PHONE)):
        for state in ('rope', 'catch', 'feed', 'sleep'):
            some = [c for c in CARDS if c in few or state == 'rope' and kind is DESK and GIVEN.get('all')]
            for part in (some[i:i + 10] for i in range(0, len(some), 10)):
                pages = ready(b, url, len(part), kind)
                for page in pages:
                    press(page, {'sleep': 'night'}.get(state, state))
                for page, card in zip(pages, part):
                    # (On a busy computer the meal of the last one is over before the others are done.)
                    if state == 'feed' and page.evaluate('gaga.act') == 'idle':
                        press(page, state)
                    page.wait_for_function({'sleep': 'gaga.state.asleep', 'feed': 'gaga.act === "feed"'}.get(state, 'gaga.state.plays'), timeout=60000)
                    if state in ('rope', 'catch'):
                        page.wait_for_timeout(1500 if card == part[0] else 100)
                    page.evaluate('did.length = said.length = 0')
                    press(page, card)
                    what = f'{name}, {state}, and then the card {card}:'
                    if kind is PHONE and card in TILES:
                        page.wait_for_timeout(700)
                        s = page.evaluate(f"""() => {{
                          const v = document.querySelector('[data-clip="{card}"] video')
                          return {{ plays: gaga.state.plays, clip: v && !v.paused && v.currentTime < 2, top: scrollY < 400 }}
                        }}""")
                        check(f'{what} the clip does it, and no game goes on', not s['plays'] and s['clip'] and not s['top'], f'{s}')
                        continue
                    seen = shown(page, CARDS[card])
                    after = page.evaluate('[gaga.state.plays, gaga.act, did, said]')
                    if SHOTS and state in ('rope', 'sleep'):
                        Path(SHOTS).mkdir(parents=True, exist_ok=True)
                        page.wait_for_timeout(700)
                        page.screenshot(path=f'{SHOTS}/cards-{name}-{state}-{card}.png')
                    check(f'{what} it does that', seen and not after[0], f'{after}')
                    check(f'{what} no complaints', not page.complaints, ' '.join(page.complaints[:3]))
                for page in pages:
                    page.context.close()
        # Two in a row, out of a game: the second one is what comes, and nothing of the first.
        pages = ready(b, url, 2, kind)
        for page, pause in zip(pages, (60, 500)):
            press(page, 'rope')
            page.wait_for_function('gaga.state.plays', timeout=20000)
            page.wait_for_timeout(1500)
            press(page, 'flower')
            page.wait_for_timeout(pause)
            press(page, 'book')
            seen = shown(page, 'book')
            page.wait_for_timeout(2500)
            after = page.evaluate('[gaga.act, gaga.state.plays, did, said]')
            check(f'{name}, two cards within {pause} ms: the second one comes', seen and after[0] == 'book' and not after[1], f'{after}')
            page.context.close()
        # It has left for its pond: then it cannot. The page says so, and has a button that brings it back.
        pages = ready(b, url, 2, kind)
        for page in pages:
            page.evaluate('gaga.command(101)')
        for page, card in zip(pages, ('flower', 'rope')):
            page.wait_for_function('gaga.state.away >= 0', timeout=120000)
            press(page, card)
            page.wait_for_selector('.toast.up button', timeout=8000)
            says = page.locator('.toast').inner_text()
            shot(page, f'cards-{name}-away-{card}')
            page.click('.toast button')
            check(f'{name}, away, and then the card {card}: they hear why not, and can call it back', says.startswith('它出门了。') and shown(page, 'back'), f'{says!r} {page.evaluate("did")}')
            page.context.close()
        stays(b, url, name, kind)
        gone(b, url, name, kind)
    twice(b, url)


def day(b, url):
    """The first card of its day: if it is up already it stretches, as in the clip; asleep it gets up, and no more. And while it is
    out, what a card says about that breaks where one breathes, on a telephone of any width."""
    for name, kind in (('desk', DESK), ('phone', PHONE)):
        for page, bed in zip(ready(b, url, 2, kind), (False, True)):
            if bed:
                page.evaluate('gaga.command(102)')
                page.wait_for_function('gaga.state.asleep', timeout=60000)
                page.evaluate('did.length = 0')
            press(page, 'morning')
            seen = shown(page, 'wingsup', 6)
            page.wait_for_timeout(400)
            state = 'asleep' if bed else 'up'
            shot(page, f'day-{name}-{state}')
            hour, asleep, did = page.evaluate('[gaga.state.hour, gaga.state.asleep, did]')
            check(f'{name}, {state}, and then the first card: it ' + ('gets up' if bed else 'stretches'), seen != bed and hour < 12 and not asleep, f'{did}')
            page.context.close()
    # What the page says about it when they turn its clock is what they see it do then: it goes to bed, it gets up. Not what it did before.
    strip = "(document.querySelector('.toast.up')?.innerText ?? '').replace(/\\n/g, '')"
    for name, kind in (('desk', DESK), ('phone', PHONE)):
        page = ready(b, url, 1, kind)[0]
        for no, told, does in ((102, '天黑了。', ('要睡了', '正上床')), (103, '天亮了。', ('刚醒', '在起床', '起来了'))):
            page.click(f'.chips [data-do="{no}"]')
            try:
                page.wait_for_function(f'{strip}.includes({told!r})', timeout=4000)
            except Error:
                pass
            says = page.evaluate(strip)
            check(f'{name}, its clock is turned on ({no}): the page says what it does now', told in says and any(w in says for w in does), says)
            if no == 102:
                page.wait_for_function('gaga.state.asleep', timeout=60000)
                page.wait_for_timeout(1500)
        page.context.close()
    # Whoever does not come on the last night of the year sees all of it in the time machine: the page comes off, then its board goes up. In
    # the present it has neither.
    board = 'JSON.stringify(gaga.menu()).includes("把牌子收起来")'
    for name, kind in (('desk', DESK), ('phone', PHONE)):
        page = ready(b, url, 1, kind)[0]
        page.click('.chips .eve')
        page.wait_for_timeout(1200)
        at = page.evaluate("(r => [r.left, r.right, innerWidth].map(Math.round))(document.querySelector('.chips .when-ahead').getBoundingClientRect())")
        check(f'{name}, its clock is turned on: the button that turns it back is there, and all of it', at[0] >= 0 and at[1] <= at[2], f'{at}')
        tears, holds = shown(page, 'midnight', 30), False
        for want in (board, f'!{board} && gaga.act === "idle"'):
            try:
                page.wait_for_function(want, timeout=30000)
                holds = True
            except Error:
                holds = False
                break
            if want == board:
                page.wait_for_timeout(2200)
                shot(page, f'eve-{name}')
                page.click('.chips [data-do="104"]')
                page.wait_for_timeout(450)
                says = page.evaluate(strip)
                check(f'{name}, back in the present: nobody is told that it holds its board', '回到现在。' in says and '牌' not in says, says)
        check(f'{name}, the last seconds of a year: the page comes off, its board goes up by itself, and in the present that is gone', tears and holds, f'{page.evaluate("did")}')
        page.context.close()
    # Whatever they turn it with, and however narrow the screen is: also when it is off to the pond then, or asleep.
    for w in (390, 375, 360, 320):
        page = ready(b, url, 1, {**PHONE, 'viewport': dict(width=w, height=780)})[0]
        for no in (100, 101, 102, 103, 106):
            page.evaluate(f'gaga.command({no})')
            page.wait_for_timeout(1500)
            at = page.evaluate("(r => [r.left, r.right].map(Math.round))(document.querySelector('.chips .when-ahead').getBoundingClientRect())")
            check(f'{w} wide, its clock is turned on ({no}): the button that turns it back is there', at[0] >= 0 and 0 < at[1] <= w, f'{at}')
            page.evaluate('document.querySelector(".chips").scrollLeft = 0')
            page.evaluate('gaga.command(104)')
            page.wait_for_timeout(900)
        page.context.close()
    page = ready(b, url, 1, PHONE)[0]
    page.evaluate('gaga.command(101)')
    page.wait_for_function('gaga.state.away >= 0', timeout=120000)
    press(page, 'flower')
    page.wait_for_selector('.toast.up button', timeout=8000)
    for w in (414, 390, 375, 360, 320):
        page.set_viewport_size(dict(width=w, height=844))
        rows = page.evaluate(ROWS, '.toast')
        check(f'{w} wide: what is said of its trip breaks where one breathes', any('约' in row and '后回。' in row for row in rows), f'{rows}')
    page.context.close()


def gone(b, url, name, kind):
    """Called home, and a card before it has come through the reeds; and out from where it hid: what they were told then goes."""
    pages = ready(b, url, 2, kind)
    pages[0].evaluate('gaga.command(101)')
    pages[1].evaluate('gaga.command(1)')
    pages[1].wait_for_function('gaga.state.hidden && document.querySelector(".toast.up")', timeout=20000)
    press(pages[1], 'flower')
    seen = shown(pages[1], 'flower')
    pages[1].wait_for_timeout(300)
    says = pages[1].evaluate('document.querySelector(".toast.up")?.innerText ?? ""')
    check(f'{name}, hidden, and then a card: it does that, and nobody is told where it hides', seen and '藏好了' not in says, says)
    pages[0].wait_for_function('gaga.state.away >= 0', timeout=120000)
    pages[0].evaluate('gaga.command(105)')
    pages[0].wait_for_timeout(300)
    pages[0].evaluate('did.length = said.length = 0')
    press(pages[0], 'flower')
    seen, said = shown(pages[0], 'flower', 8), pages[0].evaluate('said')
    check(f'{name}, just called home, and then a card: it does that as soon as it is here', seen and not any('出门' in (s or '') for s in said), f'{said}')
    for page in pages:
        page.context.close()


def twice(b, url):
    """Fingers tap twice, and the page is on its way up by the second time."""
    for card in ('rope', 'catch', 'feed', 'noon', 'flower'):
        pauses = (150, 200, 250, 320)
        for page, pause in zip(ready(b, url, len(pauses), PHONE), pauses):
            place = page.locator(f'[data-clip="{card}"] > button')
            place.evaluate('b => b.scrollIntoView({ block: "center", behavior: "instant" })')
            page.wait_for_timeout(500)
            at = place.evaluate('b => (r => [r.left + r.width / 2, r.top + r.height / 2])(b.getBoundingClientRect())')
            page.touchscreen.tap(*at)
            page.wait_for_timeout(pause)
            page.touchscreen.tap(*at)
            seen = shown(page, CARDS.get(card, card), 6)
            page.wait_for_timeout(600)
            after = page.evaluate('[gaga.act, did, said, Math.round(scrollY)]')
            check(f'phone, two taps on the card {card} within {pause} ms: it does that', seen and after[0] == CARDS.get(card, card), f'{after}')
            page.context.close()


def stays(b, url, name, kind):
    """It lives where it lives. Out of a game, off its stage and wherever the page has scrolled to meanwhile, and out of its bed it
    is back there at once; and it does not get any higher when people do that again and again."""
    where = lambda page: page.evaluate('[gaga.state.x, gaga.state.y].map(Math.round)')
    roll = lambda page, to: (page.evaluate(f'scrollTo({{ top: {to}, behavior: "instant" }})'), page.wait_for_timeout(700))
    # Down the page and back: where the windows are wide it moves to the margin and home again.
    for w, h in ((1280, 720), (1366, 768), (1440, 900), (1920, 1080)) if kind is DESK else ():
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h)))[0]
        way = [where(page)]
        for to in (2600, 0, 2600, 0):
            roll(page, to)
            way.append(where(page))
        check(f'{name}, {w} by {h}, down the page and back, twice: it stands where it stood', all(abs(x - way[0][0]) < 3 for x, y in way[2::2]), f'{way}')
        page.context.close()
    pages = ready(b, url, 3, kind)
    was = [where(page) for page in pages]
    ways = [[], [], []]
    for turn in range(3):
        # A game, and a card further down the page; asleep, and a card; asleep, and back to now.
        page = pages[0]
        page.click('.chips [data-do="8"]')
        page.wait_for_function('gaga.state.plays', timeout=20000)
        page.wait_for_timeout(1500)
        page.evaluate('did.length = 0')
        press(page, 'noon')
        shown(page, 'toes')
        page.wait_for_timeout(300)
        shot(page, f'stays-{name}-game-{turn}')
        for page in pages[1:]:
            page.evaluate('gaga.command(102)')
        for page in pages[1:]:
            page.wait_for_function('gaga.state.asleep', timeout=60000)
        # (Somebody is there and presses that: with nobody at the computer it sleeps on, up to four hours into the morning.)
        pages[2].click('.chips [data-do="104"]')
        press(pages[1], 'noon')
        pages[1].wait_for_timeout(3000)
        for page, way in zip(pages, ways):
            page.wait_for_function('gaga.act !== "toes"', timeout=20000)
            roll(page, 0)
            way.append(where(page))
        shot(pages[0], f'stays-{name}-after-game-{turn}')
        shot(pages[2], f'stays-{name}-after-bed-{turn}')
    for page, first, way, what in zip(pages, was, ways, ('out of a game with a card', 'out of its bed with a card', 'out of its bed, back to now')):
        check(f'{name}, {what}, three times: it stands where it stood', all(abs(x - first[0]) < 3 and abs(y - first[1]) < 3 for x, y in way), f'{first}: {way}')
        page.context.close()


def shot(page, name):
    if SHOTS:
        Path(SHOTS).mkdir(parents=True, exist_ok=True)
        page.screenshot(path=f'{SHOTS}/{name}.png')


def kept_as(name, data):
    """A picture that the page has kept itself."""
    if SHOTS:
        Path(SHOTS).mkdir(parents=True, exist_ok=True)
        Path(f'{SHOTS}/{name}.png').write_bytes(base64.b64decode(data.split(',')[1]))


# Which of these boxes something of its picture lies in. Those who play have no card behind them any more: beside a line of words
# there may well be a chick or the cross, as long as nothing is on the words.
OVER = '''boxes => {
  const c = document.querySelector('canvas.duck'), at = c.getBoundingClientRect(), k = c.width / at.width, draw = c.getContext('2d')
  return boxes.filter(([l, t, r, b]) => draw.getImageData((l - at.left) * k, (t - at.top) * k, (r - l) * k, (b - t) * k).data.some((v, i) => i % 4 === 3 && v > 60))
}'''


def games(b, url):
    """On a telephone a game stands on the buttons, whichever way it was begun, and on nothing that is to be read or pressed. Whoever clicks
    twice on the button of something they do together begins it once."""
    does = {8: 'rope', 9: 'catch', 160: 'gym', 161: 'read'}
    pages = ready(b, url, len(does), DESK)
    for page, button in zip(pages, does):
        page.evaluate('did.length = 0')
        page.dblclick(f'.chips [data-do="{button}"]')
    page.wait_for_timeout(3000)
    for page, what in zip(pages, does.values()):
        did = page.evaluate('did')
        check(f'desk, the button for {what} clicked twice: it begins once', did == [what] and not page.complaints, f'{did} {page.complaints[:3]}')
        page.context.close()
    pages = ready(b, url, len(does), PHONE)
    for page, button in zip(pages, does):
        page.evaluate('did.length = 0')
        at = page.locator(f'.chips [data-do="{button}"]').evaluate('b => { b.scrollIntoView({ inline: "center", behavior: "instant" }); const r = b.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2] }')
        page.touchscreen.tap(*at)
        page.wait_for_timeout(300)
        page.touchscreen.tap(*at)
    page.wait_for_timeout(3000)
    for page, what in zip(pages, does.values()):
        did = page.evaluate('did')
        check(f'phone, the button for {what} tapped twice: it begins once', did == [what] and not page.complaints, f'{did} {page.complaints[:3]}')
        page.context.close()
    for w, h in ((390, 844), (360, 740), (393, 659), (375, 667), (375, 629), (360, 640), (320, 568)):
        for game, button in (('rope', 8), ('catch', 9)):
            low = {}
            for way in ('button', 'card'):
                page = ready(b, url, 1, {**PHONE, 'viewport': dict(width=w, height=h)})[0]
                if way == 'card':
                    press(page, game)
                else:
                    page.click(f'.chips [data-do="{button}"]')
                page.wait_for_function('gaga.state.plays', timeout=20000)
                page.wait_for_timeout(1800)
                s = page.evaluate(BOXES)
                shot(page, f'games-{w}x{h}-{game}-{way}')
                low[way] = [s['ledge'], page.evaluate('Math.round(scrollY)')]
                over = page.evaluate(OVER, s['words'][-3:])
                check(f'{w} by {h}, {game} from the {way}: it leaves the download and the words under it alone', not over, f'{s["duck"]} {over}')
                check(f'{w} by {h}, {game} from the {way}: no complaints', not page.complaints, ' '.join(page.complaints[:3]))
                page.context.close()
            check(f'{w} by {h}, {game}: the card puts it where the button does', low['card'] == low['button'], f'{low}')


# Every scene of the cards for what they do together, one press after another, and what it does then.
DEEDS = {'gym': ['gym'], 'read': ['read'], 'hide': ['hide'], 'work': ['work'], 'bath': ['bath'], 'paint': ['belly'], 'rope': ['rope'], 'catch': ['catch'], 'stuck': ['stuck', 'feed', 'waits', 'stuck'], 'balk': ['rope', 'gym', 'read', 'catch']}
# From now on: how long after the press there is something to be seen of it, more than of a duck that only breathes; and for how long
# something solid was cut off by an edge of the window, once the page stands still.
WATCH = '''() => {
  const c = document.querySelector('canvas.duck'), stage = document.querySelector('.stage'), small = document.createElement('canvas')
  const draw = small.getContext('2d', { willReadFrequently: true })
  small.width = innerWidth >> 2
  small.height = innerHeight >> 2
  // All of its desktop, a point for every four pixels.
  const look = () => {
    const at = c.getBoundingClientRect(), s = stage.getBoundingClientRect()
    draw.clearRect(0, 0, small.width, small.height)
    draw.drawImage(c, (at.left - s.left) / 4, (at.top - s.top) / 4, at.width / 4, at.height / 4)
    return draw.getImageData(0, 0, small.width, small.height).data
  }
  const was = look(), all = was.filter((v, i) => i % 4 === 3 && v > 100).length
  clearInterval(window.watch?.timer)
  window.watch = { moved: null, cut: { left: 0, top: 0, right: 0 }, tips: { left: 0, top: 0, right: 0 }, presses: [], seen: {} }
  let pressed = null, last = 0
  addEventListener('click', () => { watch.presses.push(performance.now()); pressed ??= last = performance.now() }, { capture: true })
  watch.timer = setInterval(() => {
    if (pressed === null) return
    const is = look(), now = performance.now(), past = now - last
    last = now
    let n = 0
    for (let i = 0; i < is.length; i += 4) n += [0, 1, 2, 3].some(k => Math.abs(is[i + k] - was[i + k]) > 60)
    if (n > 0.1 * all) watch.moved ??= Math.round(now - pressed)
    // (On a busy computer the other pages take so long that this one comes to its end by itself, and there it lifts a wing.)
    if (now - pressed > 10000) return
    const at = c.getBoundingClientRect(), k = c.width / at.width
    if (stage.getBoundingClientRect().top < -1) return
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data, solid = (x, y) => d[(y * c.width + x) * 4 + 3] > 150
    const l = Math.max(0, Math.ceil(-at.left * k)), t = Math.max(0, Math.ceil(-at.top * k)), r = Math.min(c.width, Math.floor((innerWidth - at.left) * k)) - 1
    const over = { left: 0, top: 0, right: 0 }
    for (let y = 0; y < c.height; y++) { over.left += solid(l, y); over.right += solid(r, y) }
    for (let x = 0; x < c.width; x++) over.top += solid(x, t)
    // (The tip of a wing that is thrown up, or an end of the barbell, may swing past the edge.)
    // (While a busy computer does nothing at all the picture stands still, and that is not the fault of the duck.) The first one is kept.
    for (const e in over) if (over[e] > 4 * k) {
      const much = over[e] > 0.4 * gaga.state.unit * k ? 'cut' : 'tips'
      watch[much][e] += Math.round(Math.min(past, 160))
      watch.seen[much] ??= c.toDataURL()
    }
  }, 80)
}'''
# The middle of the small round cross, if it is to be seen and nothing else touches it: found by its shape, as people do.
CROSS = '''() => {
  const c = document.querySelector('canvas.duck'), at = c.getBoundingClientRect(), { width: w, height: h } = c, k = w / at.width, u = gaga.state.unit * k
  const d = c.getContext('2d').getImageData(0, 0, w, h).data, seen = new Uint8Array(w * h), solid = i => !seen[i] && d[i * 4 + 3] > 150
  for (let i = 0; i < seen.length; i++) if (solid(i)) {
    let [l, t, r, b, n] = [w, h, 0, 0, 0]
    const all = [i]
    for (seen[i] = 1; all.length;) {
      const j = all.pop(), x = j % w, y = (j - x) / w
      n++
      l = Math.min(l, x); t = Math.min(t, y); r = Math.max(r, x + 1); b = Math.max(b, y + 1)
      for (const m of [x && j - 1, x < w - 1 && j + 1, y && j - w, y < h - 1 && j + w]) if (m && solid(m)) { seen[m] = 1; all.push(m) }
    }
    const wide = r - l, high = b - t, middle = d[((t + b >> 1) * w + (l + r >> 1)) * 4]
    if (wide > 0.24 * u && wide < 0.7 * u && Math.abs(wide - high) < 0.04 * u && Math.abs(n / wide / high - Math.PI / 4) < 0.05 && middle < 170) return [at.left + (l + r) / 2 / k, at.top + (t + b) / 2 / k]
  }
  return null
}'''


def deeds(b, url):
    """What they do together, every scene of every card: before two seconds are over there is something to be seen of it, all of it is in the
    window, its cross ends it, and left alone it stands where it stood. Where people click or tap twice it is the same."""
    where = lambda page: page.evaluate('[gaga.state.x, gaga.state.y, gaga.state.unit]')
    homes = []
    for name, kind, again in (('desk', DESK, 0), ('phone', PHONE, 0), ('desk, clicked twice', DESK, 1), ('phone, tapped twice', PHONE, 220)):
        pages = dict(zip(DEEDS, ready(b, url, len(DEEDS), kind)))
        tap = lambda page, at: (page.touchscreen.tap if kind is PHONE else page.mouse.click)(*at)
        for turn in range(3 if again else 4):
            now = {card: (page, DEEDS[card][0 if again else turn]) for card, page in pages.items() if again or turn < len(DEEDS[card])}
            if not now:
                break
            for card, (page, _) in now.items():
                page.locator(f'[data-clip="{card}"] > button').evaluate('b => b.scrollIntoView({ block: "center", behavior: "instant" })')
            page.wait_for_timeout(1000)
            for card, (page, _) in now.items():
                if not turn and not again:
                    homes.append((name, card, page, where(page)))
                page.evaluate('did.length = 0')
                page.evaluate(WATCH)
                at = page.locator(f'[data-clip="{card}"] > button').evaluate('b => (r => [r.left + r.width / 2, r.top + r.height / 2])(b.getBoundingClientRect())')
                if again and kind is DESK:
                    page.mouse.dblclick(*at)
                    continue
                tap(page, at)
                if again:
                    page.wait_for_timeout(again)
                    tap(page, at)
            page.wait_for_timeout(2100)
            # (A busy computer may be so slow with the second press that it does not belong to the first one any more: that card has another
            # turn, and with the last one it has to do.)
            pair = 'watch.presses.length > 1 && watch.presses[1] - watch.presses[0] < 560'
            late = [card for card, (page, _) in now.items() if not page.evaluate(pair)] if again and turn < 2 else []
            now = {card: of for card, of in now.items() if card not in late}
            bad, crosses = {card: [] for card in now}, {}
            for card, (page, does) in now.items():
                shot(page, f'deeds-{name.replace(", ", "-").replace(" ", "-")}-{card}-{turn}')
                if not shown(page, does, 12):
                    bad[card].append(f'it does not do that, but {page.evaluate("gaga.act")}')
            page.wait_for_timeout(2000)
            for card, (page, does) in now.items():
                if does not in ('stuck', 'feed', 'waits') and not bad[card]:
                    if kind is PHONE and page.evaluate('getComputedStyle(document.querySelector(".doc")).visibility') != 'hidden':
                        bad[card].append('the report lies behind it')
                    if kind is DESK:
                        page.mouse.move(*page.evaluate('[gaga.state.x + 0.7 * gaga.state.unit, gaga.state.y - 1.9 * gaga.state.unit]'))
                    for _ in range(30):
                        page.wait_for_timeout(100)
                        if cross := page.evaluate(CROSS):
                            break
                    shot(page, f'deeds-{name.replace(", ", "-").replace(" ", "-")}-{card}-{turn}-cross')
                    crosses[card] = cross and [*map(round, cross)]
                    # (The chicks still roll up their rope.)
                    try:
                        tap(page, cross or (1, 1))
                        page.wait_for_function('!gaga.state.plays && !gaga.state.both', timeout=6000)
                    except Error:
                        bad[card].append('its cross does not end it')
                    if kind is DESK:
                        page.mouse.move(400, 300)
                moved, cut, tips, did, seen = page.evaluate('[watch.moved, watch.cut, watch.tips, did, watch.seen]')
                if moved is None or moved > 2000:
                    bad[card].append('for two seconds there is nothing to be seen of it')
                # (On a telephone the corn that has rolled off its table lies there with the tip of its husk at the edge.)
                if max(cut.values()) > 300 or max(tips.values()) > (6000 if kind is PHONE and does == 'work' else 1500):
                    bad[card].append('it is cut off')
                    for much, image in seen.items():
                        kept_as(f'deeds-{name.replace(", ", "-").replace(" ", "-")}-{card}-{turn}-{much}', image)
                if other := {*DEEDS[card]} - {does} & {*did}:
                    bad[card].append(f'another scene has come as well: {other}')
                bad[card] += page.complaints[:3]
                check(f'{name}, {card}, {does}: soon to be seen, all in the window, and with a way out', not bad[card], f'after {moved} ms; cut off for {cut} ms, the tip of something for {tips} ms; cross {crosses.get(card)}; {did} {bad[card] or ""}')
            if again:
                for page in pages.values():
                    page.context.close()
                pages = dict(zip(late, ready(b, url, len(late), kind)))
    # (It takes its time; and one step to the side, a quarter of a unit, is not worth the way: `home` in acts/walk.rs.)
    for name, card, page, (x, y, unit) in homes:
        try:
            page.wait_for_function(f'gaga.act === "idle" && Math.hypot(gaga.state.x - {x}, gaga.state.y - {y}) < 0.25 * {unit}', timeout=100000)
        except Error:
            pass
        at = where(page)
        check(f'{name}, {card}: left alone it stands where it stood', math.hypot(x - at[0], y - at[1]) < 0.25 * unit + 1, f'{x:.0f}, {y:.0f} -> {at[0]:.0f}, {at[1]:.0f}')
        page.context.close()
    # Only the clips in the window play, and none for people who want less motion. Every card has a name, and the clip in it none.
    for name, kind, calm in (('desk', DESK, 'no-preference'), ('phone', PHONE, 'no-preference'), ('desk, less motion', DESK, 'reduce')):
        page = visit(seeded(b, kept(70, 'talk 0\n'), reduced_motion=calm, **kind), url)
        page.locator('#deeds').evaluate('e => e.scrollIntoView({ behavior: "instant" })')
        page.wait_for_timeout(2500)
        plays, near, names = page.evaluate("""() => {
          const all = [...document.querySelectorAll('video')], name = v => v.dataset.clip
          const near = v => (r => r.bottom > -80 && r.top < innerHeight + 80)(v.getBoundingClientRect())
          const hidden = v => v.getAttribute('aria-hidden') === 'true' && v.poster
          return [all.filter(v => !v.paused).map(name), all.filter(near).map(name), all.every(hidden) && [...document.querySelectorAll('.deeds li')].map(e => e.querySelector('button').getAttribute('aria-label'))]
        }""")
        check(f'{name}: of the clips only those play that are in the window, and none for people who want less motion', near and plays == ([] if calm == 'reduce' else near), f'{plays} of {near}')
        check(f'{name}: every card has a name of its own', names and len(set(names)) == len(DEEDS) and all(n.endswith('：做一次看看') for n in names), f'{names}')
        page.context.close()
    signs(b, url)


def signs(b, url):
    turns(b, url)
    beneath(b, url)
    follows(b, url)
    sideways(b, url)
    clear(b, url)
    covers(b, url)


# A card for what they do together: does its clip play, is that as clear as ever (or the portrait that stands in for it), what does the
# sign over that say, and what is the button of the card called?
CARD = """card => {
  const li = document.querySelector(`[data-clip="${card}"]`), v = li.querySelector('video'), sign = li.querySelector('.sign')
  return [!!v && !v.paused, +(v ? getComputedStyle(v) : getComputedStyle(li, '::before')).opacity === 1, sign?.innerText.replace(/\\s/g, '') ?? '', li.querySelector('button').getAttribute('aria-label').split('：')[1]]
}"""
# So much room there is between the words of a card and its sign, and between the sign with its point and the edges of the card.
SIGN = """card => {
  const li = document.querySelector(`[data-clip="${card}"]`), sign = li.querySelector('.sign'), at = sign.getBoundingClientRect(), all = li.getBoundingClientRect()
  const point = getComputedStyle(sign, '::after'), up = +(point.display !== 'none' && point.borderLeftColor === 'rgba(0, 0, 0, 0)'), aside = +(point.display !== 'none' && !up)
  return [at.top - 11 * up - li.querySelector('p').getBoundingClientRect().bottom, at.left - all.left, all.right - at.right - 11 * aside, all.bottom - at.bottom].map(Math.round)
}"""


# What is there at the duck, once a card has taken people up to it.
WAYS = '[...document.querySelectorAll(".way button")].filter(b => b.offsetWidth).map(b => b.textContent)'


def turns(b, url):
    """While the duck does what a card shows, the clip in that rests and the card says where to look; and a game goes over the whole page, so
    all the clips rest then. Pressed once more the card ends it, and once again it begins anew."""
    again = lambda page, card: page.locator(f'[data-clip="{card}"] > button').evaluate('b => b.click()')
    playing = '[...document.querySelectorAll("video")].filter(v => !v.paused).map(v => v.dataset.clip)'
    for name, kind, there in (('desk', DESK, '它在那边。'), ('phone', PHONE, '它在上面。')):
        cards = {card: 'plays' if card in ('rope', 'catch') else 'both' for card in DEEDS if card not in ('stuck', 'balk')}
        for (card, on), page in zip(cards.items(), ready(b, url, len(cards), kind)):
            press(page, card)
            rolls = kind is DESK and page.locator(f'[data-clip="{card}"] video').count() > 0
            page.wait_for_function(f'gaga.state.{on}', timeout=20000)
            page.wait_for_timeout(700)
            game, rest = on == 'plays', [False, False]
            during, clips = page.evaluate(CARD, card), page.evaluate(playing)
            shot(page, f'turns-{name}-{card}')
            good = during == rest + [('' if game else there) + '再点一下，收工。', '收工'] and card not in clips and not (game and clips)
            check(f'{name}, {card}: its clip rests while the duck does it, and the card says where to look', good, f'{during}; there play {clips}')
            room = {}
            for w in (1000, 1024, 1366, 1920) if kind is DESK else (320, 344, 360):
                page.set_viewport_size({**kind['viewport'], 'width': w})
                page.wait_for_timeout(150)
                room[w] = page.evaluate(SIGN, card)
            page.set_viewport_size(kind['viewport'])
            page.wait_for_timeout(400)
            check(f'{name}, {card}: the sign hangs below the words and in the card, however narrow that is', all(min(r) >= 1 for r in room.values()), f'{room}')
            again(page, card)
            try:
                page.wait_for_function('!gaga.state.plays && !gaga.state.both', timeout=6000)
            except Error:
                pass
            page.wait_for_timeout(1200)
            after, over = page.evaluate(CARD, card), page.evaluate('!gaga.state.plays && !gaga.state.both')
            check(f'{name}, {card}: pressed once more, it is over, and the card is as it was', over and after == [rolls, True, '', '做一次看看'], f'{after}')
            page.evaluate('did.length = 0')
            again(page, card)
            check(f'{name}, {card}: and pressed again, it begins anew', shown(page, DEEDS[card][0], 8) and not page.complaints, f'{page.evaluate("did")} {page.complaints[:3]}')
            page.context.close()
    # Its little contrary ways. The first of them is played to its end in a window of any size, and there the next press brings the next one;
    # and the one that waits for a hand to move does not wait for that when people have asked to see it.
    for w, h, phone in ((390, 844, 1), (320, 568, 1), (1280, 800, 0), (1920, 1080, 0)):
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone)))[0]
        press(page, 'stuck')
        seen, began = shown(page, 'stuck', 6), time.time()
        page.wait_for_timeout(900)
        shot(page, f'turns-stuck-{w}x{h}')
        says = page.evaluate(CARD, 'stuck')
        page.wait_for_function('gaga.act !== "stuck"', timeout=30000)
        secs = time.time() - began
        check(f'{w} by {h}: the first of its contrary ways takes its time', seen and secs > 3 and says == [False, False, '它在上面。' if phone else '它在那边。', '做一次看看'], f'{secs:.1f} s; {says}')
        page.context.close()
    page = ready(b, url, 1, DESK)[0]
    page.wait_for_timeout(2500)
    sits = page.evaluate('gaga.perform("daily waits")')
    page.wait_for_timeout(7000)
    check('desk: it sits down to wait, and goes on by itself, however still the hand keeps', sits and 'waits' in page.evaluate('did') and page.evaluate('gaga.act') != 'waits', page.evaluate('gaga.act'))
    page.context.close()
    # It still says good evening, with a button beside that. Whoever asks for something then sees that and nothing else.
    for way in ('card', 'button'):
        page = visit(b.new_context(**DESK), url)
        page.wait_for_function('gaga.words', timeout=60000)
        page.wait_for_timeout(300)
        hello = page.evaluate('gaga.words')
        press(page, 'gym') if way == 'card' else page.click('.chips [data-do="160"]')
        page.wait_for_function('gaga.state.both', timeout=20000)
        page.wait_for_timeout(300)
        says = page.evaluate('gaga.words')
        shot(page, f'turns-hello-{way}')
        check(f'desk, asked to train by the {way} while it says hello: that is over then', hello and says != hello, f'{hello} -> {says}')
        page.context.close()
    # A card has taken people up. There a button takes them back to it; and another one brings its next scene, if it has several.
    for card, buttons in (('gym', ['回到刚才那张']), ('stuck', ['再来一出', '回到刚才那张']), ('flower', ['回到刚才那张'])):
        page = ready(b, url, 1, PHONE)[0]
        did = []
        way = lambda: page.evaluate(WAYS)
        was = way()
        press(page, card)
        seen = shown(page, CARDS[card], 8)
        page.wait_for_timeout(900)
        there = way()
        shot(page, f'turns-way-{card}')
        if len(buttons) > 1:
            page.evaluate('did.length = 0')
            at = page.locator('.again').evaluate('b => (r => [r.left + r.width / 2, r.top + r.height / 2])(b.getBoundingClientRect())')
            page.touchscreen.tap(*at)
            page.wait_for_timeout(200)
            page.touchscreen.tap(*at)
            seen = seen and shown(page, DEEDS[card][1], 6)
            page.wait_for_timeout(1000)
            did = page.evaluate('did')
            seen = seen and DEEDS[card][2] not in did
        page.locator('.there').tap()
        page.wait_for_timeout(1600)
        back = page.locator(f'li[data-clip="{card}"]').evaluate('e => (r => r.top >= 0 && r.bottom <= innerHeight)(e.getBoundingClientRect())')
        check(f'phone, {card}: up at the duck there is a way back to the card, and it is gone down there', seen and [was, there, way()] == [[], buttons, []] and back and not page.evaluate('gaga.state.both'), f'{was} {there} {way()} {back} {did}')
        page.context.close()
    # They choose something else up there: the button for the next scene of that card would cut it short, and is not there any more. The way
    # back stays. (The second scene of the first card is a meal.)
    for card, what, does, act in (('stuck', 'the rope', '.chips [data-do="8"]', 'rope'), ('balk', 'the gym', '.chips [data-do="160"]', 'gym'), ('stuck', 'the snacks out of its menu', None, 'catch')):
        page = ready(b, url, 1, PHONE)[0]
        press(page, card)
        # (On a busy computer the way up takes a while. What is tapped before that has come to rest, Playwright scrolls to by itself: no finger
        # does that, and the way back is gone then.)
        page.wait_for_function('!document.querySelector(".again").hidden && scrollY < 1', timeout=20000)
        page.wait_for_timeout(900)
        was = page.evaluate(WAYS)
        if does:
            # (The buttons for the way back stand first in that row: fingers push it along until they can reach the one that they want.)
            chip = page.locator(does)
            chip.evaluate('b => { const row = b.closest(".chips"); row.scrollTo({ left: row.scrollLeft + b.getBoundingClientRect().left - 180, behavior: "instant" }) }')
            page.wait_for_timeout(200)
            page.touchscreen.tap(*chip.evaluate('b => (r => [r.left + r.width / 2, r.top + r.height / 2])(b.getBoundingClientRect())'))
        else:
            page.locator('.more').tap()
            for text in ('一起玩', '接零食'):
                page.locator('.menu:not(.leaving) .panel:not([hidden]) button', has_text=text).first.click()
        page.wait_for_function(f'gaga.act === "{act}"', timeout=20000)
        page.wait_for_timeout(600)
        now = page.evaluate(WAYS)
        shot(page, f'turns-way-{card}-{act}')
        check(f'phone, {card}, and then {what}: no button up there would end that', [was, now] == [['再来一出', '回到刚才那张'], ['回到刚才那张']] and page.evaluate('gaga.act') == act, f'{was} {now}')
        page.context.close()


def beneath(b, url):
    """A game goes over the whole page, and with it over the cards. While they catch snacks nothing is to be pressed but what can be seen of
    that: the sign on its card ends it, and a card beside that begins what it shows, down to where the duck runs before them. (With a mouse
    as real as it gets.)"""
    place = """([card, sign]) => {
      const li = document.querySelector(`[data-clip="${card}"]`), r = (sign ? li.querySelector('.sign') : li).getBoundingClientRect(), s = gaga.state
      return [r.left + r.width / 2, sign ? r.top + r.height / 2 : Math.min(r.bottom - 16, document.querySelector('.stage').getBoundingClientRect().top + s.y - 2.5 * s.unit)]
    }"""
    for w, h in ((1280, 800), (1366, 768), (1440, 900), (1920, 1080)):
        for card, sign in (('catch', 1), ('catch', 0), ('stuck', 0), ('balk', 0)):
            page = ready(b, url, 1, dict(viewport=dict(width=w, height=h)))[0]
            press(page, 'catch')
            page.wait_for_function('gaga.state.plays && gaga.state.grips', timeout=20000)
            page.wait_for_timeout(3000)
            page.evaluate('did.length = 0')
            at = page.evaluate(place, [card, sign])
            page.mouse.move(*at, steps=8)
            page.wait_for_timeout(300)
            hand = page.evaluate('([x, y]) => getComputedStyle(document.elementFromPoint(x, y)).cursor', at)
            # (A snack may fly past just there: that is what is pressed then.)
            for presses in (1, 2, 3):
                page.mouse.down()
                page.wait_for_timeout(60)
                page.mouse.up()
                page.wait_for_timeout(700)
                if page.evaluate('!gaga.state.plays || !gaga.state.grips || did.length > 0'):
                    break
            heard = page.evaluate('!gaga.state.grips') if card == 'catch' else shown(page, DEEDS[card][0], 8)
            what = f'{card}, ' + ('its sign' if sign else 'low down')
            shot(page, f'beneath-{w}x{h}-{what.replace(", ", "-").replace(" ", "-")}')
            check(f'{w} by {h}, in the middle of the snacks, {what}: a real mouse presses it', heard and hand == 'pointer', f'at {[*map(round, at)]}, {presses} times; {hand}; {page.evaluate("did")}')
            page.context.close()


# The cards of what they do together that have their turn, each with what the sign on it says ("empty": there is one, without a word).
TURNS = """() => Object.fromEntries([...document.querySelectorAll('.deeds li.on')].map(li => {
  const sign = li.querySelector('.sign')
  return [li.dataset.clip, sign.offsetWidth ? sign.innerText.replace(/\\s/g, '') || 'empty' : '']
}))"""


def follows(b, url):
    """The sign goes where the duck is, whoever has sent it there. A line of its menu counts like the button on the bar: is there a card for
    it, that has its turn now and is the way out of it. As soon as the duck eats, goes to bed, hides or leaves, no card says that it is over
    there. And what it was saying goes with what it was doing."""
    def choose(page, *lines):
        if page.viewport_size['width'] < 900:
            page.locator('.more').tap()
        else:
            page.mouse.click(*page.evaluate('[gaga.state.x, gaga.state.y - 0.7 * gaga.state.unit]'), button='right')
        for text in lines:
            page.locator('.menu:not(.leaving) .panel:not([hidden]) button', has_text=text).first.click()

    def begun(page, card):
        press(page, card)
        page.wait_for_function('gaga.state.both', timeout=20000)
        page.wait_for_timeout(900)

    for name, kind, there in (('desk', DESK, '它在那边。'), ('phone', PHONE, '它在上面。')):
        for before, lines, card in (('gym', ['读书'], 'read'), (None, ['健身'], 'gym'), (None, ['一起做', '捉迷藏'], 'hide')):
            page = ready(b, url, 1, kind)[0]
            if before:
                begun(page, before)
            choose(page, *lines)
            went = shown(page, DEEDS[card][0], 8)
            page.wait_for_timeout(300)
            turn = page.evaluate(TURNS)
            shot(page, f'follows-{name}-{before}-{card}')
            # (Pressed as soon as that it would count as a second click.)
            page.wait_for_timeout(600)
            press(page, card)
            page.wait_for_timeout(500)
            after = page.evaluate(TURNS)
            # (It only lives while somebody can see it. On a telephone it is out of sight down there, and clears away as soon as they look.)
            page.evaluate('scrollTo({ top: 0, behavior: "instant" })')
            try:
                page.wait_for_function('!gaga.state.both', timeout=3000)
                over = True
            except Error:
                over = False
            check(f'{name}, {before or "nothing"}, and then {lines[-1]} out of its menu: that card has the sign, and pressed it is over', went and turn == {card: there + '再点一下，收工。'} and over and not after and not page.complaints, f'{turn} {after} {page.evaluate("did")} {page.complaints[:3]}')
            page.context.close()
        chip = lambda text: lambda page: page.locator('.chips button', has_text=text).first.click()
        ways = {'a meal': chip('喂玉米'), 'bed': chip('天黑了'), 'hidden': lambda page: page.click('.peek'), 'sent away': lambda page: choose(page, '退出')}
        for (what, does), page in zip(ways.items(), ready(b, url, len(ways), kind)):
            begun(page, 'gym')
            was = page.evaluate(TURNS)
            does(page)
            page.wait_for_function('gaga.act !== "gym"', timeout=5000)
            page.wait_for_timeout(250)
            now = page.evaluate(TURNS)
            shot(page, f'follows-{name}-{what.replace(" ", "-")}')
            page.wait_for_timeout(1500)
            check(f'{name}, in the middle of its gym, {what}: no card says any more that it is there', [*was] == ['gym'] and not now and not page.evaluate(TURNS), f'{was} {now}')
            page.context.close()
    # A game out of one of its contrary ways, which has no way out and says so little that a game leaves nothing of that.
    page = ready(b, url, 1, DESK)[0]
    press(page, 'stuck')
    shown(page, 'stuck', 6)
    page.wait_for_timeout(500)
    choose(page, '一起玩', '跳绳')
    page.wait_for_function('gaga.state.plays', timeout=20000)
    page.wait_for_timeout(500)
    turn = page.evaluate(TURNS)
    shot(page, 'follows-desk-stuck-rope')
    check('desk, a game in the middle of its sulking: that card has the sign, and none is empty', turn == {'rope': '再点一下，收工。'}, f'{turn}')
    page.context.close()
    asks = {'read': lambda page: press(page, 'read'), 'rope': lambda page: page.click('.chips [data-do="8"]'), 'feed': lambda page: page.click('.chips [data-do="40"]'), 'work': lambda page: choose(page, '一起做', '上班')}
    for (then, does), page in zip(asks.items(), ready(b, url, len(asks), DESK)):
        press(page, 'gym')
        page.wait_for_function('gaga.state.both && gaga.words', timeout=30000)
        page.evaluate('window.old = gaga.words')
        does(page)
        page.wait_for_function('gaga.act !== "gym"', timeout=5000)
        page.wait_for_timeout(400)
        old, now = page.evaluate('[old, gaga.words]')
        shot(page, f'follows-desk-words-{then}')
        check(f'desk, asked for something else ({then}) while it talks about its gym: that is not heard of any more', old != now, f'{old} -> {now}')
        page.context.close()


# So much of the duck, or of what it holds, lies over the words and the buttons beside it (pixels of the page).
OVER = '''() => {
  const c = document.querySelector('canvas.duck'), a = c.getBoundingClientRect(), k = c.width / a.width, all = {}
  for (const e of document.querySelectorAll('.hello h1 > span, .hello .who, .hello .cta, .hello .send, .hello .fine')) {
    const text = document.createRange()
    text.selectNodeContents(e)
    const b = (e.matches('.cta, .send') ? e : text).getBoundingClientRect(), l = Math.max(a.left, b.left), t = Math.max(a.top, b.top), wide = Math.min(a.right, b.right) - l, high = Math.min(a.bottom, b.bottom) - t
    if (!b.width || wide < 1 || high < 1) continue
    const d = c.getContext('2d').getImageData((l - a.left) * k, (t - a.top) * k, wide * k, high * k).data
    let n = 0
    for (let i = 3; i < d.length; i += 4) n += d[i] > 100
    if (n) all[e.textContent.trim().slice(0, 6)] = Math.round(n / k / k)
  }
  return all
}'''


def sideways(b, url):
    """People turn their telephone round in the middle of something: also then nothing of that lies over the words. The duck stands where it
    would if they had held it like that from the beginning; and held upright again it stands where it stood."""
    across = lambda page: page.evaluate('+(gaga.state.x / innerWidth).toFixed(2)')
    upright, lying = PHONE['viewport'], dict(width=844, height=390)
    for card in (None, 'paint', 'gym', 'bath'):
        page = ready(b, url, 1, PHONE)[0]
        if card:
            press(page, card)
            page.wait_for_function('gaga.state.both', timeout=20000)
            page.wait_for_timeout(4000)
        was = across(page)
        page.set_viewport_size(lying)
        page.wait_for_timeout(1500)
        page.evaluate('scrollTo({ top: 0, behavior: "instant" })')
        page.wait_for_timeout(300)
        turned, over = across(page), page.evaluate(OVER)
        shot(page, f'sideways-{card or "alone"}')
        page.set_viewport_size(upright)
        page.wait_for_timeout(1500)
        back, there = across(page), page.evaluate('gaga.state.both') if card else 1
        good = not over and there and (card or [was, turned, back] == [0.66, 0.74, 0.66])
        check(f'phone, turned on its side, {card or "nobody plays"}: it covers no word and no button', good and not page.complaints, f'{over}; from {was} to {turned} and back to {back} {page.complaints[:3]}')
        page.context.close()


# How long in all something of the duck, or of what it says, lay on the button for the download: more than the round end of a bubble that
# touches its corner. (It may jump past it.)
LIES = '''() => {
  const c = document.querySelector('canvas.duck'), button = document.querySelector('.hello .cta')
  window.lies = 0
  let last = performance.now()
  const look = () => {
    requestAnimationFrame(look)
    const now = performance.now(), past = now - last, a = c.getBoundingClientRect(), b = button.getBoundingClientRect(), k = c.width / a.width
    last = now
    const l = Math.max(a.left, b.left), t = Math.max(a.top, b.top), wide = Math.min(a.right, b.right) - l, high = Math.min(a.bottom, b.bottom) - t
    if (!gaga.state.both || wide < 1 || high < 1) return
    const d = c.getContext('2d').getImageData((l - a.left) * k, (t - a.top) * k, wide * k, high * k).data
    let n = 0
    for (let i = 3; i < d.length; i += 4) n += d[i] > 100
    if (n > 500 * k * k) lies += past
  }
  look()
}'''


def covers(b, url):
    """The tub for its bath stands nearer to us than the duck, and hangs over the bar at first: the buttons there are pressed all the same.
    And on a telephone nothing that it says while they do something together lies on the button for the download."""
    for name, kind, what in (('desk', DESK, '.peek'), ('phone', PHONE, '.there'), ('phone', PHONE, '.chips [data-do="40"]'), ('phone', PHONE, '.chips [data-do="160"]')):
        page = ready(b, url, 1, kind)[0]
        press(page, 'bath')
        page.wait_for_function('gaga.state.both', timeout=20000)
        page.wait_for_timeout(1700)
        at = page.locator(what).evaluate('b => (r => [r.left + r.width / 2, r.top + r.height / 2])(b.getBoundingClientRect())')
        shot(page, f'covers-{name}-{what.split()[-1].strip(".[]").replace(chr(34), "")}')
        page.touchscreen.tap(*at) if kind is PHONE else page.mouse.click(*at)
        page.wait_for_timeout(1000)
        act = page.evaluate('gaga.act')
        check(f'{name}, {what}: with the tub over it, it is pressed all the same', act != 'bath' and (what != '.there' or page.evaluate('scrollY') > 400), act)
        page.context.close()
    for w, h in ((390, 844), (390, 664), (375, 548), (360, 560), (320, 568)):
        some = ('bath', 'read', 'gym')
        pages = dict(zip(some, ready(b, url, len(some), {**PHONE, 'viewport': dict(width=w, height=h)})))
        for card, page in pages.items():
            press(page, card)
            page.wait_for_function('gaga.state.both', timeout=20000)
            # (What it was saying when it was asked is over by then, and the page has made room.)
            page.wait_for_timeout(600)
            page.evaluate(LIES)
        page.wait_for_timeout(11000)
        for card, page in pages.items():
            lies = page.evaluate('lies')
            shot(page, f'covers-{w}x{h}-{card}')
            check(f'{w} by {h}, {card}: the button for the download can be read all the time', lies < 700, f'covered for {lies:.0f} ms')
            page.context.close()


def clear(b, url):
    """Whatever they do together, there is nothing below its cross that can be pressed, on telephones of all sizes; and afterwards all is
    there."""
    buttons = """() => [...document.querySelectorAll('.hello .cta, .hello .send')].filter(e => e.offsetWidth && getComputedStyle(e).visibility === 'visible')
      .map(e => (r => [r.left, r.top, r.right, r.bottom].map(Math.round))(e.getBoundingClientRect()))"""
    cards = ('gym', 'read', 'hide', 'work', 'bath')
    for w, h in ((375, 548), (375, 553), (375, 580), (375, 600), (375, 619), (375, 629), (320, 568), (320, 600), (360, 560), (360, 616), (360, 640), (387, 600), (390, 600), (390, 664)):
        pages = dict(zip(cards, ready(b, url, len(cards), {**PHONE, 'viewport': dict(width=w, height=h)})))
        was = {card: page.evaluate(buttons) for card, page in pages.items()}
        for card, page in pages.items():
            press(page, card)
        for card, page in pages.items():
            page.wait_for_function('gaga.state.both', timeout=20000)
            for _ in range(60):
                page.wait_for_timeout(100)
                if cross := page.evaluate(CROSS):
                    break
            page.wait_for_timeout(400)
            cross, now = page.evaluate(CROSS) or cross, page.evaluate(buttons)
            shot(page, f'clear-{w}x{h}-{card}')
            # So far from its middle fingers still mean the cross.
            over = cross and [r for r in now if r[0] - 14 < cross[0] < r[2] + 14 and r[1] - 14 < cross[1] < r[3] + 14]
            page.touchscreen.tap(*cross or (1, 1))
            page.wait_for_timeout(1500)
            after, ended = page.evaluate(buttons), page.evaluate('!gaga.state.both')
            check(f'{w} by {h}, {card}: its cross lies over no button and ends it, and all of them are there afterwards', cross and not over and ended and after == was[card], f'cross {cross and [*map(round, cross)]}, {len(now)} of {len(was[card])}: {now}, {len(after)} afterwards')
            page.context.close()


def small(b, url):
    """The bar of a small computer has room for all of its buttons, whatever it says there, and no word on it is squeezed in a window of
    any size; the one for New Year's Eve is there in December only; and a game leaves the line about the download alone, as does what the
    page tells in a low window."""
    fits = """() => {
      const row = document.querySelector('.chips'), all = [...row.querySelectorAll('button')].filter(b => b.offsetWidth)
      return [all.at(-1).textContent, Math.round(row.getBoundingClientRect().right - all.at(-1).getBoundingClientRect().right)]
    }"""
    for w, h in ((1280, 800), (1280, 720), (1366, 768), (1440, 900), (1920, 1080)):
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h)))[0]
        room = {}
        for state, does, there in (('up', None, 'true'), ('hidden', 1, 'gaga.state.hidden'), ('later', 100, '!gaga.state.hidden && gaga.state.ahead'), ('later and hidden', 1, 'gaga.state.hidden'), ('asleep', 102, 'gaga.state.asleep')):
            if does:
                if page.evaluate('gaga.state.hidden'):
                    page.evaluate('gaga.command(4)')
                    page.wait_for_function('!gaga.state.hidden && gaga.act === "idle"', timeout=60000)
                page.evaluate(f'gaga.command({does})')
            page.wait_for_function(there, timeout=60000)
            page.wait_for_timeout(500)
            room[state] = page.evaluate(fits)
            shot(page, f'small-{w}x{h}-{state.replace(" ", "-")}')
        check(f'{w} by {h}: the last button of the bar is whole, whatever stands there', all(r >= 0 for _, r in room.values()), f'{room}')
        page.context.close()
    # Where there is not enough room the row goes on to the side, up to its last button, and the page does not.
    page = ready(b, url, 1, DESK)[0]
    for w, h in ((900, 600), (1024, 768), (1099, 800), (1100, 800), (1280, 800), (1366, 768), (1440, 900), (1920, 1080), (390, 844), (320, 568), (844, 390)):
        page.set_viewport_size(dict(width=w, height=h))
        page.wait_for_timeout(300)
        high, last, right, out = page.evaluate("""() => {
          const row = document.querySelector('.chips'), all = [...row.querySelectorAll('button, em')].filter(b => b.offsetWidth)
          row.scrollLeft = 1e5
          const s = [all.map(b => b.offsetHeight), all.at(-1).getBoundingClientRect().right, row.getBoundingClientRect().right, document.documentElement.scrollWidth - innerWidth]
          row.scrollLeft = 0
          return s
        }""")
        check(f'{w} by {h}: every button of the bar is one line high and can be reached, and the page does not scroll sideways', max(high) <= 44 and last <= right + 1 and out <= 0, f'{sorted(set(high))} {last:.0f} of {right:.0f} {out}')
    there = []
    for day in ('2027-11-29', '2027-12-02', '2027-12-30', '2028-01-02'):
        page.clock.set_fixed_time(f'{day}T12:00')
        page.reload()
        there.append(page.evaluate('!document.querySelector(".eve").hidden'))
    check('the button for New Year\'s Eve is there in December only', there == [False, True, True, False], f'{there}')
    page.context.close()
    for w, h in ((1280, 720), (1366, 650), (1440, 780), (1440, 900), (1535, 730), (1600, 900)):
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h)))[0]
        page.click('.chips [data-do="9"]')
        page.wait_for_function('gaga.state.plays', timeout=20000)
        page.wait_for_timeout(2500)
        fine = 'getComputedStyle(document.querySelector(".hello .fine")).visibility'
        during = page.evaluate(fine)
        shot(page, f'small-{w}x{h}-catch')
        page.keyboard.press('Escape')
        page.wait_for_function('!gaga.state.plays', timeout=20000)
        page.wait_for_timeout(500)
        check(f'{w} by {h}, the snacks: the line about the download makes room, and is back afterwards', (during, page.evaluate(fine)) == ('hidden', 'visible'), during)
        page.context.close()
    for w, h in ((1280, 625), (1280, 720), (1366, 600), (1366, 650), (1440, 650), (1535, 640)):
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h)))[0]
        page.click('.chips [data-do="103"]')
        page.wait_for_selector('.toast.up')
        page.wait_for_timeout(700)
        shot(page, f'small-{w}x{h}-told')
        l, t, r, foot = page.evaluate("(r => [r.left, r.top, r.right, r.bottom].map(Math.round))(document.querySelector('.toast').getBoundingClientRect())")
        over = [o for o in page.evaluate(BOXES)['words'] if o[0] < r and o[2] > l and o[1] < foot and o[3] > t]
        check(f'{w} by {h}: what the page tells about the clock lies over no word', not over, f'{[l, t, r, foot]} {over or ""}')
        page.context.close()


# The first three pictures that the browser makes, before anything has been fetched but the page itself and its styles.
EARLY = """
window.early = []
const look = () => {
  const time = document.querySelector('time')
  if (time?.nextElementSibling || document.querySelector('.tray')) early.push([document.documentElement.dataset.sky, time.textContent, document.querySelector('meta[name="theme-color"]').content])
  if (early.length < 3) requestAnimationFrame(look)
}
requestAnimationFrame(look)
"""


# How wide its egg is, by the style sheet alone at first, and whenever that changes.
EGGS = """
window.eggs = []
const look = () => {
  const e = document.querySelector('.egg')
  if (e && getComputedStyle(e).position === 'absolute' && eggs.at(-1) !== e.offsetWidth) eggs.push(e.offsetWidth)
  requestAnimationFrame(look)
}
requestAnimationFrame(look)
"""


def first(b, url):
    """The first pictures of the page, with a slow line and with one that breaks."""
    for name, kind in (('desk', DESK), ('phone', PHONE)):
        for hour, sky in ((23, 'night'), (12, 'day'), (18, 'dusk')):
            # Somewhere it is that late just now.
            ahead = (hour - time.gmtime().tm_hour + 11) % 24 - 11
            c = b.new_context(timezone_id=f'Etc/GMT{-ahead:+d}', **kind)
            c.add_init_script(EARLY)
            page = c.new_page()
            page.complaints = []
            page.on('pageerror', lambda e: page.complaints.append(f'{e}'))
            page.route('**/page.js', lambda r: (time.sleep(0.6), r.continue_()))
            page.route('**/gaga.wasm', lambda r: (time.sleep(1.5), r.continue_()) if hour != 18 else r.abort())
            # (A minute may be over while the page is coming.)
            clock = lambda: page.evaluate('(d => `${d.getHours()}:${String(d.getMinutes()).padStart(2, "0")}`)(new Date)')
            was = clock()
            page.goto(url)
            page.wait_for_function('early.length > 2')
            now = clock()
            early = page.evaluate('early')
            what = f'{name}, at {now}:'
            check(f'{what} the first pictures have its colours and its time', all(e[0] == sky and e[1] in (was, now) for e in early) and len({e[2] for e in early}) == 1, f'{early}')
            # The egg without its rocking: as it is laid out. (Before the picture is taken: by then it may have hatched.)
            egg = page.evaluate("""() => {
              const e = document.querySelector('.egg'), r = e.getBoundingClientRect()
              return { x: r.left + r.width / 2, foot: r.bottom, wide: r.width, high: e.offsetHeight }
            }""")
            shot(page, f'first-{name}-{hour}')
            if hour == 18:
                page.wait_for_selector('.broken', state='attached')
                page.wait_for_timeout(300)
                check(f'{what} when it cannot be fetched, too', page.evaluate('document.querySelector("time").textContent') in (was, now, clock()))
            else:
                page.wait_for_selector('.stage[data-duck="here"]')
                s = page.evaluate('({ ...gaga.state })')
                u = s['unit']
                good = abs(egg['x'] - s['x']) < 3 and abs(egg['foot'] - s['y']) < 3 and abs(egg['wide'] / u - 1.24) < 0.03 and abs(egg['high'] / u - 1.5) < 0.04
                check(f'{what} the egg is as big as its own one and lies where it stands', good, f'{egg} {s["x"]:.0f} {s["y"]:.0f} {u:.0f}')
                page.wait_for_timeout(700)
                check(f'{what} nothing is left of the egg', page.evaluate('!document.querySelector(".egg")'))
            check(f'{what} no complaints', hour == 18 or not page.complaints, ' '.join(page.complaints[:3]))
            c.close()
    # On telephones of all sizes the egg does not swell when the script comes.
    for w, h in ((390, 664), (393, 659), (414, 719), (428, 746), (412, 732), (390, 844), (360, 740), (375, 629), (375, 667), (360, 640), (320, 568), (360, 616), (387, 639), (390, 579), (390, 580)):
        c = b.new_context(**{**PHONE, 'viewport': dict(width=w, height=h)})
        c.add_init_script(EGGS)
        page = c.new_page()
        page.route('**/page.js', lambda r: (time.sleep(0.6), r.continue_()))
        page.goto(url)
        page.wait_for_selector('.stage[data-duck="here"]')
        eggs = page.evaluate('eggs')
        check(f'{w} by {h}: the egg stays as big as it is', max(eggs) - min(eggs) <= 0.02 * min(eggs) + 1, f'{eggs}')
        c.close()
    # Whoever has a mouse is not told what to do on a telephone. That line is missing in the style sheet's sum as well.
    for w, h in ((360, 740), (700, 900), (853, 533), (853, 800)):
        c = b.new_context(viewport=dict(width=w, height=h))
        c.add_init_script(EGGS)
        page = c.new_page()
        page.route('**/page.js', lambda r: (time.sleep(0.6), r.continue_()))
        page.goto(url)
        page.wait_for_selector('.stage[data-duck="here"]')
        eggs, told = page.evaluate('eggs'), page.locator('.on-phone').is_visible()
        shot(page, f'first-mouse-{w}x{h}')
        check(f'{w} by {h}, with a mouse: the egg stays as big as it is, and nobody speaks of a telephone', max(eggs) - min(eggs) <= 0.02 * min(eggs) + 1 and not told, f'{eggs}')
        c.close()


def keys(b, url):
    """With nothing but a keyboard: into a game and out of it again. Esc puts away what lies on top, one after another."""
    over = 'gaga.state.plays === 0'
    page = ready(b, url, 1, DESK)[0]
    for _ in range(40):
        page.keyboard.press('Tab')
        if page.evaluate('document.activeElement.dataset.do') == '8':
            break
    page.keyboard.press('Enter')
    page.wait_for_function('gaga.state.plays', timeout=20000)
    page.wait_for_timeout(1500)
    for _ in range(4):
        page.keyboard.press('Space')
        page.wait_for_timeout(700)
    shot(page, 'keys-rope')
    best = page.evaluate('gaga.state.mood')
    page.keyboard.press('Escape')
    try:
        page.wait_for_function(over, timeout=4000)
        ended = True
    except Error:
        ended = False
    page.wait_for_timeout(300)
    shot(page, 'keys-after')
    at = page.evaluate('[document.activeElement.dataset.do, gaga.act, gaga.state.mood]')
    check('keys: Tab to the rope, Enter, a few jumps, Esc: it is over, and they are back on the button', ended and at[0] == '8' and at[2] >= best, f'{at}')
    page.context.close()

    # The same from its card, further down the page.
    page = ready(b, url, 1, DESK)[0]
    card = page.locator('[data-clip="rope"] > button')
    card.evaluate('b => { window.pressed = 0; b.addEventListener("click", () => pressed++); b.focus() }')
    page.keyboard.press('Enter')
    page.wait_for_function('gaga.state.plays', timeout=20000)
    page.wait_for_timeout(1500)
    for _ in range(4):
        page.keyboard.press('Space')
        page.wait_for_timeout(700)
    shot(page, 'keys-card')
    at = page.evaluate('[pressed, gaga.state.plays, document.activeElement === gaga.canvas]')
    page.keyboard.press('Escape')
    at_once = card.evaluate('b => document.activeElement === b')
    page.wait_for_timeout(4000)
    back = at_once and card.evaluate('b => document.activeElement === b && gaga.state.plays === 0')
    check('keys: the rope from its card: the space bar jumps, and does not press the card again', at[0] == 1 and at[1] and at[2] and back, f'{at} {back}')
    page.context.close()

    # They are back on their card with the Esc itself, and whoever has only keys goes on from there: to the next card at once, or once more
    # into the game. And Tab leads out of the game in the same way.
    page = ready(b, url, 1, DESK)[0]
    on = lambda: page.evaluate('document.activeElement.parentNode.dataset?.clip')
    card = page.locator('[data-clip="rope"] > button')
    card.evaluate('b => { window.pressed = 0; b.addEventListener("click", () => pressed++); b.focus() }')
    page.keyboard.press('Enter')
    page.wait_for_function('gaga.state.plays', timeout=20000)
    page.wait_for_timeout(1500)
    page.keyboard.press('Escape')
    first = on()
    page.wait_for_timeout(300)
    page.keyboard.press('Enter')
    page.wait_for_timeout(2500)
    page.keyboard.press('Space')
    page.wait_for_timeout(500)
    at = page.evaluate('[pressed, gaga.state.plays, document.activeElement === gaga.canvas]')
    check('keys: Esc, and Enter while they still roll up the rope: it begins anew, and the space bar jumps', first == 'rope' and at[0] == 2 and at[1] and at[2], f'{first} {at}')
    page.keyboard.press('Escape')
    page.keyboard.press('Tab')
    then = on()
    page.wait_for_timeout(4000)
    check('keys: Esc and Tab, one right after the other: they are on the next card, and stay there', then == on() == 'catch', f'{then} {on()}')
    card.evaluate('b => b.focus()')
    page.keyboard.press('Enter')
    page.wait_for_function('gaga.state.plays && document.activeElement === gaga.canvas', timeout=20000)
    page.wait_for_timeout(500)
    page.keyboard.press('Tab')
    check('keys: Tab in the middle of the game leads to the next card as well', on() == 'catch' and not page.complaints, f'{on()} {page.complaints[:3]}')
    page.context.close()

    # The cards for what they do together come one after another. In one it talks back first: also then the space bar jumps, once there
    # is a rope. And Esc puts the barbell away.
    page = ready(b, url, 1, DESK)[0]
    on = lambda: page.evaluate('document.activeElement.parentNode.dataset.clip')
    page.locator('[data-clip="edge"] > button').evaluate('b => b.focus()')
    way = []
    for _ in DEEDS:
        page.keyboard.press('Tab')
        way.append(on())
    check('keys: Tab goes through all the cards for what they do together', way == [*DEEDS], f'{way}')
    page.keyboard.press('Enter')
    page.wait_for_function('gaga.state.plays', timeout=20000)
    page.wait_for_timeout(1500)
    page.keyboard.press('Space')
    page.wait_for_timeout(300)
    at = page.evaluate('[did, gaga.act, document.activeElement === gaga.canvas]')
    page.keyboard.press('Escape')
    page.wait_for_function('gaga.act === "idle"', timeout=20000)
    page.wait_for_timeout(300)
    check('keys: it talks back, and then the space bar jumps; Esc, and they are back on the card', 'balk' in at[0] and at[1:] == ['rope', True] and on() == 'balk', f'{at} {on()}')
    page.locator('[data-clip="gym"] > button').evaluate('b => b.focus()')
    page.keyboard.press('Enter')
    page.wait_for_function('gaga.state.both', timeout=20000)
    page.wait_for_timeout(1500)
    page.keyboard.press('Escape')
    page.wait_for_timeout(1000)
    at = page.evaluate('[gaga.act, gaga.state.both]')
    check('keys: Esc puts the barbell away', at == ['idle', 0] and on() == 'gym' and not page.complaints, f'{at} {on()} {page.complaints[:3]}')
    # And so with the other cards, when they change their mind at once: Enter, and Esc as soon as it has begun.
    for card in (card for card in DEEDS if card not in ('rope', 'catch', 'stuck', 'balk')):
        page.locator(f'[data-clip="{card}"] > button').evaluate('b => b.focus()')
        page.keyboard.press('Enter')
        page.wait_for_function('gaga.state.both', timeout=20000)
        page.keyboard.press('Escape')
        page.wait_for_timeout(2000)
        at = page.evaluate('[gaga.state.both, gaga.act]')
        page.wait_for_function('gaga.act === "idle"', timeout=20000)
        check(f'keys: Enter on the card {card} and Esc at once: it is over, and they are still on that card', at[0] == 0 and on() == card and not page.complaints, f'{at} {on()} {page.complaints[:3]}')
    page.context.close()

    page = ready(b, url, 1, DESK)[0]
    page.click('.chips [data-do="9"]')
    page.wait_for_function('gaga.state.plays', timeout=20000)
    page.wait_for_timeout(800)
    x, y = page.evaluate('[gaga.state.x, gaga.state.y - 0.9 * gaga.state.unit]')
    page.mouse.click(x, y, button='right')
    page.wait_for_selector('.panel', timeout=5000)
    page.keyboard.press('Escape')
    page.wait_for_selector('.menu', state='detached', timeout=5000)
    page.wait_for_timeout(1200)
    check('keys: in a game Esc closes the menu first, and only that', page.evaluate('gaga.state.plays') > 0)
    page.keyboard.press('Escape')
    page.wait_for_timeout(3000)
    check('keys: the next Esc ends the game', page.evaluate(over), f'{page.evaluate("gaga.act")}')
    page.click('.max')
    page.wait_for_selector('.doc.full')
    page.keyboard.press('Escape')
    check('keys: Esc leaves the report', page.evaluate('!document.querySelector(".doc.full")'))
    page.keyboard.press('Escape')
    page.wait_for_timeout(500)
    check('keys: where there is no game Esc does nothing', page.evaluate(f'gaga.here && gaga.state.away < 0 && {over}') and not page.complaints, ' '.join(page.complaints[:3]))
    page.context.close()

    # What they do together has its cross as well, and the pointer may be anywhere. Esc is heard at any time, also before that cross has come
    # out; but nothing ends before that would have (a second after it has begun: stop.rs).
    page = ready(b, url, 1, DESK, 'sass 0\n')[0]
    page.mouse.move(40, 40)
    for after in (0, 500, 2000, 7000):
        took = {}
        for deed in range(160, 166):    # menu.rs
            page.evaluate(f'gaga.command({deed})')
            page.wait_for_function('gaga.state.both', timeout=20000)
            page.wait_for_timeout(after)
            page.keyboard.press('Escape')
            since = time.time()
            try:
                page.wait_for_function('!gaga.state.both', timeout=5000)
            except Error:
                pass
            took[deed] = round(time.time() - since, 1)
        check(f'keys: Esc ends each of the things that they do together, {after / 1000:g} s after it has begun', max(took.values()) < (1.7 if after < 1000 else 1) and not page.complaints, f'over after {took} s {page.complaints[:3]}')
    page.context.close()
    rings(b, url)


def rings(b, url):
    # Whatever they are at has a ring round it, and no row or card cuts off any of that. On the buttons of the bar it can be told from their
    # faces in every sky, also from those that are there only now and then: the way back to a card, and one pressed before the duck was out.
    for name, kind in (('1280 wide', DESK), ('1366 wide', dict(viewport=dict(width=1366, height=768))), ('a telephone', PHONE), ('a telephone held sideways', dict(PHONE, viewport=dict(width=844, height=390)))):
        page = ready(b, url, 1, kind)[0]
        page.keyboard.press('Tab')
        page.evaluate("""() => {
          const way = document.querySelector('.way'), stays = () => { if (way.hidden) way.hidden = false }
          stays()
          new MutationObserver(stays).observe(way, { attributes: true })
          document.querySelector('.chips [data-do="160"]').classList.add('heard')
        }""")
        cut, _, n = page.evaluate(RINGS, '')
        check(f'keys, {name}: the ring round whatever they are at is whole', n > 50 and not cut, f'{n} places {cut or ""}')
        for sky in ('day', 'dusk', 'night'):
            page.evaluate('sky => { document.documentElement.dataset.sky = sky }', sky)
            page.wait_for_timeout(1600)     # The bar takes its time over a new colour.
            _, pale, n = page.evaluate(RINGS, '.chips')
            check(f'keys, {name}, {sky}: and on the bar it stands out from every button', n > 9 and not pale, f'{n} buttons {pale or ""}')
            page.locator('.chips [data-do="161"]').evaluate('e => e.focus()')
            shot(page, f'keys-ring-{name.replace(" ", "-")}-{sky}')
        page.context.close()

    # And the Tab key by itself brings all of each button of the bar into sight, there and back; nobody has scrolled the row for it.
    for name, kind in (('a narrow window', dict(viewport=dict(width=390, height=844))), ('a window of 600', dict(viewport=dict(width=600, height=800))), ('a telephone held sideways', dict(PHONE, viewport=dict(width=844, height=390)))):
        page = ready(b, url, 1, kind)[0]
        for key in ('Tab', 'Shift+Tab'):
            been = {}
            for _ in range(80):
                page.keyboard.press(key)
                page.wait_for_timeout(80)
                at = page.evaluate(BEYOND)
                if not at and been:
                    break
                been.update([at] if at else [])
            check(f'keys, {name}: {key} shows all of each button of the bar', len(been) > 9 and max(been.values()) <= 0, f'{been}')
        page.context.close()


# The button of the bar that the keyboard is at, and how many pixels of its ring lie beyond the row (0 or less: none). Nothing: it is somewhere else.
BEYOND = """() => {
  const e = document.activeElement, row = e.closest('.chips')
  if (!row) return null
  const s = getComputedStyle(e), far = Math.max(0, parseFloat(s.outlineOffset) + parseFloat(s.outlineWidth)), r = e.getBoundingClientRect(), q = row.getBoundingClientRect()
  return [e.textContent.trim(), Math.round(Math.max(q.left - r.left, r.right - q.right, r.left < 0 ? -r.left : -99, r.right - innerWidth) + far)]
}"""


# Goes to everything inside of this that the keyboard can go to. Of which rings something is cut off, by whom and how many pixels; which
# can hardly be told from what they lie on (less than 3 to 1, as the rules for pages that everybody can use count it); and how many there are.
RINGS = """async inside => {
  const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true })
  const rgba = c => (pen.clearRect(0, 0, 1, 1), pen.fillStyle = c, pen.fillRect(0, 0, 1, 1), [...pen.getImageData(0, 0, 1, 1).data])
  const light = c => rgba(c).slice(0, 3).map(v => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4).reduce((n, v, i) => n + v * [0.2126, 0.7152, 0.0722][i], 0.05)
  const all = [...document.querySelectorAll('a[href], button, summary, [tabindex="0"]')].filter(e => e.closest(inside || 'html') && e.checkVisibility({ visibilityProperty: true })), cut = [], pale = []
  for (const e of all) {
    e.focus({ preventScroll: true })
    e.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' })
    await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))
    const s = getComputedStyle(e), far = parseFloat(s.outlineOffset) + parseFloat(s.outlineWidth), r = e.getBoundingClientRect(), name = (e.textContent || e.closest('[data-clip]')?.dataset.clip || e.className).trim().slice(0, 9)
    if (document.activeElement !== e || s.outlineStyle === 'none') { cut.push([name, 'none']); continue }
    const lost = (who, l, t, right, b) => {
      const n = Math.max(l - r.left, t - r.top, r.right - right, r.bottom - b) + far
      if (n > 0.5) cut.push([name, who, Math.round(n)])
    }
    lost('window', 0, -1e9, innerWidth, 1e9)
    for (let p = e.parentElement; p !== document.body; p = p.parentElement) {
      if (getComputedStyle(p).overflow === 'visible') continue
      const q = p.getBoundingClientRect(), [x, y] = [q.left + p.clientLeft, q.top + p.clientTop]
      lost(p.className || p.tagName, x, y, x + p.clientWidth, y + p.clientHeight)
    }
    let on = far > 0 ? e.parentElement : e
    while (on && !rgba(getComputedStyle(on).backgroundColor)[3]) on = on.parentElement
    const [a, z] = [light(s.outlineColor), light(on ? getComputedStyle(on).backgroundColor : '#fff')].sort((p, q) => p - q)
    if (z / a < 3) pale.push([name, +(z / a).toFixed(2)])
  }
  return [cut, pale, all.length]
}"""


def words(b, url):
    """What the page says is so on whatever it is read, and the letters for it are in its fonts."""
    for name, kind, hand in (('desk', DESK, '鼠标往哪边'), ('phone', PHONE, '手往哪边')):
        c = b.new_context(**kind)
        page = c.new_page()
        page.goto(url)
        says = page.locator('[data-clip="catch"] p').evaluate('e => e.innerText')
        check(f'{name}: the snacks follow what people have', hand in says and ('鼠标' in says) == (name == 'desk'), says)
        page.wait_for_selector('.stage[data-duck="here"]')
        page.wait_for_function('gaga.act === "idle"', timeout=60000)
        page.locator('.more').evaluate('e => e.click()')
        page.locator('.panel button', has_text='怎么玩').first.click()
        page.wait_for_timeout(1800)
        shot(page, f'words-{name}-how')
        note, top, foot, high = page.evaluate("""() => {
          const e = [...document.querySelectorAll('.board article')].find(e => e.querySelector('h3').textContent === '玩'), r = e.getBoundingClientRect()
          return [e.innerText.replace(/\\s+/g, ' '), Math.round(r.top), Math.round(r.bottom), innerHeight]
        }""")
        theirs = ('左键', '右键', '鼠标') if name == 'desk' else ('按住', '「⋯」', '手往哪边')
        check(f'{name}: the note about playing is there when they ask for it, and speaks of what they have', 0 <= top and foot <= high and all(t in note for t in theirs) and ('右键' in note) == (name == 'desk'), f'{top}..{foot} of {high}: {note}')
        page.goto(url.replace('index.html', 'font/OFL.txt'))
        text = page.evaluate('document.body.innerText')
        check(f'{name}: the licence of the fonts is no gibberish', '©' in text and 'Â' not in text, text[:40])
        c.close()
    # Those of these texts in which a row ends in the middle of what is said in one breath.
    cut = lambda texts: [rows for rows in texts if not all(s.strip().endswith(('，', '、', '。')) for s in rows[:-1])]
    for browser in both(b):
        for name, kind, wide in (('desk', DESK, (900, 1024, 1280, 1440)), ('phone', PHONE, (320, 344, 360, 375, 390, 412))):
            c = browser.new_context(**kind)
            page = c.new_page()
            page.goto(url)
            page.evaluate('document.fonts.ready')
            for w in wide:
                page.set_viewport_size(dict(width=w, height=800))
                page.wait_for_timeout(300)
                rows = [e.evaluate(ROWS) for e in page.locator('#fingers dd').all() if e.is_visible()]
                l, r = page.locator('#fingers').evaluate('e => (r => [r.left, r.right].map(Math.round))(e.getBoundingClientRect())')
                check(f'{browser.browser_type.name}, {w} wide: the lines of the note about playing end where one breathes, and it is no wider than the window', len(rows) == (6 if name == 'desk' else 7) and not cut(rows) and 0 <= l and r <= w, f'{cut(rows) or ""} {l}..{r}')
                rows = [e.evaluate(ROWS) for e in page.locator('#deeds p').all()]
                check(f'{browser.browser_type.name}, {w} wide: and so do those about what they do together', len(rows) > 6 and not cut(rows), f'{cut(rows) or ""}')
            c.close()
        if browser is not b:
            browser.close()
    # Of the cards that are as high as their words and their clip: the words are over the clip, not in it. (Its upper rim fades away. Where
    # there is no clip yet, the portrait of the duck is in its place.)
    for w, h, phone in ((853, 533, 0), (700, 900, 0), (600, 900, 0), (559, 900, 0), (390, 844, 1), (320, 568, 1), (900, 700, 0), (1000, 700, 0), (1100, 800, 0), (1280, 800, 0)):
        page = visit(seeded(b, kept(70, 'talk 0\n'), viewport=dict(width=w, height=h), is_mobile=bool(phone), has_touch=bool(phone)), url)
        into = page.evaluate("""async () => {
          const all = [...document.querySelectorAll('.tiles :is(.beak, .belly, .wing, .foot), .deeds li')], into = []
          for (const li of all) {
            li.scrollIntoView({ block: 'center', behavior: 'instant' })
            for (let i = 0; i < 40 && !li.querySelector('video') && !li.matches('.bare'); i++) await new Promise(r => setTimeout(r, 100))
            const v = li.querySelector('video'), at = v?.getBoundingClientRect(), p = li.querySelector('p').getBoundingClientRect(), b = getComputedStyle(li, '::before')
            // (In a small card that is narrow for its clip this stands at the foot of its place, and the rim is above it.)
            const high = v ? Math.min(at.height, at.width / eval(getComputedStyle(li).getPropertyValue('--shape') || '560 / 500')) : parseFloat(b.height)
            const top = v ? Math.max(at.bottom - high, at.top + 0.09 * at.height) : li.getBoundingClientRect().bottom - parseFloat(b.bottom) - high
            if (p.bottom > top) into.push([li.dataset.clip, Math.round(p.bottom - top), Math.round(high)])
          }
          return into
        }""")
        page.locator('li[data-clip="belly"]').evaluate('e => e.scrollIntoView({ block: "center", behavior: "instant" })')
        page.wait_for_timeout(600)
        shot(page, f'words-{w}x{h}-tiles')
        page.locator('li[data-clip="stuck"]').evaluate('e => e.scrollIntoView({ block: "center", behavior: "instant" })')
        page.wait_for_timeout(600)
        shot(page, f'words-{w}x{h}-deeds')
        check(f'{w} by {h}: no words lie over the duck in a clip', not into, f'{into or ""}')
        page.context.close()
    # Every letter there is, on a page with all of its answers open, comes out of its own two fonts: one from another font would stand out.
    page = b.new_context(**DESK).new_page()
    page.goto(url)
    page.wait_for_selector('.stage[data-duck="here"]')
    page.evaluate('document.querySelectorAll("details").forEach(e => e.open = true)')
    page.evaluate('document.fonts.ready')
    page.wait_for_timeout(500)
    asks = page.context.new_cdp_session(page)
    for what in ('DOM', 'CSS'):
        asks.send(f'{what}.enable')
    root = asks.send('DOM.getDocument')['root']['nodeId']
    them, lent = asks.send('DOM.querySelectorAll', dict(nodeId=root, selector='body *'))['nodeIds'], []
    for n in them:
        try:
            fonts = asks.send('CSS.getPlatformFontsForNode', dict(nodeId=n))['fonts']
        except Error as e:
            # (What has gone from the page meanwhile has no letters any more.)
            if 'Could not find node' not in str(e):
                raise
            continue
        if any(not f['isCustomFont'] for f in fonts):
            lent.append(re.sub('<[^>]*>', '', asks.send('DOM.getOuterHTML', dict(nodeId=n))['outerHTML']).strip()[:60])
    check('the page: every letter is drawn by its own fonts', len(them) > 300 and not lent, f'{lent or ""}')
    page.context.close()
    page = (SITE / 'index.html').read_text(encoding='utf-8')
    check('the page: neither "no numbers" nor "always the best", nor another favourite every day', not any(s in page for s in ('没有血条', '样样它都说', '天天改')))
    book = (Path(__file__).resolve().parent.parent / 'docs/使用说明.txt').read_text(encoding='utf-8')
    check('the manual: whoever cannot start it is told where the page is', 'nm-technology.com/gaga' in book)
    front = (Path(__file__).resolve().parent.parent / 'README.md').read_text(encoding='utf-8')
    told = {name: all(w in text for w in ('双击新的', '自己让位', '旧文件删掉')) for name, text in (('page', page), ('manual', book), ('README', front))}
    check('the page, the manual and the README: how a new one takes the place of the old one', all(told.values()), f'{told}')


# What is to be read in an element, row by row.
ROWS = """which => {
  const all = document.createTreeWalker(which.nodeType ? which : document.querySelector(which), NodeFilter.SHOW_TEXT), rows = []
  let y = null
  for (let n = all.nextNode(); n; n = all.nextNode()) for (let i = 0; i < n.length; i++) {
    const r = document.createRange()
    r.setStart(n, i)
    r.setEnd(n, i + 1)
    const b = r.getBoundingClientRect()
    if (!b.width) continue
    if (y === null || Math.abs(b.top - y) > 9) {
      y = b.top
      rows.push('')
    }
    rows[rows.length - 1] += n.data[i]
  }
  return rows
}"""


def report(b, url):
    """The report on a telephone of any size: where it is, it lies under all the words, and where there is room for it, it is there."""
    for browser in both(b):
        kind = browser.browser_type.name
        c = browser.new_context(**PHONE)
        page = c.new_page()
        page.goto(url.replace('index.html', 'font/OFL.txt'))
        # The page in a frame, for that is quickly made bigger and smaller.
        over, least = page.evaluate("""async url => {
          const f = document.createElement('iframe')
          f.style.cssText = 'position: fixed; left: 0; top: 0; border: 0; width: 390px; height: 844px'
          f.src = url
          document.body.append(f)
          await new Promise(r => { f.onload = r })
          const d = f.contentDocument, box = q => d.querySelector(q).getBoundingClientRect(), over = [], least = {}
          await d.fonts.ready
          await new Promise(r => setTimeout(r, 1500))
          for (const w of [320, 340, 360, 375, 384, 390, 393, 402, 412, 414, 430]) {
            f.style.width = `${w}px`
            for (let h = 560; h <= 932; h += 3) {
              f.style.height = `${h}px`
              const doc = box('.doc')
              if (!doc.width) continue
              least[w] ??= h
              if (Math.max(box('.hello .fine').bottom, box('.hello .send').bottom) > doc.top) over.push(`${w} by ${h}`)
            }
          }
          return [over, least]
        }""", url)
        check(f'{kind}: the report on a telephone lies over no word', not over, f'{len(over)}: {" ".join(over[:4])}')
        check(f'{kind}: and is there where there is room', all(least.get(str(w), 999) <= h for w, h in ((360, 800), (375, 812), (390, 740), (412, 785), (430, 932))), f'{least}')
        for w, h in ((360, 800), (375, 812), (390, 844)):
            page.set_viewport_size(dict(width=w, height=h))
            page.goto(url)
            page.wait_for_timeout(700)
            rows = page.evaluate(ROWS, '.paper p:nth-child(4)')
            check(f'{kind}, {w} by {h}: a line of the report breaks at its comma', len(rows) == 1 or rows[0].strip().endswith('，'), f'{rows}')
        c.close()
        if browser is not b:
            browser.close()


# Where people choose how it feels: what is to be read and pressed there, what the duck paints, and its button. In pixels of the window.
CHOICE = '''() => {
  const look = ''' + BOXES + '''
  const box = e => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map(Math.round) }
  const all = [...document.querySelectorAll('.pick button, .pick b, .pick .last > span, .hello > p, .doc')].filter(e => e.offsetWidth)
  return { ...look(), all: all.map(e => [e.textContent.trim().slice(0, 10), ...box(e)]), more: box(document.querySelector('.more')) }
}'''


# While it comes and says hello there: how much of each button and of the sentence has the duck painted over, at the worst moment?
WORST = '''() => {
  const look = () => {
    const c = document.querySelector('canvas.duck'), r = c?.getBoundingClientRect(), k = c && c.width / r.width
    if (!k || document.querySelector('.stage').dataset.duck !== 'here') return
    for (const e of document.querySelectorAll('.pick button, .pick .last > span')) {
      const b = e.getBoundingClientRect(), l = Math.max(b.left, r.left), t = Math.max(b.top, r.top), w = Math.min(b.right, r.right) - l, h = Math.min(b.bottom, r.bottom) - t
      if (w < 2 || h < 2) continue
      const d = c.getContext('2d').getImageData((l - r.left) * k, (t - r.top) * k, w * k, h * k).data, name = e.textContent.slice(0, 4)
      let n = 0
      for (let i = 3; i < d.length; i += 4) n += d[i] > 60
      under[name] = Math.max(under[name] ?? 0, Math.round(100 * n / k / k / b.width / b.height))
    }
  }
  window.under = {}
  setInterval(look, 80)
}'''


def pick(b, url):
    """With ?pick on a telephone: every button and every word is free, the whole duck stands below, and both do what they are for."""
    phones = ((390, 844), (390, 664), (360, 740), (360, 640), (412, 785), (393, 660), (393, 745), (414, 896), (375, 553))
    for w, h in phones:
        c = b.new_context(**{**PHONE, 'viewport': dict(width=w, height=h)})
        c.grant_permissions(['clipboard-read', 'clipboard-write'])
        c.add_init_script(f'addEventListener("DOMContentLoaded", {WORST})')
        page = visit(c, url + '?pick')
        page.wait_for_function('gaga.words', timeout=60000)
        page.wait_for_timeout(1200)
        shot(page, f'pick-{w}x{h}-hello')
        copy, says, taps = page.locator('.pick .last button'), page.evaluate('gaga.words'), 0
        copy.evaluate('e => { window.heard = 0; e.addEventListener("click", () => heard++) }')
        at = copy.bounding_box()
        while page.evaluate('!!gaga.words') and taps < 6:
            page.touchscreen.tap(at['x'] + at['width'] / 2, at['y'] + at['height'] - 5)
            taps += 1
            page.wait_for_timeout(400)
        heard, done = page.evaluate('heard'), copy.inner_text()
        page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
        most = page.evaluate('under')
        # (While it jumps out of the egg its tuft may pass the edge of the last line.)
        check(f'{w} by {h}, to choose: it says hello, and nothing of that lies over what is to be read and pressed', says and max(most.values(), default=0) <= 5, f'{says}: {most}')
        check(f'{w} by {h}, to choose: the sentence can be copied while it speaks', heard == taps > 0 and done == '好了', f'{heard} of {taps}: {done}')
        c.close()
    # Made big it is no bigger than the room there; and let go over the card it does not stay there.
    for w, h in ((390, 664), (360, 640), (393, 745), (375, 553)):
        page = ready(b, url + '?pick', 1, {**PHONE, 'viewport': dict(width=w, height=h)})[0]
        page.evaluate(f'gaga.command({SIZE + 2})')
        page.wait_for_timeout(1500)
        big = page.evaluate(CHOICE)
        shot(page, f'pick-{w}x{h}-big')
        act = hand(page, True)((-0.45, -1.25), (-0.4, -0.4), (-0.6, -0.9), (-0.6, -1.4), (-0.6, -1.9), (-0.6, -2.4), (-0.6, -2.4))
        page.wait_for_timeout(1500)
        after = page.evaluate(CHOICE)
        shot(page, f'pick-{w}x{h}-let-go')
        over = [[name for name, l, t, r, foot in s['all'] if l < s['duck'][2] and r > s['duck'][0] and t < s['duck'][3] and foot > s['duck'][1]] for s in (big, after)]
        check(f'{w} by {h}, to choose: a big one stands whole below the card', not over[0] and big['duck'][3] <= big['bar'][1] + 12, f'{over[0] or ""} {big["duck"]} {big["bar"]}')
        check(f'{w} by {h}, to choose: carried over the card and let go, it goes back below that', act == 'carry' and not over[1], f'{act} {over[1] or ""} {after["duck"]}')
        page.context.close()
    for w, h in ((390, 844), (390, 664), (360, 740), (360, 640), (412, 785), (393, 660), (393, 745), (414, 896), (375, 553), (844, 390)):
        c = seeded(b, kept(70, 'talk 0\n'), **{**PHONE, 'viewport': dict(width=w, height=h)})
        c.grant_permissions(['clipboard-read', 'clipboard-write'])
        page = visit(c, url + '?pick')
        page.wait_for_function('gaga.act === "idle" && !gaga.words', timeout=60000)
        page.wait_for_timeout(500)
        s = page.evaluate(CHOICE)
        shot(page, f'pick-{w}x{h}')
        over = [name for name, l, t, r, foot in s['all'] for o in (s['duck'], s['more']) if o[0] < r - 1 and o[2] > l + 1 and o[1] < foot - 1 and o[3] > t + 1]
        cut = [name for name, l, t, r, foot in s['all'] if l < 0 or r > w or t < 0]
        doc = any(name.startswith('周报') for name, *_ in s['all'])
        check(f'{w} by {h}, to choose: nothing lies over anything, and the duck is whole', not over and not cut and not doc and s['duck'][0] >= 0 and s['duck'][2] <= w, f'{over or cut or ""} {s["duck"]}')
        said = ''
        try:
            for what in ('更糯', '小鸭', '复制'):
                page.locator('.pick button', has_text=what).tap(timeout=2000)
            page.wait_for_timeout(300)
            said = page.evaluate('navigator.clipboard.readText()')
        except Error:
            pass
        check(f'{w} by {h}, to choose: the buttons do that, and the sentence is copied', said == '手感要「更糯」，嗓子要「小鸭」。' == page.locator('.pick .last > span').inner_text().replace('\n', ''), said)
        page.locator('.chips').evaluate('e => e.scrollIntoView({ block: "end", behavior: "instant" })')
        page.wait_for_timeout(400)
        act = hand(page, True)((-0.45, -1.25), (-0.15, 0), (-0.3, 0), (-0.42, 0))
        check(f'{w} by {h}, to choose: its cheek can be pulled', act == 'held' and not page.complaints, f'{act} {" ".join(page.complaints[:3])}')
        c.close()


def tabs(b, url):
    """Two pages at once, in any order."""
    def value(page, name):
        return float(page.evaluate(f'(localStorage.gaga.match(/^{name} (.+)$/m) ?? [, -1])[1]'))

    def feed(page):
        n = page.evaluate('+gaga.memory.match(/^meals (.+)$/m)[1]')
        page.evaluate(f'gaga.command({MEAL})')
        page.wait_for_function(f'+gaga.memory.match(/^meals (.+)$/m)[1] > {n}')
        page.wait_for_timeout(300)

    def look(page, away):
        """(A browser without a window shows all its pages at once.)"""
        page.evaluate(f'''() => {{
            Object.defineProperty(document, "hidden", {{ value: {str(away).lower()}, configurable: true }})
            document.dispatchEvent(new Event("visibilitychange"))
        }}''')

    def shut(page):
        # As people do it: the page hears of it.
        with page.expect_event('close'):
            page.close(run_before_unload=True)

    meals = lambda page: page.evaluate('+gaga.memory.match(/^meals (.+)$/m)[1]')
    home = lambda page: page.evaluate('gaga.memory.match(/^x (.+)$/m)[1] / devicePixelRatio')
    small = dict(viewport=dict(width=1100, height=720))

    c = seeded(b, kept(), **small)
    one, two = visit(c, url), visit(c, url)
    feed(one)
    check('the second page hears of the meal', two.evaluate('new Promise(d => { let n = 0; const f = () => +gaga.memory.match(/^meals (.+)$/m)[1] === 8 ? d(true) : ++n > 60 ? d(false) : setTimeout(f, 100); f() })'), f'{meals(two):.0f} meals')
    shut(one)
    shut(two)
    three = visit(c, url)
    check('fed on the first page, the second shut last: the meal is not forgotten', meals(three) == 8, f'{meals(three):.0f} meals')
    c.close()

    c = seeded(b, kept(), **small)
    one = visit(c, url)
    look(one, True)
    two = visit(c, url)
    feed(two)
    feed(two)
    look(two, True)
    # The first one has lain below all the while; and it keeps what it knows every minute.
    one.evaluate('dispatchEvent(new Event("pagehide"))')
    check('a page that lies below keeps its old memory to itself', value(two, 'meals') == 9, f'{value(two, "meals"):.0f} meals')
    x = home(one)
    look(one, False)
    one.wait_for_timeout(2500)
    check('back on the old page: it knows of both meals', meals(one) == 9, f'{meals(one):.0f} meals')
    check('and it is at home in the same place', abs(home(one) - x) < 2, f'{x:.0f} -> {home(one):.0f}')
    feed(one)
    shut(two)
    shut(one)
    check('and what they do there now counts', visit(c, url).evaluate('+gaga.memory.match(/^meals (.+)$/m)[1]') == 10)
    c.close()

    # A browser that keeps nothing.
    c = b.new_context(**small)
    c.add_init_script('for (const f of ["getItem", "setItem"]) Storage.prototype[f] = () => { throw new DOMException("no", "SecurityError") }')
    one = visit(c, url)
    look(one, True)
    look(one, False)
    one.evaluate('dispatchEvent(new Event("pagehide"))')
    feed(one)
    check('nothing can be kept: it lives all the same', meals(one) == 1 and not one.complaints, ' '.join(one.complaints[:3]))
    c.close()


# Where its face is to be seen, and all of its menu that is open (without the springing that it opens with). In pixels of the window.
MENU = """() => {
  const up = parseFloat(getComputedStyle(gaga.canvas).translate.split(' ')[1] ?? 0), f = gaga.face(), box = r => [r.left, r.top, r.right, r.bottom].map(Math.round)
  const at = p => {
    const [left, top] = [p.style.left, p.style.top].map(parseFloat)
    return box(p.style.left ? { left, top, right: left + p.offsetWidth, bottom: top + p.offsetHeight } : p.getBoundingClientRect())
  }
  return { up, face: f && box({ left: f.left, top: f.top + up, right: f.right, bottom: f.bottom + up }), act: gaga.act,
    all: [...document.querySelectorAll('.menu:not(.leaving) .panel:not([hidden])')].map(at),
    ticks: [...document.querySelectorAll('.menu:not(.leaving) .panel:not([hidden]) [aria-checked]')].map(r => [r.textContent, r.getAttribute('aria-checked')]) }
}"""


def menu(b, url):
    """Its menu. On a telephone it comes up over the place where the duck stands, and that looks over its edge. Elsewhere what opens behind
    a line leaves the face free, and the lines it comes from. What is chosen in the settings has its tick, and stays there to be tried. And
    whoever has only keys is talked back to like everybody else, and may think better of it."""
    lies = lambda a, q: max(0, min(a[2], q[2]) - max(a[0], q[0])) * max(0, min(a[3], q[3]) - max(a[1], q[1]))
    size = lambda a: (a[2] - a[0]) * (a[3] - a[1])
    for w, h in ((390, 844), (360, 640), (430, 932), (320, 568), (844, 390)):
        page = ready(b, url, 1, {**PHONE, 'viewport': dict(width=w, height=h)})[0]
        name, seen = f'menu: {w} by {h}:', []
        row = lambda text: page.locator('.menu:not(.leaving) .panel:not([hidden]) button', has_text=text).first
        page.locator('.more').tap()
        for text in (None, '设置', '嘴硬'):
            if text:
                row(text).tap()
            page.wait_for_timeout(700)
            seen.append((text, page.evaluate(MENU)))
            shot(page, f'menu-{w}-{text or "first"}')
        hidden = [(t, s['face'], s['all']) for t, s in seen if not s['face'] or s['face'][1] < 0 or lies(s['face'], s['all'][0]) > 0.02 * size(s['face'])]
        check(f'{name} its face looks over the edge', not hidden, f'{hidden or [s["face"] for _, s in seen]}')
        row('常常').tap()
        page.wait_for_timeout(300)
        s = page.evaluate(MENU)
        check(f'{name} the menu stays open, and the tick is where they have chosen', s['ticks'] == [['从不', 'false'], ['偶尔', 'false'], ['常常', 'true']], f'{s["ticks"]}')
        page.touchscreen.tap(w / 2, 12)
        page.wait_for_timeout(900)
        s = page.evaluate(MENU)
        check(f'{name} shut, it stands where it stood', not s['all'] and s['up'] == 0 and not page.complaints, f'{s} {page.complaints[:3]}')
        page.context.close()

    for w, h in ((1280, 800), (1920, 1080)):
        page = ready(b, url, 1, dict(viewport=dict(width=w, height=h)))[0]
        page.evaluate('gaga.command(21)')
        page.wait_for_timeout(1000)
        for where in ('home', 'the corner above', 'the middle below'):
            x, y, u = page.evaluate('[gaga.state.x, gaga.state.y, gaga.state.unit]')
            if where != 'home':
                # By its belly, in somebody's hand.
                to = (w - 1.45 * u, 1.9 * u) if where == 'the corner above' else (w / 2, h - 72 - 0.6 * u)
                page.mouse.move(x, y - 0.6 * u)
                page.mouse.down()
                page.mouse.move(*to, steps=30)
                page.wait_for_timeout(500)
                page.mouse.up()
                page.wait_for_timeout(900)
                page.wait_for_function('gaga.act === "idle"', timeout=30000)
                page.wait_for_timeout(500)
                x, y, u = page.evaluate('[gaga.state.x, gaga.state.y, gaga.state.unit]')
            page.mouse.click(x, y - 0.6 * u, button='right')
            page.wait_for_timeout(400)
            bad, count = [], 0

            def opens(level):
                """What opens behind each line that has more behind it."""
                nonlocal count
                all = page.locator('.menu:not(.leaving) .panel').nth(level).locator('button[aria-haspopup]')
                for i in range(all.count()):
                    line = all.nth(i)
                    r, text = line.bounding_box(), line.inner_text()
                    page.mouse.move(r['x'] + r['width'] / 2, r['y'] + r['height'] / 2, steps=4)
                    page.wait_for_timeout(480)
                    s = page.evaluate(MENU)
                    count += 1
                    if len(s['all']) != level + 2:
                        bad.append(f'{text} does not open')
                        continue
                    new = s['all'][-1]
                    if new[0] < 0 or new[1] < 0 or new[2] > w or new[3] > h:
                        bad.append(f'{text} is cut off: {new}')
                    # (Its box is larger than its face: in the upper corner, where there is no other room, the longest list may lie over the
                    # chin, far from its eyes and its beak.)
                    if s['face'] and lies(new, s['face']) > (0.08 if where == 'the corner above' else 0.02) * size(s['face']):
                        bad.append(f'{text} covers {100 * lies(new, s["face"]) // size(s["face"])}% of its face')
                    over = max(lies(new, a) / size(a) for a in s['all'][:-1])
                    if over > 0.3:
                        bad.append(f'{text} covers {100 * over:.0f}% of what it comes from')
                    if bad:
                        shot(page, f'menu-{w}-{where.replace(" ", "-")}-{text}')
                    if text == '设置':
                        opens(level + 1)

            opens(0)
            shot(page, f'menu-{w}-{where.replace(" ", "-")}')
            check(f'menu: {w} by {h}, {where}: nothing covers its face, nor what it comes from', count >= 10 and not bad, f'{count} of them; {", ".join(bad)}')
            for _ in range(3):
                page.keyboard.press('Escape')
            page.wait_for_timeout(400)
        page.context.close()

    # Somebody quick presses a line while the menu still grows, and keeps the mouse still. Other lines go by beneath that, but nobody has
    # pointed at those.
    page = ready(b, url, 1, DESK)[0]
    page.evaluate('addEventListener("click", e => { window.meant = e.target.textContent }, true)')
    went = []
    for text in ('一起玩', '喂它', '设置'):
        page.mouse.click(*page.evaluate('[gaga.state.x, gaga.state.y - 0.6 * gaga.state.unit]'), button='right')
        page.mouse.click(*page.locator('.menu:not(.leaving) button', has_text=text).first.evaluate('b => (r => [r.left + r.width / 2, r.top + r.height / 2])(b.getBoundingClientRect())'))
        page.wait_for_timeout(600)
        went.append(page.evaluate('[meant, ...document.querySelectorAll(".menu:not(.leaving) [aria-expanded=true]")].map(b => b.textContent ?? b)'))
        page.keyboard.press('Escape')
        page.keyboard.press('Escape')
        page.wait_for_timeout(400)
    check('menu: what is pressed while it still unfolds is what opens', all(len(w) == 2 and w[0] == w[1] for w in went) and not page.complaints, f'{went} {page.complaints[:3]}')
    page.context.close()

    # The third time that people ask for something it lets them wait: also when they ask with keys.
    page = ready(b, url, 1, DESK, 'balk.asked 2\n')[0]
    page.locator('.more').focus()
    page.keyboard.press('Enter')
    for text in ('一起玩', '跳绳'):
        page.wait_for_timeout(300)
        for _ in range(20):
            if page.evaluate('document.activeElement.textContent').startswith(text):
                break
            page.keyboard.press('ArrowDown')
        page.keyboard.press('Enter')
    page.wait_for_timeout(700)
    act = page.evaluate('gaga.act')
    check('menu: chosen with keys, it lets them wait as well', act == 'balk', act)
    page.keyboard.press('Escape')
    page.wait_for_timeout(4000)
    s = page.evaluate('({ act: gaga.act, did, told: /^balk.told (.*)$/m.exec(gaga.memory)?.[1] ?? "0" })')
    check('menu: Esc, and it does not play', 'rope' not in s['did'] and s['act'] != 'balk' and float(s['told']) == 0 and not page.complaints, f'{s} {page.complaints[:3]}')
    page.context.close()


def ages(b, url):
    """The row of ages: the duck itself is what they press, as large as that is, with what is funniest then; whoever changes their mind gets the last
    one; back in the present it has what it had."""
    high = 'gaga.state.unit'
    own = 'gaga.memory.split("\\n").filter(l => /^(own|set|nest|pea|grow|x\\.)/.test(l)).join()'
    is_ = lambda page: page.locator('#ages .row [aria-pressed=true]').inner_text()
    for name, kind in (('a mouse', DESK), ('fingers', PHONE)):
        page = visit(seeded(b, kept(70, 'talk 0\n'), **kind), url)
        page.wait_for_selector('#ages .row button', state='attached')
        n, had, tall = page.locator('#ages .row button').count(), page.evaluate(own), {}
        press = lambda i: page.locator('#ages .row button').nth(i).click()
        for i in [*range(1, n), 1, 3]:
            press(i)
            page.wait_for_timeout(6000)
            tall[i] = page.evaluate(high)
            check(f'ages, {name}: it is {is_(page)}', is_(page) == page.locator('#ages .row button').nth(i).inner_text() and page.evaluate('!!gaga.state.ahead') == (i != 3), f'{tall[i]:.0f} pixels')
            if i == 2:
                page.locator('#ages .does').click()
                page.wait_for_function('gaga.act === "sing" || gaga.act === "balk"')
        check(f'ages, {name}: small, larger, large', 1.1 * tall[1] < tall[2] < 0.95 * tall[3], f'{tall}')
        for i in (2, 3, 1):
            press(i)
            page.wait_for_timeout(120)
        page.wait_for_timeout(4000)
        check(f'ages, {name}: the last one that they press is what comes', is_(page) == '小毛球' and page.evaluate(high) < 0.95 * tall[2], is_(page))
        page.locator('#ages .now').click()
        page.wait_for_timeout(4000)
        check(f'ages, {name}: back in the present it has what it had', is_(page) == '大鸭' and page.evaluate(own) == had and not page.complaints, f'{page.complaints[:3]}')
        room = page.evaluate("""() => { const r = [...document.querySelectorAll('#ages button')].filter(b => b.offsetWidth).map(b => b.getBoundingClientRect())
          return [Math.min(...r.map(r => Math.min(r.width, r.height))), Math.max(...r.map(r => r.right)), document.documentElement.scrollWidth, innerWidth] }""")
        check(f'ages, {name}: everything there is large enough for a finger, and in the window', room[0] >= 43.9 and room[1] <= room[3] and room[2] <= room[3], f'{room}')
        page.context.close()


server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Quiet, directory=SITE))
threading.Thread(target=server.serve_forever, daemon=True).start()
with sync_playwright() as p:
    b = browser(p.chromium)
    for part in PARTS:
        {'low': low, 'hint': hint, 'steps': steps, 'hides': hides, 'home': home, 'away': away, 'cards': cards, 'day': day, 'games': games, 'deeds': deeds, 'signs': signs, 'small': small, 'first': first, 'keys': keys, 'rings': rings, 'words': words, 'report': report, 'pick': pick,
         'tabs': tabs, 'menu': menu, 'ages': ages}[part](b, f'http://127.0.0.1:{server.server_port}/index.html')
    b.close()
server.shutdown()
sys.exit(not all(checks))
