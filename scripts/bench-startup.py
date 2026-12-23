import statistics
import subprocess
import sys
import time

RUNS = 20


def bench(argv, runs=RUNS, env=None):
    times = []
    for _ in range(runs + 3):
        start = time.perf_counter()
        subprocess.run(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        times.append((time.perf_counter() - start) * 1000.0)
    return statistics.median(times[3:]), min(times[3:])


def fmt(label, argv):
    med, best = bench(argv)
    print(f"{label:<34} median {med:6.1f} ms   best {best:6.1f} ms")
    return med


old = "/home/raf/.local/bin/arbor"
new = "/home/raf/Desktop/Arbor/target/release/arbor"

print("binaries:")
for b in (old, new):
    v = subprocess.run([b, "--version"], capture_output=True, text=True).stdout.strip()
    print(" ", b, "->", v)
print()

print("plain (-c '')")
a = fmt("  1.0.2 installed", [old, "-c", ""])
b = fmt("  1.1.0 just built", [new, "-c", ""])
print(f"  delta {b - a:+.1f} ms\n")

print("login (-l -c '')")
c = fmt("  1.0.2 installed", [old, "-l", "-c", ""])
d = fmt("  1.1.0 just built", [new, "-l", "-c", ""])
print(f"  delta {d - c:+.1f} ms\n")

print("reference")
fmt("  bash -lc ''", ["bash", "-lc", ""])
fmt("  bash -c ''", ["bash", "-c", ""])
