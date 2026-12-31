"""The second half of font.sh: which letters occur, and in which weight."""
import html, re, site, sys
from pathlib import Path

sys.path.append(site.getusersitepackages())          # python3 -I leaves it out
from fontTools import subset
from fontTools.ttLib import TTFont

root = Path(__file__).resolve().parent.parent
page = (root / 'site/index.html').read_text()
page = re.sub(r'<(script|svg)\b.*?</\1>|<!--.*?-->', ' ', page, flags=re.S)
# Whatever is not English in the scripts and in the core's menu is there to be read.
code = [root / 'site' / f for f in ('page.js', 'menu.js', 'pick.js', 'ages.js', 'town.js', 'style.css', 'ages.css', 'town.css', 'tang.html', 'tang.js', 'tang-scene.js', 'tang.css')]
code += [root / 'crates/core/src' / f for f in ('menu.rs', 'pond.rs', 'acts/sign.rs', 'props/food/mod.rs', 'props/souvenir.rs', 'town/words.rs', 'town/tang/words.rs')]
strings = ''.join(f.read_text() for f in code)
# What can be done together stands in the menu, too, and above it while they do it.
for f in sorted((root / 'crates/core/src/acts/together').rglob('*.rs')):
    strings += ''.join(re.findall(r'^\s*(?:menu|far|feels):.*$', f.read_text(), re.M))
# How it feels stands over the menu. What else it says is drawn by the duck itself.
strings += re.search(r'pub fn feels.*?\n}\n', (root / 'crates/core/src/lines.rs').read_text(), re.S)[0]
bold = ''.join(re.findall(r'<(?:h[1-4]|b|dt|summary|kbd|button|em|a|time|span)\b[^>]*>(.*?)</', page, flags=re.S))
ascii = ''.join(map(chr, range(32, 127))) + '·…「」，。、：；？！（）—×°%'
strip = lambda t: html.unescape(re.sub(r'<[^>]+>', '', t))
text = {'Medium': strip(page) + strings + ascii, 'Heavy': strip(bold) + strings + ascii}

for weight, t in text.items():
    letters = {ord(c) for c in t if c.isprintable() and ord(c) < 0x1f000}
    font = TTFont(Path(sys.argv[1]) / f'ResourceHanRoundedCN-{weight}.ttf')
    o = subset.Options()
    o.flavor, o.hinting, o.desubroutinize = 'woff2', False, True
    o.layout_features = ['kern', 'palt', 'calt', 'ccmp', 'locl', 'mark']
    o.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]          # the licence stays with it
    s = subset.Subsetter(o)
    s.populate(unicodes=letters)
    s.subset(font)
    out = root / f'site/font/gaga-{weight.lower()}.woff2'
    subset.save_font(font, str(out), o)
    print(f'{weight}: {len(letters)} letters, {out.stat().st_size / 1024:.0f} KB')
