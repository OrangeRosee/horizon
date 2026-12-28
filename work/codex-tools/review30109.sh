#!/usr/bin/env bash
# Only for the disposable checkout used by the fork's hosted review job.
set -euo pipefail
[[ "${GITHUB_REPOSITORY:-}" == OrangeRosee/horizon && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
before=e1b5d636819559837550ec8be596e7fbca1797e2
after=38c3e4007b4e744250324ae0f10e3bb23f5de6b4
writer=crates/horizon-client/src/save/together.rs
tests=crates/horizon-client/src/save/cross_file_tests.rs
git diff --exit-code "$after" HEAD -- crates
git diff --exit-code "$before" "$after" -- crates ":!$writer" ":!$tests"
cases=(
  a_refused_whole_source_still_protects_the_next_move
  successive_moves_from_one_source_preserve_both_refused_trees
  removing_a_refused_arrival_retires_its_source_copy
)
run_tests() {
    cargo test --locked --jobs 3 -p horizon-client-lib --lib -- "$@" --test-threads=2
}
# Keep the three new tests for both runs. Only the implementation changes.
git show "$before:$writer" > "$RUNNER_TEMP/previous-writer.rs"
cp "$RUNNER_TEMP/previous-writer.rs" "$writer"
echo "Testing the previous writer ($before)"
if run_tests "${cases[@]}" 2>&1 | tee "$RUNNER_TEMP/before.log"; then
    echo "Expected the three regressions to fail"
    exit 1
fi
grep -F '0 passed; 3 failed;' "$RUNNER_TEMP/before.log"
for case_name in "${cases[@]}"; do
    grep -F "test save::cross_file_tests::$case_name ... FAILED" "$RUNNER_TEMP/before.log"
done
git show "$after:$writer" > "$writer"
git diff --exit-code "$after" -- crates
echo "Testing the updated writer ($after)"
run_tests save::cross_file_tests:: save::together::tests:: 2>&1 | tee "$RUNNER_TEMP/after.log"
for case_name in "${cases[@]}"; do
    grep -F "test save::cross_file_tests::$case_name ... ok" "$RUNNER_TEMP/after.log"
done
