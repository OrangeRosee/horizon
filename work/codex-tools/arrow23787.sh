#!/usr/bin/env bash
# Build the Windows executables on a disposable hosted runner. Game data stays local.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted && "${RUNNER_OS:-}" == Windows ]]
before=972b8edbb0b41d53bad57d1f173a23128e28c44e
after=937bdebc559e2215e44edf78372e3949376567b6
git diff --exit-code "$after" HEAD -- crates
case "$1" in
  before)
    git restore --source="$before" --worktree -- crates/horizon-client/src/game/blocks/piston_push.rs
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
