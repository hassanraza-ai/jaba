"""Render benchmark tables, using nearest rank for the 95th percentile."""
import json
import math
from pathlib import Path
import statistics
import sys

results = json.loads(Path(sys.argv[1]).read_text())
rows = results["languages"]


def pair(samples):
    assert len(samples) >= 30 and all(math.isfinite(x) and x >= 0 for x in samples)
    p95 = sorted(samples)[math.ceil(0.95 * len(samples))-1]
    return f"{statistics.median(samples):.2f} / {p95:.2f}"


print("| Language | First build ms | Rebuild ms | Startup ms | Peak KiB | Artifact bytes |")
print("| --- | ---: | ---: | ---: | ---: | ---: |")
for name, data in rows.items():
    print(f'| {name} | {data["first_build_ms"]:.2f} | {pair(data["warm_build_ms"])} | '
          f'{pair(data["start_ms"])} | {data["rss_kib"]:,} | {data["bytes"]:,} |')
print()
print("| Request (µs) | " + " | ".join(rows) + " |")
print("| --- |" + " ---: |"*len(rows))
for case in rows["Jaba"]["request_us"]:
    print("| " + case + " | " + " | ".join(pair(row["request_us"][case]) for row in rows.values())+" |")
