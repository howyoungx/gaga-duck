"""The row of ages on the page: site/img/age-0.webp to age-4.webp, drawn by `studio ages` (crates/studio/src/ages.rs), and how large each of them
is, for the list in site/ages.js. Needs Pillow.

   cargo build --profile quick -p studio && python3 tools/ages.py"""
import io, subprocess, tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
STUDIO = max(ROOT.glob('target/*/studio'), key=lambda p: p.stat().st_mtime)
MOST, ALL = 12 * 1024, 50 * 1024

with tempfile.TemporaryDirectory() as at:
    subprocess.run([STUDIO, 'ages', at], check=True)
    total = 0
    for i in range(5):
        picture = Image.open(f'{at}/{i}.png').convert('RGBA')
        for quality in range(90, 30, -4):
            out = io.BytesIO()
            picture.save(out, 'webp', quality=quality, alpha_quality=80, method=6)
            if out.tell() <= MOST:
                break
        (ROOT / f'site/img/age-{i}.webp').write_bytes(out.getvalue())
        total += out.tell()
        print(f'age-{i}.webp  {picture.width} x {picture.height}  {out.tell() / 1024:.1f} KB, quality {quality}')
    assert total <= ALL, f'{total} bytes are too many'
