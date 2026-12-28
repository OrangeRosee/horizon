#!/usr/bin/env bash
# Only for the disposable checkout used by the fork's hosted benchmark.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
base=7dfece9ebaab9772811beba03af6cf9bc90b601b
head=5216accb103f4ef209eace28df54ccec715d939a
reader=crates/horizon-assets/src/json.rs
test_file=crates/horizon-assets/src/model_loaders_tests.rs
git diff --exit-code "$head" HEAD -- crates
git diff --exit-code "$base" "$head" -- crates ":!$reader" ":!$test_file"
cp work/codex-tools/composite_decode.rs crates/horizon-assets/examples/composite_decode.rs
for rev in "$base" "$head"; do
    git show "$rev:$reader" > "$reader"
    echo "Measuring $rev"
    cargo run -p horizon-assets --locked --release --example composite_decode | tee "$RUNNER_TEMP/$rev.txt"
done
git diff --exit-code "$head" -- crates
cargo test -p horizon-assets --locked --lib
python3 - "$RUNNER_TEMP/$base.txt" "$RUNNER_TEMP/$head.txt" <<'PY'
import sys
def timings(path):
    with open(path) as f:
        return {int(n): int(t) for n, t in (line.split() for line in f)}
old, new = map(timings, sys.argv[1:])
assert old.keys() == new.keys() == {12500, 25000, 50000}
for n in sorted(old):
    print(f"{n} children | {old[n] / 1e6:.3f} ms before | {new[n] / 1e6:.3f} ms after | {old[n] / new[n]:.2f}x")
for label, series in [("before", old), ("after", new)]:
    print(f"4x children, {label}: {series[50000] / series[12500]:.2f}x elapsed time")
assert new[50000] < old[50000], "no speedup for the reported large model"
PY
