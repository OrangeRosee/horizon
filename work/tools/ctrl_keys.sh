#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
unset WAYLAND_DISPLAY
setxkbmap -layout us
timeout 100s "$TEST_PROGRAM" x11_ctrl_keys --nocapture &
probe=$!
timeout 40s xdotool search --sync --onlyvisible --name '^CtrlKeys$' windowfocus --sync
sleep 1
for _ in $(seq "$1"); do
  xdotool key --delay 60 a b space c d ctrl+b ctrl+q ctrl+Left e ctrl+BackSpace F8
done
wait "$probe"
