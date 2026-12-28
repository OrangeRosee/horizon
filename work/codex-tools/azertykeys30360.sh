#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
unset WAYLAND_DISPLAY
export CHAT_LAYOUT="$1"
setxkbmap -layout "$1"
setxkbmap -query
timeout 75s cargo test -p horizon-client-render --locked --lib x11_chat_layout -- --nocapture &
probe=$!
timeout 50s xdotool search --sync --onlyvisible --name '^Chat30360$' windowfocus --sync
python3 - <<'PY'
import ctypes as c
x = c.CDLL("libX11.so.6")
xt = c.CDLL("libXtst.so.6")
x.XOpenDisplay.restype = c.c_void_p
d = c.c_void_p(x.XOpenDisplay(None))
assert d.value
# Ctrl held over the physical US A, Q and Left keys on this virtual display.
for code, down in [(37, 1), (38, 1), (38, 0), (24, 1), (24, 0), (113, 1), (113, 0), (37, 0)]:
    assert xt.XTestFakeKeyEvent(d, code, down, c.c_ulong(50))
x.XSync(d, 0)
x.XCloseDisplay(d)
PY
wait "$probe"
