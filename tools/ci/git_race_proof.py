"""How often a temporary repository can't be deleted right after a commit."""
import os, subprocess, sys, tempfile, time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
sys.path.insert(0, os.getcwd())
from tools.ci.unittest_parallel import without_git_maintenance
N = int(sys.argv[1])
def once(env):
    folder = tempfile.TemporaryDirectory(ignore_cleanup_errors=False)
    root = Path(folder.name) / "root"; root.mkdir()
    for i in range(3): (root / f"f{i}").write_text(str(i))
    git = ["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    for c in (["init", "-q"], ["add", "-A"], ["commit", "-q", "--no-verify", "-m", "x"]):
        subprocess.run([*git, *c], cwd=root, check=True, capture_output=True, env=env)
    try:
        folder.cleanup(); return None
    except OSError as e:
        time.sleep(0.5); subprocess.run(["rm", "-rf", folder.name])
        return f"[Errno {e.errno}] {e.strerror}: ...{str(e.filename)[-22:]}"
print(subprocess.run(["git", "--version"], capture_output=True, text=True).stdout.strip(), os.cpu_count(), "cores")
for name, env in (("before", dict(os.environ)), ("after", without_git_maintenance(os.environ))) * 2:
    with ThreadPoolExecutor(16) as pool: results = list(pool.map(once, [env] * N))
    bad = Counter(r for r in results if r)
    print(f"{name}: {sum(bad.values())} of {N} failed", dict(bad), flush=True)
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
    subprocess.run(["git", "init", "-q", d]); (Path(d) / "a").write_text("a"); subprocess.run(["git", "-C", d, "add", "-A"])
    for name, env in (("before", dict(os.environ)), ("after", without_git_maintenance(os.environ))):
        r = subprocess.run(["git", "-C", d, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "--allow-empty", "-m", "x"],
                           env={**env, "GIT_TRACE": "1"}, capture_output=True, text=True)
        print(f"-- commit, {name}:", *[l.split(" ", 1)[1] for l in r.stderr.splitlines() if "maintenance" in l] or ["no maintenance started"], sep="\n   ")
