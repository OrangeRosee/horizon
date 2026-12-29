#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
unset WAYLAND_DISPLAY
export FIELD_LAYOUT="$1"
setxkbmap -layout "$1"
timeout 60s "$TEST_PROGRAM" x11_pack_browser_keys --nocapture &
probe=$!
timeout 40s xdotool search --sync --onlyvisible --name '^PackBrowserKeys$' windowfocus --sync
python3 - <<'PY'
import ctypes as c
x = c.CDLL("libX11.so.6")
xt = c.CDLL("libXtst.so.6")
x.XOpenDisplay.restype = c.c_void_p
d = c.c_void_p(x.XOpenDisplay(None))
assert d.value
# Ctrl held over V, A and X on this virtual display.
for code, down in [(37, 1), (55, 1), (55, 0), (38, 1), (38, 0), (53, 1), (53, 0), (37, 0)]:
    assert xt.XTestFakeKeyEvent(d, code, down, c.c_ulong(50))
x.XSync(d, 0)
x.XCloseDisplay(d)
PY
wait "$probe"
