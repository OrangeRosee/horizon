"""Run the test that failed in CI over and over, and say what was left in .git when a deletion failed."""
import io, os, shutil, subprocess, sys, time, unittest
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = [os.getcwd(), "tests"]
from tools.ci.unittest_parallel import without_git_maintenance
SECONDS, WORKERS = int(sys.argv[1]), int(sys.argv[2])
PLAIN = dict(os.environ)
def worker(off):
    os.environ.clear(); os.environ.update(without_git_maintenance(PLAIN) if off else PLAIN)
    import test_published_mods as module
    suite = unittest.defaultTestLoader.loadTestsFromModule(module)
    names = [t for s in suite for t in s]
    ran, bad, until, i = 0, Counter(), time.monotonic() + SECONDS, 0
    while time.monotonic() < until:
        test = type(names[i % len(names)])(names[i % len(names)]._testMethodName); i += 1
        result = unittest.TestResult(); test.run(result); ran += 1
        for _, text in result.errors + result.failures:
            last = text.strip().splitlines()[-1]; left = ""
            if "not empty: '" in last:
                path = last.split("'")[1]; time.sleep(0.3)
                left = " left: " + ", ".join(sorted(os.path.relpath(os.path.join(d, f), path) for d, _, fs in os.walk(path) for f in fs)[:6])
                last = last.split("'")[0] + path.split("/", 3)[-1]
            bad[last + left] += 1
    return ran, bad
if __name__ == "__main__":
    print(subprocess.run(["git", "--version"], capture_output=True, text=True).stdout.strip(), os.cpu_count(), "cores,", WORKERS, "workers")
    for off in (False, True, False, True):
        with ProcessPoolExecutor(WORKERS) as pool: results = list(pool.map(worker, [off] * WORKERS))
        bad = sum((b for _, b in results), Counter())
        print("after " if off else "before", sum(r for r, _ in results), "test runs,", sum(bad.values()), "failed", *bad.most_common(5), sep="\n   " if bad else " ", flush=True)
