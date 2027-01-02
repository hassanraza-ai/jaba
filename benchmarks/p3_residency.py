"""Follow the observed resident page change through startup and a long array session."""
import argparse
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile

from p3 import ENV, SIDES, WORK, alternating, command, host, inputs, kit, measure, save, sha, stop, trial
from p3_replay import mappings


def observe(work, side, pair):
    result = {}
    with sp.Popen(["./" + side], cwd=work, env=ENV, stdin=sp.PIPE, stdout=sp.PIPE,
                  stderr=sp.PIPE, start_new_session=True) as p:
        try:
            for i in range(1, 1001):
                measure(p, *pair)
                if i in (1, 10, 100, 1000):
                    result[i] = mappings(p.pid, work / side)
            out, err = p.communicate(timeout=15)
            if p.returncode or out or err:
                raise ValueError((p.returncode, out[:80], err[:80]))
        finally:
            stop(p)
    return result


def profile(work, args):
    requests, _, hashes = inputs(work)
    roots = {(edition, side): path.resolve(strict=True) for edition in ("lite", "complete")
             for side, path in zip(SIDES, getattr(args, edition), strict=True)}
    machine = host(roots)
    result = dict(host=machine, inputs=hashes, runner=sha(Path(__file__)))
    for edition in ("lite", "complete"):
        base = json.loads((args.samples / (edition + "-1.json")).read_text())
        if base["inputs"] != hashes or base["host"] != machine:
            raise ValueError("Workload or host changed")
        for side in SIDES:
            (work / side).unlink(missing_ok=True)
            (work / ("." + side + ".jaba-build")).unlink(missing_ok=True)
            command([roots[edition, side] / kit.CLI, "jor", "kra", "--release", "-o", side], work, ENV)
            if sha(work / side) != base["results"][side]["program"]["sha256"]:
                raise ValueError("Different executable")
        result[edition] = {}
        for order, cpu in enumerate(machine["cpus"]):
            data = {s: dict(ns=[]) for s in SIDES}
            try:
                os.sched_setaffinity(0, {cpu})
                for i in range(104):
                    for side in alternating(i + order):
                        ns = trial(work, ["./" + side], ("0\n", "0\n"))
                        if i >= 4:
                            data[side]["ns"].append(ns)
                for side in alternating(order):
                    data[side]["kib"] = observe(work, side, requests[0][WORK.index("array")])
            finally:
                os.sched_setaffinity(0, machine["cpus"])
            result[edition][cpu] = data
    save(args.samples / "residency.json", result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for edition in ("lite", "complete"):
        parser.add_argument("--" + edition, type=Path, required=True, nargs=2, metavar=tuple(SIDES))
    parser.add_argument("--samples", type=Path, required=True)
    with tempfile.TemporaryDirectory() as tmp:
        profile(Path(tmp), parser.parse_args())
