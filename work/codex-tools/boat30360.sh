#!/usr/bin/env bash
# Build the Windows executables on a disposable hosted runner. Game data stays local.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted && "${RUNNER_OS:-}" == Windows ]]
before=3b1edfa2a6ecb80b96bcdab07c8eaae3f5193e22
after=2f8b631a94e3c8ff79b835ea3ad6d0822afbb168
git diff --exit-code "$after" HEAD -- crates
case "$1" in
  before)
    git restore --source="$before" --worktree -- crates/horizon-client/src/game/entities/boats/mod.rs crates/horizon-gameplay/src/boats.rs
    git diff --exit-code "$before" -- crates
    ;;
  after) ;;
  *) exit 2 ;;
esac
case "$2" in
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
