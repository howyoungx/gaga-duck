#!/usr/bin/env bash
# Films the duck for the page: site/clips/*.mp4 with their first pictures, site/clips/cues.json with their sounds, and
# the still pictures in site/img. Run it again whenever its looks or its acts have changed.
#
#   tools/clips.sh               everything (some minutes)
#   tools/clips.sh cheek rope    only these clips
#   tools/clips.sh pictures      only the stills
#
# The picture for shared links shows the page itself: tools/og.py, when the page is as it should be.
set -euo pipefail
cd "$(dirname "$0")/.."
. tools/env.sh
cargo build --profile quick -p studio
exec nice python3 tools/clips.py "$@"
