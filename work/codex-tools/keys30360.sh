#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
unset WAYLAND_DISPLAY
if [[ "$1" == dvorak ]]; then
    setxkbmap -layout us -variant dvorak
else
    setxkbmap -layout "$1"
fi
setxkbmap -query
timeout 30s target/debug/examples/narrator30360 "$1" &
probe=$!
timeout 20s xdotool search --sync --onlyvisible --name '^Narrator30360$' windowfocus --sync
python3 - <<'PY'
import ctypes as c
x = c.CDLL("libX11.so.6")
xt = c.CDLL("libXtst.so.6")
x.XOpenDisplay.restype = c.c_void_p
d = c.c_void_p(x.XOpenDisplay(None))
assert d.value
# XKB evdev physical keycodes: B = 56, left Ctrl = 37.
for code, down in [(56, 1), (56, 0), (37, 1), (56, 1), (56, 0), (37, 0)]:
    assert xt.XTestFakeKeyEvent(d, code, down, c.c_ulong(50))
x.XSync(d, 0)
x.XCloseDisplay(d)
PY
wait "$probe"
