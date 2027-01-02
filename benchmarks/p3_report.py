"""Validate saved P3 pairs and render tables without rerunning workloads."""
import argparse
import json
import math
from pathlib import Path
from statistics import fmean, median, quantiles

from p3 import PHASES, SIDES, WORK


def read(path):
    return json.loads(path.read_text())


def validate(samples):
    if len(samples) < 30 or len(samples) % 2 or not all(isinstance(x, int) and x > 0 for x in samples):
        raise ValueError("Expected at least 30 positive measurements in even pairs")


def timing(ns):
    validate(ns)
    lo, _, hi = quantiles(ns, n=4, method="inclusive")
    p95 = sorted(ns)[math.ceil(0.95 * len(ns)) - 1]
    return median(ns), p95, hi - lo


def change(a, b):
    return f"{100 * (b / a - 1):+.1f}%"


def pair(a, b):
    return f"{a} → {b}"


def measures(path, edition, slots):
    docs = [read(path / f"{edition}-{i}.json") for i in (1, 2)]
    for i, doc in enumerate(docs, 1):
        if doc["edition"] != edition or doc["run"] != i or doc["inputs"] != slots["inputs"]:
            raise ValueError("Unmatched inputs")
        for side in SIDES:
            data = doc["results"][side]
            for key in ("compiler", "c_sha256"):
                if data[key] != slots[side][key]:
                    raise ValueError((edition, i, side, key))
            for key in ("manifest", "compiler", "runtime", "revision"):
                if data[key] != docs[0]["results"][side][key]:
                    raise ValueError("Kit changed between runs")
    return docs


def table(doc):
    print(f'### {doc["edition"].title()} run {doc["run"]}\n')
    print("| Case | Unit | Before median / p95 / IQR | After median / p95 / IQR | Median change | Per second |")
    print("| --- | --- | --- | --- | --- | --- |")
    for case in PHASES + WORK:
        a, b = [doc["results"][side]["ns"][case] for side in SIDES]
        if len(a) != len(b):
            raise ValueError("Missing timing pair")
        unit, scale = ("ms", 1e6) if case in PHASES else ("µs", 1e3)
        before, after = timing(a), timing(b)

        def fmt(values):
            return " / ".join(f"{x / scale:.2f}" for x in values)

        rate = pair(*[f"{1e9 / fmean(ns):,.1f}" for ns in (a, b)])
        print(f"| {case} | {unit} | {fmt(before)} | {fmt(after)} | {change(before[0], after[0])} | {rate} |")
    print()


def resources(path, edition, docs):
    print(f"### {edition.title()} resources\n")
    print("| Case | Peak RSS KiB, run 1 | Peak RSS KiB, run 2 | Instructions | Allocations | Allocated bytes |")
    print("| --- | --- | --- | --- | --- | --- |")
    profile = read(path / f"{edition}-profile.json")
    for case in WORK + ["roster"]:
        items = [profile[side][case] for side in SIDES]
        for item in items:
            if not any("ERROR SUMMARY: 0 errors" in s for s in item["summary"]):
                raise ValueError(("Memcheck failure", edition, case))

        def counts(field):
            return pair(*[f"{x[field]:,}" for x in items])

        def rss(doc):
            a, b = [doc["results"][side]["rss_kib"][case] for side in SIDES]
            if len(a) != len(b):
                raise ValueError("Missing RSS pair")
            for samples in (a, b):
                validate(samples)
            return pair(*[f"{median(x):.0f} ({max(x)})" for x in (a, b)])

        print(f"| {case} | {rss(docs[0])} | {rss(docs[1])} | {counts('instructions')} | "
              f"{counts('allocs')} | {counts('bytes')} |")
    print()


def replays(path):
    doc = read(path / "replay.json")
    print("### Fresh process pairs\n")
    print("| Kit | Case | Median µs | p95 µs | IQR µs | Faster medians out of 6 |")
    print("| --- | --- | --- | --- | --- | --- |")
    for edition in ("lite", "complete"):
        base = read(path / (edition + "-1.json"))
        if doc["inputs"] != base["inputs"] or doc["host"] != base["host"]:
            raise ValueError("Replay uses different inputs or host")
        pairs = doc[edition]["pairs"]
        if len(pairs) != 6:
            raise ValueError("Expected six fresh process pairs")
        for name in ["check", "startup", *WORK]:
            wins = 0
            samples = {s: [] for s in SIDES}
            for block in pairs:
                for side in SIDES:
                    ns = block[side]["ns"][name]
                    if len(ns) != (30 if name in ("check", "startup") else 100):
                        raise ValueError("Missing replay data")
                    samples[side].extend(ns)
                wins += median(block["after"]["ns"][name]) < median(block["before"]["ns"][name])
            cols = [pair(f"{u/1e3:.1f}", f"{v/1e3:.1f}")
                    for u, v in zip(timing(samples["before"]), timing(samples["after"]), strict=True)]
            print(f"| {edition.title()} | {name} | {' | '.join(cols)} | {wins} |")
    print()


def resident(path):
    doc = read(path / "replay.json")
    print("### Resident pages after ten replies\n")
    print("| Kit | Case | Program | Other files | Anonymous mappings | Private dirty | PSS |")
    print("| --- | --- | --- | --- | --- | --- | --- |")
    for edition in ("lite", "complete"):
        for name, by_side in doc[edition]["resident_kib"].items():
            cols = []
            for field in ("program", "other_files", "anonymous", "private_dirty", "pss"):
                values = []
                for side in SIDES:
                    ns = [row[field] for row in by_side[side]]
                    if len(ns) != 30:
                        raise ValueError("Missing resident memory sample")
                    values.append(f"{median(ns):.0f}")
                cols.append(pair(*values))
            print(f"| {edition.title()} | {name} | {' | '.join(cols)} |")
    print()


def controls(path):
    affinity = read(path / "affinity.json")
    residency = read(path / "residency.json")
    print("### Same CPU controls\n")
    print("| Kit | Case | Median µs | p95 µs | IQR µs | Median changes by CPU |")
    print("| --- | --- | --- | --- | --- | --- |")
    for edition in ("lite", "complete"):
        base = read(path / (edition + "-1.json"))
        for doc in [affinity, residency]:
            if doc["inputs"] != base["inputs"] or doc["host"] != base["host"]:
                raise ValueError("Different inputs or host")
        for side in SIDES:
            if affinity[edition]["executables"][side] != base["results"][side]["program"]["sha256"]:
                raise ValueError("Different control executable")
        for name in ["startup", "integer", "array", "school", "parse", "digits", "text"]:
            changes = []
            pooled = {s: [] for s in SIDES}
            for cpu in map(str, base["host"]["cpus"]):
                data = {}
                for side in SIDES:
                    if name == "startup":
                        ns = residency[edition][cpu][side]["ns"]
                    else:
                        ns = affinity[edition]["cpus"][cpu][side][name]
                    if len(ns) != (100 if name == "startup" else 300):
                        raise ValueError("Unexpected control count")
                    data[side] = median(ns)
                    pooled[side].extend(ns)
                changes.append(change(data["before"], data["after"]))
            cols = [pair(f"{u/1e3:.1f}", f"{v/1e3:.1f}")
                    for u, v in zip(timing(pooled["before"]), timing(pooled["after"]), strict=True)]
            print(f"| {edition.title()} | {name} | {' | '.join(cols)} | {', '.join(changes)} |")
    print()


def report(path):
    slots = read(path / "slots.json")
    machine = None
    for edition in ("lite", "complete"):
        docs = measures(path, edition, slots)
        for doc in docs:
            machine = machine or doc["host"]
            if doc["host"] != machine:
                raise ValueError("Machine changed")
            table(doc)
        resources(path, edition, docs)
    replays(path)
    resident(path)
    controls(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    report(parser.parse_args().samples)
