#!/usr/bin/env bash
# Run only on a GitHub-hosted Linux runner in the contributor's fork.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
proof=work/proof30109
cp Cargo.lock "$proof/"
cargo run --manifest-path "$proof/Cargo.toml" --jobs 3 | tee "$RUNNER_TEMP/moved-items.log"
snapshots=$(sed -n 's/^SNAPSHOTS=//p' "$RUNNER_TEMP/moved-items.log")
for mode in cold warm; do
    echo "Reopening region files ($mode)"
    python3 -I "$proof/verify.py" "$PWD" "$snapshots/$mode"
done
