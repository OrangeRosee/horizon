#!/usr/bin/env bash
# A temporary checkout on the fork's hosted Linux runner only.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
base=cf6288aa17baea1d4f7ce1aad706e4450eb6b9ec
head=80a0a48dc276f069be212fbf7559ee302a9552a1
testfile=crates/horizon-client-render/src/chat_tests.rs
render=crates/horizon-client-render/src/chat.rs
git diff --exit-code "$head" HEAD -- crates
git diff --exit-code "$base" "$head" -- crates/horizon-client-render ":!$testfile" ":!$render"
git show "$base:$render" > "$render"
# Use the original key entry point, as the game did before the fix.
sed -i 's/screen.key_after_shortcut(/screen.key(/' "$testfile"
if cargo test -p horizon-client-render --locked --lib ctrl_q_on_azerty 2>&1 | tee "$RUNNER_TEMP/old.log"; then
    echo "Expected the original chat to replace the draft"
    exit 1
fi
grep -F 'left: "x"' "$RUNNER_TEMP/old.log"
grep -F 'right: "abcx"' "$RUNNER_TEMP/old.log"
git show "$head:$render" > "$render"
git show "$head:$testfile" > "$testfile"
git diff --exit-code "$head" -- crates
cargo test -p horizon-client-render --locked --lib chat::tests::
cargo test -p horizon-client-input --locked --lib
cat work/codex-tools/azerty30360.rs >> "$testfile"
cargo test -p horizon-client-render --locked --lib --no-run
for layout in fr us ru; do
    xvfb-run -a -s '-screen 0 800x600x24 -noreset' bash work/codex-tools/azertykeys30360.sh "$layout"
done
