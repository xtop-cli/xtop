#!/usr/bin/env bash
# Micro-benchmark for kernel commands (wall ms, CPU ms, peak RSS KiB).
# Usage: scripts/bench.sh [run|check]   (build release first)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${XTOP_BIN:-$ROOT/target/release/xtop}"
MODE="${1:-run}"
if [ ! -x "$BIN" ]; then
    echo "missing $BIN; run: cargo build --release --locked" >&2
    exit 1
fi
exec python3 - "$BIN" "$MODE" <<'PY'
import os, statistics, sys, time

bin_path, mode = sys.argv[1], sys.argv[2]

def measure(args, runs=5):
    walls, cpus, rss = [], [], []
    for _ in range(runs):
        t = time.perf_counter()
        pid = os.fork()
        if pid == 0:
            fd = os.open("/dev/null", os.O_WRONLY)
            os.dup2(fd, 1)
            os.close(fd)
            os.execv(bin_path, [bin_path, *args])
        _, _, ru = os.wait4(pid, 0)
        walls.append((time.perf_counter() - t) * 1000)
        cpus.append((ru.ru_utime + ru.ru_stime) * 1000)
        rss.append(ru.ru_maxrss)
    return statistics.median(walls), statistics.median(cpus), max(rss)

# (args, runs, wall_limit_ms, rss_limit_kb)
CASES = [
    (["status", "--json"], 5, 1500, 30000),
    (["processes"], 5, 1500, 30000),
    (["status", "memory", "--json"], 5, 500, 30000),
    (["status", "cpu", "--json"], 5, 1500, 30000),
    (["status", "network", "--json"], 5, 1500, 30000),
    (["status", "disks", "--json"], 5, 500, 30000),
    (["status", "routes", "--json"], 5, 500, 30000),
    (["status", "gpu", "--json"], 5, 500, 30000),
    (["hardware", "--json"], 5, 800, 30000),
    (["connections", "--json"], 5, 500, 30000),
    (["info"], 5, 500, 30000),
    (["watch", "--jsonl", "--interval", "1000", "--count", "3"], 1, 5000, 30000),
]

failed = False
print(f"{'command':<44} {'wall':>7} {'cpu':>7} {'rss MB':>8}")
for args, runs, wall_limit, rss_limit in CASES:
    wall, cpu, rss = measure(args, runs)
    label = " ".join(args)
    flag = ""
    if mode == "check" and (wall > wall_limit or rss > rss_limit):
        flag = " FAIL"
        failed = True
    print(f"{label:<44} {wall:6.0f}ms {cpu:6.0f}ms {rss / 1024:7.1f}{flag}")
sys.exit(1 if failed else 0)
PY
