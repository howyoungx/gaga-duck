#!/usr/bin/env bash
# Draws the icons of the programs (crates/win/res/*.ico, crates/mac/res/icon.png) from the duck as it looks now.
set -euo pipefail
cd "$(dirname "$0")/.."
. tools/env.sh
cargo run --release -p gaga-win --example icon
