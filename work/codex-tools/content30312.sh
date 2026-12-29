#!/usr/bin/env bash
# Build the Windows executables on a disposable hosted runner. Game data stays local.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted && "${RUNNER_OS:-}" == Windows ]]
before=3403a2750705b6247fd8df7bb837b5eba8ca30f5
after=ba1c689d991e3306fac688ec8188ff0c1af6bd54
git diff --exit-code "$after" HEAD -- crates
case "$1" in
  before)
    git restore --source="$before" --worktree -- crates
    git diff --exit-code "$before" -- crates
    ;;
  after) ;;
  *) exit 2 ;;
esac
case "$2" in
  logic)
    status=0
    cargo test --locked --no-fail-fast -p horizon-mod-package -p horizon-client-lib --lib content_arrow -- --test-threads=1 2>&1 | tee logic.log || status=$?
    python - "$1" "$status" <<'PY'
from pathlib import Path
import sys
before = sys.argv[1] == "before"
assert int(sys.argv[2]) == (101 if before else 0)
suffix = "FAILED" if before else "ok"
log = Path("logic.log").read_text(encoding="utf-8", errors="replace")
for name in (
    "content_arrow_requires_a_unique_item_from_its_own_mod",
    "content_arrow_tracks_rotation_and_position_like_its_template",
    "content_arrow_keeps_its_type_and_pickup_across_a_save",
    "content_arrow_binding_does_not_hijack_other_shots_or_allow_throwing_ammo",
):
    assert f"::{name} ... {suffix}" in log, name
print("Four expected results verified:", suffix)
PY
    exit 0 ;;
  tests) cargo test --locked -p horizon-client --lib --no-run --message-format=json-render-diagnostics > built.json ;;
  game) cargo build --locked -p horizon-game --bin horizon-client --no-default-features --features audio,horizon-extras --message-format=json-render-diagnostics > built.json ;;
  *) exit 2 ;;
esac
mkdir out
python - "$1-$2" <<'PY'
import json, shutil, sys
from pathlib import Path
artifacts = [row for row in map(json.loads, Path("built.json").read_text(encoding="utf-8").splitlines()) if row.get("executable")]
exes = [row["executable"] for row in artifacts if row["target"]["name"].replace("-", "_") == "horizon_client"]
assert len(exes) == 1, exes
print(exes)
shutil.copyfile(exes[0], "out/" + sys.argv[1] + ".exe")
PY
sha256sum out/*.exe
