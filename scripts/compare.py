"""Compare two compiler modes on a checked workload. JSON goes to stdout."""
from pathlib import Path
from statistics import median
import hashlib
import json
import platform
import subprocess as sp
import sys
import tempfile
import time

cli = Path(sys.argv[1]).resolve()
src = Path(__file__).resolve().parents[1] / "examples/score.jaba"
report = {
    "compiler": sp.check_output([cli, "--version"], text=True).strip(),
    "driver": sp.check_output(["clang-18", "--version"], text=True).splitlines()[0],
    "system": platform.platform(),
    "source": src.name,
    "sha256": hashlib.sha256(src.read_bytes()).hexdigest(),
    "warmups": 3,
    "samples": 11,
    "unit": "ns including process startup",
    "builds": [],
}
with tempfile.TemporaryDirectory() as tmp:
    for flags in ([], ["--release"]):
        exe = Path(tmp) / "score"
        start = time.perf_counter_ns()
        sp.run([cli, "jor", "kra", src, *flags, "-o", exe], check=True,
               timeout=45, stdout=sp.DEVNULL)
        build = time.perf_counter_ns() - start
        times = []
        for i in range(report["warmups"] + report["samples"]):
            start = time.perf_counter_ns()
            output = sp.check_output([exe], timeout=5)
            elapsed = time.perf_counter_ns() - start
            assert output.decode() == "حسن — 18\n"
            if i >= report["warmups"]:
                times.append(elapsed)
        usage = sp.run(["/usr/bin/time", "-f", "%M", exe], check=True,
                       capture_output=True, text=True, timeout=5)
        report["builds"].append({
            "flags": flags, "build_ns": build, "size_bytes": exe.stat().st_size,
            "peak_rss_kib": int(usage.stderr), "times_ns": times,
            "median_ns": median(times),
        })
print(json.dumps(report, ensure_ascii=False, indent=2))
