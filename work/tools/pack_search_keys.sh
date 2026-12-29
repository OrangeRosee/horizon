#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
unset WAYLAND_DISPLAY
setxkbmap -layout us
timeout 100s "$TEST_PROGRAM" x11_pack_search_keys --nocapture &
probe=$!
timeout 40s xdotool search --sync --onlyvisible --name '^PackSearchKeys$' windowfocus --sync
sleep 1
for page in packs mods online; do
  xdotool key --delay 60 f a r Home Delete Right i End space x ctrl+BackSpace ctrl+b ctrl+v Return F8
done
wait "$probe"
