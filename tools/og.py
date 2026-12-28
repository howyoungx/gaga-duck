"""The picture that goes along when somebody shares the link (site/img/og.jpg, 1200x630): the page itself, with somebody
pulling the duck's cheek. Needs site/gaga.wasm, Playwright for Python, and one of its Chromiums."""
import functools, http.server, threading
from pathlib import Path

from playwright.sync_api import sync_playwright

SITE = Path(__file__).resolve().parent.parent / 'site'
LARGE = 22          # menu.rs: SIZE + 2
CSS = '''.icons, .doc, .coach, .more, .get, .chips, .tray, .toast, .reeds use:nth-child(-n+3) { display: none !important }
.hello { left: 76px !important; top: 118px !important } h1 { font-size: 118px !important } .who { font-size: 29px !important; margin-top: 26px !important }
.stage { height: 630px !important } * { animation: none !important }'''


class Quiet(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, '.js': 'text/javascript', '.wasm': 'application/wasm'}

    def log_message(self, *_):
        pass


server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Quiet, directory=SITE))
threading.Thread(target=server.serve_forever, daemon=True).start()
with sync_playwright() as p:
    shells = sorted(Path.home().glob('.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell'))
    browser = p.chromium.launch(executable_path=shells[-1] if shells else None)
    page = browser.new_page(viewport={'width': 1200, 'height': 630})
    # Always by day, and always the same duck.
    page.clock.install(time='2026-05-20T15:00:00')
    page.clock.resume()
    page.goto(f'http://127.0.0.1:{server.server_port}/index.html')
    page.wait_for_selector('.stage[data-duck="here"]')
    page.add_style_tag(content=CSS)
    page.evaluate('id => window.gaga.command(id)', LARGE)
    page.wait_for_timeout(2500)
    x, y, u = page.evaluate('() => { const s = window.gaga.state; return [s.x, s.y, s.unit] }')
    x, y = x + 0.52 * u, y - 1.08 * u
    page.mouse.move(x, y)
    page.mouse.down()
    for i in range(1, 21):
        page.mouse.move(x + 0.56 * u * i / 20, y + 0.02 * u * i / 20)
        page.wait_for_timeout(20)
    page.wait_for_timeout(500)
    page.screenshot(path=SITE / 'img/og.jpg', type='jpeg', quality=88)
    browser.close()
server.shutdown()
print(f'og.jpg: {(SITE / "img/og.jpg").stat().st_size / 1024:.0f} KB')
