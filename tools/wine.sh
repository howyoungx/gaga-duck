#!/usr/bin/env bash
# A Windows desktop to try the real program on, without a screen and without touching anybody else's.
#   tools/wine.sh start            a private screen on a free number, with its own Wine folder and a silent sound card
#   tools/wine.sh run [ARG...]     starts GAGA there (EXE=... for another program)
#   tools/wine.sh do COMMAND...    any command on that screen: xdotool mousemove 900 600, wine notepad, bash
#   tools/wine.sh shot OUT.png     a picture of the screen
#   tools/wine.sh stop             ends all of it and throws the Wine folder away
# GAGA_SCREEN=1920x1080 before start: another size. GAGA_MUTE=1 before start: a computer without a sound card.
# It needs wine, xvfb, x11-utils, dbus, xfwm4, pulseaudio, ffmpeg and a Chinese font (fonts-wqy-zenhei), and for `do` xdotool.
set -euo pipefail
cd "$(dirname "$0")/.."
. tools/env.sh
box="$PWD/target/wine"
here() {
  [ -f "$box/env" ] || { echo "no screen yet: tools/wine.sh start" >&2; exit 1; }
  . "$box/env"
}
# Whether a process belongs to this screen. The number alone does not tell: after a restart of the computer it may be
# anybody's.
ours() { tr '\0' '\n' 2>/dev/null <"/proc/$1/environ" | grep -qax "WINEPREFIX=$box/prefix"; }
# Runs in the background, apart from this shell, and remembers whom to end later.
back() {
  setsid "$@" >>"$box/log" 2>&1 </dev/null &
  echo $! >>"$box/pids"
}
# Waits for something that has just been started; the command after its name tells whether it is there. Where it is missing the
# program would quietly run another way, and what is tried here would be worth nothing: so this says so, and `start` fails.
# (It is written down for whoever starts once more while that screen is still there.)
up() {
  for _ in $(seq 150); do ! "${@:2}" >/dev/null 2>&1 || return 0; sleep 0.1; done
  echo "tools/wine.sh: $1 did not come up (see $box/log)" | tee -a "$box/missing" >&2
}
managed() { xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'; }
# The folder for the sockets of this screen. Their paths may not be longer than 107 letters, and this one lies deep.
sockets() { sed -n 's/.* XDG_RUNTIME_DIR="\(\/tmp\/gaga-wine\.[A-Za-z0-9]*\)".*/\1/p' "$box/env"; }
away() { run="$(sockets)"; rm -rf "$box" ${run:+"$run"}; }
case "${1:-}" in
  start)
    if [ -f "$box/env" ]; then
      if ours "$(head -1 "$box/pids")"; then
        echo "there is one already: $(sed -n 's/^export DISPLAY=\([^ ]*\).*/\1/p' "$box/env")"
        [ ! -f "$box/whole" ] || exit 0
        # (Nothing is written down when that start was broken off, or is still at it.)
        cat "$box/missing" >&2 2>/dev/null || true
        echo 'tools/wine.sh: not all of it is there; stop it, and start again' >&2
        exit 1
      fi
      away
    fi
    for t in wine wineserver Xvfb xdpyinfo xprop dbus-daemon xfwm4 $([ -n "${GAGA_MUTE:-}" ] || echo pulseaudio pactl); do
      command -v "$t" >/dev/null || { echo "tools/wine.sh: $t is missing (its first lines say what it needs)" >&2; exit 1; }
    done
    mkdir -p "$box"; : >"$box/pids"; : >"$box/log"; run="$(mktemp -d /tmp/gaga-wine.XXXXXX)"
    n=91; while [ -e "/tmp/.X$n-lock" ] || [ -e "/tmp/.X11-unix/X$n" ]; do n=$((n + 1)); done
    # A copy of the prepared Wine folder, if there is one: on a file system that can, it takes neither time nor room.
    [ -d "$box/prefix" ] || [ ! -d "$TOOLS/wineprefix" ] || cp -a --reflink=auto "$TOOLS/wineprefix" "$box/prefix"
    cat >"$box/env" <<EOF
export DISPLAY=:$n WINEPREFIX="$box/prefix" XDG_RUNTIME_DIR="$run" PULSE_SERVER="unix:$run/ears"
export PULSE_COOKIE="$run/cookie" DBUS_SESSION_BUS_ADDRESS="unix:path=$run/bus" XDG_CONFIG_HOME="$run/config"
EOF
    . "$box/env"
    back Xvfb ":$n" -screen 0 "${GAGA_SCREEN:-1280x800}x24" +extension Composite -nolisten tcp
    up 'the screen' xdpyinfo
    back dbus-daemon --session --nofork --nopidfile --address="$DBUS_SESSION_BUS_ADDRESS"
    up 'the message bus' test -S "$run/bus"
    if [ -z "${GAGA_MUTE:-}" ]; then
      back pulseaudio -n --daemonize=no --use-pid-file=no --exit-idle-time=-1 \
        -L "module-native-protocol-unix socket=$run/ears auth-anonymous=1" -L "module-null-sink sink_name=ears"
      up 'the silent sound card' pactl info
    fi
    # Transparent windows need a compositor.
    back xfwm4 --compositor=on --sm-client-disable
    up 'the compositor' managed
    # Else Wine makes its own, which takes half a minute.
    [ -d "$box/prefix" ] || wineboot -i >>"$box/log" 2>&1
    # Wine's own font for menus has no Chinese letters. Its list of fonts to borrow them from asks for this file with
    # that name inside. (The list itself is no use changing: Wine writes it anew for every program that wants UTF-8.)
    [ ! -f "$box/prefix/drive_c/windows/Fonts/wqy-zenhei.ttc" ] || mv "$box/prefix/drive_c/windows/Fonts/"{wqy-zenhei,msyh}.ttc
    fonts='HKLM\Software\Microsoft\Windows NT\CurrentVersion\FontSubstitutes'
    wine reg delete "$fonts" /v Tahoma /f >>"$box/log" 2>&1 || true
    wine reg add "$fonts" /v 'Microsoft YaHei UI' /d '文泉驿正黑' /f >>"$box/log" 2>&1
    # Only the silent sound card: where there is none, Wine would go for the real one and be heard in the room.
    wine reg add 'HKCU\Software\Wine\Drivers' /v Audio /d pulse /f >>"$box/log" 2>&1
    echo "screen :$n"
    [ ! -f "$box/missing" ] || exit 1
    touch "$box/whole" ;;
  run) here; shift; back wine "${EXE:-target/x86_64-pc-windows-gnullvm/release/GAGA.exe}" "$@" ;;
  do) here; shift; "$@" ;;
  shot) here; ffmpeg -loglevel error -y -f x11grab -video_size "$(xdpyinfo | awk '/dimensions/{print $2}')" -i "$DISPLAY" -frames:v 1 "$2" ;;
  stop)
    here
    # A server that has got stuck does not hear this, and the programs would wait for it for ever.
    timeout 10 wineserver -k || for p in $(pgrep -u "$(id -u)" .); do
      [[ "$(readlink "/proc/$p/exe")" != *[Ww]ine* ]] || ! ours "$p" || kill -9 "$p"
    done
    # Last started, first ended; each has its own session, so its children go with it.
    for p in $(tac "$box/pids"); do ! ours "$p" || kill -- "-$p" || true; done
    away ;;
  *) sed -n '2,9p' "$0" ;;
esac
