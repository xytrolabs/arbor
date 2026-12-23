"""Measure what each `use std <module>` costs at startup.

The bundled default_config.nu does `use std *`, so every fresh install pays for
every module. This reports the cost of each one on its own, so the default can
import what it actually promises and nothing more.
"""

import statistics
import subprocess
import time

ARBOR = "/home/raf/Desktop/Arbor/target/release/arbor"
MODULES = [
    "assert", "bench", "clip", "config", "dirs", "dt", "formats", "help",
    "input", "iter", "log", "math", "prelude", "qol", "random", "sysinfo",
    "testing", "util", "xml",
]
RUNS = 12


def median(argv, runs=RUNS):
    times = []
    for _ in range(runs + 2):
        start = time.perf_counter()
        r = subprocess.run(argv, capture_output=True, text=True)
        times.append((time.perf_counter() - start) * 1000.0)
    return statistics.median(times[2:]), r


base, _ = median([ARBOR, "-c", ""])
print(f"baseline `-c ''`            {base:6.2f} ms\n")

results = []
for module in MODULES:
    cost, proc = median([ARBOR, "-c", f"use std {module}"])
    ok = "ok " if proc.returncode == 0 else "ERR"
    results.append((cost - base, module, ok))
    print(f"  use std {module:<9} {cost:6.2f} ms   (+{cost - base:5.2f})  {ok}")

star, _ = median([ARBOR, "-c", "use std *"])
print(f"\n  use std *            {star:6.2f} ms   (+{star - base:5.2f})")
print(f"  sum of parts        {sum(r[0] for r in results):6.2f} ms")
