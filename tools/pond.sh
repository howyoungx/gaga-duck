#!/usr/bin/env bash
# The pond of friends on this computer: page and server under one address, as they will be online. Nothing is signed in, nothing goes out.
#   tools/pond.sh            then open http://127.0.0.1:8790/gaga/tang in two windows; the number behind the # is the pond
#   tools/pond.sh 8800       another port (the server itself takes the one after it)
#   tools/pond.sh --wasm     builds the program of the page first (it stays in target/, site/gaga.wasm is left alone)
# Company: node tools/pond_bots.mjs NUMBER 19
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" = --wasm ]; then
  shift
  ( . tools/env.sh
    CARGO_TARGET_DIR=target/page cargo build --release -p gaga-web --target wasm32-unknown-unknown )
fi
port=${1:-8790}
# wrangler 4: named by WRANGLER, or the newest one that npx has fetched before, or npx fetches it.
if [ -n "${WRANGLER:-}" ]; then run=("$WRANGLER"); else
  js=$(for p in "$HOME"/.npm/_npx/*/node_modules/wrangler; do
    [ -f "$p/bin/wrangler.js" ] && node -p "const v=require('$p/package.json').version;v.startsWith('4.')?v+' $p/bin/wrangler.js':''"
  done 2>/dev/null | sort -V | tail -n 1 | cut -d' ' -f2-)
  if [ -n "$js" ]; then run=(node "$js"); else run=(npx -y wrangler@4); fi
fi
state=$(mktemp -d)
export WRANGLER_SEND_METRICS=false WRANGLER_LOG_PATH="$state/log" CI=1
"${run[@]}" dev -c pond/wrangler.jsonc --local --ip 127.0.0.1 --port $((port + 1)) --inspector-port $((port + 2)) --var OPEN:1 --persist-to "$state/kept" --log-level warn &
worker=$!
node tools/pond.mjs "$port" $((port + 1)) &
page=$!
trap 'kill $worker $page 2>/dev/null; wait 2>/dev/null; rm -rf "$state"' EXIT
wait -n
