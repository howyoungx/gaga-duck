#!/usr/bin/env bash
# Builds everything people get: the Windows program (zipped) and the page's gaga.wasm.
set -euo pipefail
cd "$(dirname "$0")/.."
. tools/env.sh
for t in cargo cc x86_64-w64-mingw32-clang python3; do
  command -v "$t" >/dev/null || { echo "$t is missing: README.md, 自己编, says where to get it" >&2; exit 1; }
done
# Can the page's scripts be read at all? (Two pieces of work put together may both call something by the same name: then none of it runs.)
if command -v node >/dev/null; then
  for f in site/*.js; do
    node --check --input-type=module <"$f" || { echo "$f cannot be read" >&2; exit 1; }
  done
fi
# (Not made small at the price of speed: that saves a tenth of what goes over the line, but every picture takes a seventh
# longer, and it is there only after twice the time.)
# Both at once: each in a folder of its own, or one would wait for the other.
CARGO_TARGET_DIR=target/page cargo build --release -p gaga-web --target wasm32-unknown-unknown & page=$!
ok=0
cargo build --release -p gaga-win --target x86_64-pc-windows-gnullvm || ok=$?
wait $page || ok=$?
[ $ok = 0 ] || { echo 'Not built: what went wrong stands further up' >&2; exit $ok; }
wasm=target/page/wasm32-unknown-unknown/release/gaga.wasm
exe=target/x86_64-pc-windows-gnullvm/release/GAGA.exe
python3 - "$exe" "$wasm" <<'PY'
import re, sys
# People are promised that it does not listen to their keys, does not reach into other programs and does not talk to
# anybody. What is looked up only while it runs stands in the file by name, too. Nor does it tell who built it, or where.
# (/home/runner is where the makers of the linker built theirs; the ARM version has that in it.)
never = [r'SetWindowsHookEx|SetWinEventHook|RegisterRawInputDevices|RegisterHotKey|GetAsyncKeyState|OpenProcess',
         r'\b(?:ws2_32|wsock32|mswsock|wininet|winhttp|urlmon|dnsapi|iphlpapi)\b',
         r'/home/(?!runner/)|[a-z]:[\\/]users[\\/]\w+', r'[\w.+-]{3,}@[\w-]{3,}\.[a-z]{2,}']
for name in sys.argv[1:]:
    b = open(name, 'rb').read()
    text = '\n'.join([b.decode('latin-1'), b.decode('utf-16le', 'ignore'), b[1:].decode('utf-16le', 'ignore')])
    found = {m.group() for n in never for m in re.finditer(n, text, re.I | re.A)}
    if found:
        sys.exit(f'{name} must not contain: {", ".join(sorted(found))}')
# Task Manager shows this name.
if 'GAGA 桌面小鸭\0'.encode('utf-16le') not in open(sys.argv[1], 'rb').read():
    sys.exit('The Chinese name of the program has suffered')
PY
cp "$wasm" site/gaga.wasm
# What others have made and we may use: their terms go along, on the page as in the zip.
{ printf '\xef\xbb\xbf'; cat docs/第三方许可.txt; } >site/licenses.txt
out=target/zip/GAGA
rm -rf target/zip && mkdir -p "$out"
cp "$exe" "$out/"
# As Notepad likes them, on old computers too: with a mark in front that says UTF-8, and Windows' ends of lines.
for t in docs/使用说明.txt=使用说明.txt docs/第三方许可.txt=第三方许可.txt LICENSE=LICENSE.txt; do
  { printf '\xef\xbb\xbf'; sed 's/\r*$/\r/' "${t%=*}"; } >"$out/${t#*=}"
done
rm -f site/GAGA-windows.zip
(cd target/zip && python3 - <<'PY'
import zipfile, os
# UTF-8 names, fixed dates: the same files give the same zip.
z = zipfile.ZipFile('../../site/GAGA-windows.zip', 'w', zipfile.ZIP_DEFLATED, compresslevel=9)
for r, _, fs in os.walk('GAGA'):
    for f in sorted(fs):
        p = os.path.join(r, f)
        i = zipfile.ZipInfo(p, (2026, 1, 1, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o644 << 16
        z.writestr(i, open(p, 'rb').read())
z.close()
PY
)
# The page says how big the download is.
python3 - <<'PY'
import os, re
mb = os.path.getsize('site/GAGA-windows.zip') / 1e6
p = 'site/index.html'
s = open(p, encoding='utf-8').read()
t = re.sub(r'(  zip: )[0-9.]+', lambda m: m[1] + f'{mb:.1f}', s, count=1)
assert '  zip: ' in t
if t != s:
    open(p, 'w', encoding='utf-8').write(t)
PY
ls -la site/gaga.wasm site/GAGA-windows.zip "$exe"
