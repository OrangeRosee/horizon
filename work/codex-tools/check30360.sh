#!/usr/bin/env bash
# Only for the fork's disposable hosted checkout and virtual X11 display.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
base=380ca7fd56f43f2b07c1a39011245de1366b4b6a
head=b32a4be5726763c315ec71c22ca9dcad5eecaf0b
file=crates/horizon-client-input/src/clipboard.rs
client=crates/horizon-client/src/game/interface/narrator.rs
git diff --exit-code "$head" HEAD -- crates
git diff --exit-code "$base" "$head" -- crates ":!$file"
git show "$base:$file" > "$RUNNER_TEMP/base.rs"
sed -n '/^pub fn shortcut_letter(/,/^}/p' "$RUNNER_TEMP/base.rs" > "$RUNNER_TEMP/old_letter.rs"
sed -n -e '/^pub(super) fn is_hotkey(/,/^}/p' -e '/^pub(super) fn cycle_status(/,/^}/p' "$client" > "$RUNNER_TEMP/client_hotkey.rs"
git show "$head:$file" | sed "/^        KeyCode::KeyB => 'b',/d" > "$file"
diff -u <(sed '/^#\[cfg(test)\]$/,$d' "$RUNNER_TEMP/base.rs") <(sed '/^#\[cfg(test)\]$/,$d' "$file")
echo "Testing $base with only the new assertions"
test=the_layout_letter_decides_and_non_latin_layouts_use_the_position
if cargo test -p horizon-client-input --locked --lib "$test" 2>&1 | tee "$RUNNER_TEMP/before.log"; then
    echo "Expected the original reader to fail"
    exit 1
fi
grep -F 'left: None' "$RUNNER_TEMP/before.log"
grep -F "right: Some('b')" "$RUNNER_TEMP/before.log"
git show "$head:$file" > "$file"
git diff --exit-code "$head" -- crates
echo "Testing $head"
cargo test -p horizon-client-input --locked --lib
mkdir -p crates/horizon-client-render/examples
cp work/codex-tools/narrator30360.rs crates/horizon-client-render/examples/narrator30360.rs
cargo build --locked -p horizon-client-render --example narrator30360
for layout in ru us dvorak; do
    xvfb-run -a -s '-screen 0 800x600x24 -noreset' bash work/codex-tools/keys30360.sh "$layout"
done
