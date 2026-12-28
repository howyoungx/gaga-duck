"""A hard time for the page: 200 pinches and pulls, six takes of every sound, another tab and back, games, sizes and the
time machine, while the memory of gaga.wasm is made to move again and again. Nothing may complain, and whenever nobody
touches it the duck must still be drawn: a page that stands still has no errors either.

   python3 tools/storm.py [phone] [webkit]        1280 wide and Chromium, unless told otherwise

Needs site/gaga.wasm and Playwright for Python."""
import functools, http.server, sys, threading
from pathlib import Path

from playwright.sync_api import Error, sync_playwright

SITE = Path(__file__).resolve().parent.parent / 'site'
PHONE, WEBKIT = 'phone' in sys.argv, 'webkit' in sys.argv
TIME_MACHINE, SIZES, MEALS_AND_GAMES, NOW = (100, 101, 102, 103), (20, 22, 21), (40, 8, 9), 104     # menu.rs
# Where to take hold of it, in duck units from between its feet: cheeks, beak, belly, wings, a foot, above its eyes.
SPOTS = [(.45, 1.08), (-.45, 1.08), (0, 1.15), (0, .6), (.72, .5), (-.72, .5), (.25, .06), (0, 1.75)]
# Any call into the program may move its memory, and then whoever has looked at the old place too early holds nothing.
# In real life that is rare; here it happens after every fortieth call.
MOVING = '''(() => {
  const M = window.storm = { calls: 0, moved: 0, drawn: 0, sounds: {} }
  const real = WebAssembly.instantiate
  WebAssembly.instantiate = async (...a) => {
    const { exports } = await real(...a), e = { ...exports }
    for (const [name, f] of Object.entries(exports)) if (typeof f === 'function') e[name] = (...a) => {
      const back = f(...a)
      if (++M.calls % 40 === 0 && M.moved < 1500) { exports.memory.grow(1); M.moved++ }
      return back
    }
    return { exports: e }
  }
  const put = CanvasRenderingContext2D.prototype.putImageData
  CanvasRenderingContext2D.prototype.putImageData = function (...a) { put.apply(this, a); M.drawn++ }
  const Real = window.Worker
  window.Worker = class extends Real {
    constructor(...a) { super(...a); this.addEventListener('message', ({ data: d }) => { if (d.samples) M.sounds[d.sound] = (M.sounds[d.sound] ?? 0) + 1 }) }
  }
})()'''


class Quiet(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, '.js': 'text/javascript', '.wasm': 'application/wasm'}

    def log_message(self, *_):
        pass


def browser(kind):
    try:
        return kind.launch()
    except Error:
        shells = sorted(Path.home().glob('.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell'))
        if WEBKIT or not shells:
            raise
        return kind.launch(executable_path=shells[-1])


def fingers(page):
    """How to press, move and let go."""
    if not PHONE:
        return lambda x, y: (page.mouse.move(x, y), page.mouse.down()), page.mouse.move, page.mouse.up
    if not WEBKIT:
        cdp = page.context.new_cdp_session(page)
        touch = lambda what, *at: cdp.send('Input.dispatchTouchEvent', {'type': what, 'touchPoints': [dict(zip('xy', p)) for p in at]})
        return lambda x, y: touch('touchStart', (x, y)), lambda x, y: touch('touchMove', (x, y)), lambda: touch('touchEnd')
    # WebKit has no way to send a finger that moves.
    fire = lambda what, x, y: page.evaluate('''([what, x, y]) => (document.elementFromPoint(x, y) ?? document.body).dispatchEvent(new PointerEvent(
        'pointer' + what, { bubbles: true, cancelable: true, pointerId: 7, isPrimary: true, pointerType: 'touch', button: 0, buttons: what === 'up' ? 0 : 1, clientX: x, clientY: y }))''', [what, x, y])
    last = [0, 0]

    def to(what, x, y):
        last[:] = x, y
        fire(what, x, y)
    return lambda x, y: to('down', x, y), lambda x, y: to('move', x, y), lambda: fire('up', *last)


complaints, checks = [], []


def check(what, good, more=''):
    checks.append(good)
    print('ok  ' if good else 'FAIL', what, more)


server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Quiet, directory=SITE))
threading.Thread(target=server.serve_forever, daemon=True).start()
with sync_playwright() as p:
    b = browser(p.webkit if WEBKIT else p.chromium)
    kind = dict(viewport=dict(width=390, height=844), device_scale_factor=3, is_mobile=True, has_touch=True) if PHONE else dict(viewport=dict(width=1280, height=720))
    page = b.new_context(**kind).new_page()
    page.on('console', lambda m: complaints.append(f'{m.type}: {m.text}'))
    page.on('pageerror', lambda e: complaints.append(f'{e} {e.stack}'))
    page.add_init_script(MOVING)
    page.goto(f'http://127.0.0.1:{server.server_port}/index.html')
    page.wait_for_selector('.stage[data-duck="here"]')
    page.wait_for_timeout(1500)
    run, wait = page.evaluate, page.wait_for_timeout
    down, move, up = fingers(page)

    def alive(when):
        before = run('storm.drawn')
        wait(2000)
        n = run('storm.drawn') - before
        check(f'still drawn {when}', n >= 10, f'{n} pictures in two seconds')

    held, looked = 0, 0
    for n in range(200):
        if n % 10 == 0:
            x, y, u = run('[gaga.state.x, gaga.state.y, gaga.state.unit]')
        sx, sy = SPOTS[n % len(SPOTS)]
        down(x + sx * u, y - sy * u)
        for i in range(1, 4):
            move(x + sx * u + (10 if n % 2 else -10) * i, y - sy * u - n % 7 * i * 3)
        if n % 25 == 0:
            held, looked = held + run('gaga.state.held'), looked + 1
        up()
        if n % 50 == 49:
            alive(f'after {n + 1} pulls')
    check('it was really held', held == looked, f'{held} of {looked} times')

    names = [line for line in (SITE.parent / 'crates/core/src/synth.rs').read_text().split('pub enum Sound {')[1].split('\n}')[0].split('\n') if line.strip()[:1].isupper()]
    names = [n.strip() for line in names for n in line.split(',') if n.strip()]
    run('storm.sounds = {}')
    for take in range(6):
        for i in range(0, len(names), 10):
            run('([names, pull]) => names.forEach((n, i) => gaga.sound(n, { pull, delay: i * .01 }))', [names[i:i + 10], take / 5])
            wait(60)
    wait(1500)
    came = run('Object.values(storm.sounds)')
    check('six takes of every sound', len(came) == len(names) and min(came) >= 6, f'{len(came)} of {len(names)} kinds, at least {min(came, default=0)} of each')

    for hidden in ('true', 'false') * 2:
        run(f'Object.defineProperty(document, "hidden", {{ value: {hidden}, configurable: true }}); document.dispatchEvent(new Event("visibilitychange"))')
        wait(700)
    alive('back from another tab')
    for id in (*SIZES, *MEALS_AND_GAMES, *TIME_MACHINE, NOW):
        run(f'gaga.command({id})')
        wait(450)
    run('[gaga.menu(), gaga.how(), gaga.memory]')
    w, h = kind['viewport'].values()
    for size in ((w - 30, h - 60), (w, h)):
        page.set_viewport_size(dict(zip(('width', 'height'), size)))
        wait(500)
    alive('at the end')
    moved = run('storm.moved')
    check('the memory really moved', moved > 100, f'{moved} times')
    check('no complaints', not complaints, '\n'.join(['', *complaints[:8]]))
    b.close()
server.shutdown()
sys.exit(not all(checks))
