"""Run both processes and the caller on the same CPU, rotating across the original mask."""
import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile

from p3 import ENV, SIDES, WORK, alternating, command, host, inputs, kit, measure, prepare, save, sha, stop

CASES = ["integer", "array", "school", "parse", "digits", "text"]


def sample(work, requests, order):
    results = {side: {case: [] for case in CASES} for side in SIDES}
    with ExitStack() as stack:
        processes = {}
        for side in alternating(order):
            p = sp.Popen(["./" + side], cwd=work, env=ENV, stdin=sp.PIPE, stdout=sp.PIPE,
                         stderr=sp.PIPE, start_new_session=True)
            stack.callback(stop, p)
            processes[side] = p
        for i in range(306):
            for case in CASES:
                pair = requests[i % len(requests)][WORK.index(case)]
                for side in alternating(i + order):
                    ns = measure(processes[side], *pair)
                    if i >= 6:
                        results[side][case].append(ns)
        for p in processes.values():
            out, err = p.communicate(timeout=15)
            if p.returncode or out or err:
                raise ValueError((p.returncode, out[:80], err[:80]))
    return results


def control(work, roots, samples):
    requests, _, hashes = inputs(work)
    info = prepare(work, roots)
    machine = host(roots)
    doc = dict(host=machine, inputs=hashes, runner=sha(Path(__file__)))
    for edition in ("lite", "complete"):
        base = json.loads((samples / (edition + "-1.json")).read_text())
        if base["inputs"] != hashes or base["host"] != machine:
            raise ValueError("Different machine or workloads")
        for side in SIDES:
            if any(base["results"][side][k] != v for k, v in info[edition, side].items()):
                raise ValueError("Different kit")
            (work / side).unlink(missing_ok=True)
            (work / ("." + side + ".jaba-build")).unlink(missing_ok=True)
            command([roots[edition, side] / kit.CLI, "jor", "kra", "--release", "-o", side], work, ENV)
        doc[edition] = dict(executables={side: sha(work / side) for side in SIDES}, cpus={})
        for order, cpu in enumerate(machine["cpus"]):
            try:
                os.sched_setaffinity(0, {cpu})
                doc[edition]["cpus"][cpu] = sample(work, requests, order)
            finally:
                os.sched_setaffinity(0, machine["cpus"])
    return doc


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for edition in ("lite", "complete"):
        parser.add_argument("--" + edition, type=Path, required=True, nargs=2, metavar=tuple(SIDES))
    parser.add_argument("--samples", type=Path, required=True)
    args = parser.parse_args()
    roots = {(e, side): path.resolve(strict=True) for e in ("lite", "complete")
             for side, path in zip(SIDES, getattr(args, e), strict=True)}
    with tempfile.TemporaryDirectory() as tmp:
        save(args.samples / "affinity.json", control(Path(tmp), roots, args.samples))
