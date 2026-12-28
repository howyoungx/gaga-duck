#!/usr/bin/env bash
# Makes the page's fonts: Resource Han Rounded (OFL), cut down to the letters that occur on the page and in the menu.
# Run it again whenever words have changed there; a letter that is missing shows up in the system's font.
set -euo pipefail
cd "$(dirname "$0")/.."
. tools/env.sh
pack=${FONTS:-$TOOLS/fonts}/rhr-cn.7z                    # github.com/CyanoHao/Resource-Han-Rounded, 0.990, CN
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/ttf" site/font
7z x -bd -y -o"$tmp/ttf" "$pack" ResourceHanRoundedCN-Heavy.ttf ResourceHanRoundedCN-Medium.ttf > /dev/null
python3 -I tools/font.py "$tmp/ttf"
ls -l site/font
