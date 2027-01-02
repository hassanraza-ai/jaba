"""Repeat warm requests across fresh process pairs to check scheduling sensitivity."""
import argparse
import json
from pathlib import Path
import subprocess as sp
import tempfile

from paired import measure, stop

from p3 import ENV, SIDES, WORK, alternating, command, host, inputs, kit, prepare, runtime, save, sha, trial


def mappings(pid, exe):
    """Linux smaps describes resident pages while the program awaits the next request."""
    mapped = dict(program=0, other_files=0, anonymous=0, private_dirty=0, pss=0)
    for line in Path(f"/proc/{pid}/smaps").read_text().splitlines():
        fields = line.split(maxsplit=5)
        if "-" in fields[0] and ":" not in fields[0]:
            path = fields[5] if len(fields) == 6 else ""
            section = "program" if path == str(exe) else "other_files" if path.startswith("/") else "anonymous"
        elif fields[0] == "Rss:":
            mapped[section] += int(fields[1])
        elif fields[0] == "Private_Dirty:":
            mapped["private_dirty"] += int(fields[1])
        elif fields[0] == "Pss:":
            mapped["pss"] += int(fields[1])
    if not mapped["program"] or not mapped["pss"]:
        raise ValueError(mapped)
    return mapped


def resident(work, requests):
    results = {}
    for name in ("integer", "array", "parse", "school"):
        pair = requests[0][WORK.index(name)]
        results[name] = {side: [] for side in SIDES}
        for i in range(32):
            for side in alternating(i):
                with sp.Popen(["./" + side], cwd=work, env=ENV, stdin=sp.PIPE, stdout=sp.PIPE,
                              stderr=sp.PIPE, start_new_session=True) as proc:
                    try:
                        for _ in range(10):
                            measure(proc, *pair)
                        observation = mappings(proc.pid, work / side)
                        out, err = proc.communicate(timeout=10)
                        if proc.returncode or out or err:
                            raise ValueError((proc.returncode, out[:80], err[:80]))
                        if i >= 2:
                            results[name][side].append(observation)
                    finally:
                        stop(proc)
    return results


def replay(work, roots, samples):
    requests, _, hashes = inputs(work)
    info = prepare(work, roots)
    machine = host(roots)
    result = dict(host=machine, runner=sha(Path(__file__)), inputs=hashes)
    for edition in ("lite", "complete"):
        base = json.loads((samples / (edition + "-1.json")).read_text())
        if base["inputs"] != hashes or base["host"] != machine:
            raise ValueError("Different inputs or machine")
        builds = {}
        for side in SIDES:
            if any(base["results"][side][k] != v for k, v in info[edition, side].items()):
                raise ValueError("Different kit")
            cli = roots[edition, side] / kit.CLI
            (work / side).unlink(missing_ok=True)
            (work / ("." + side + ".jaba-build")).unlink(missing_ok=True)
            command([cli, "jor", "kra", "--release", "-o", side], work, ENV)
            builds[side] = sha(work / side)
        result[edition] = dict(executables=builds, pairs=[])
        for start in range(6):
            data = {side: dict(ns={k: [] for k in ["check", "startup", *WORK]}) for side in SIDES}
            for i in range(32):
                for side in alternating(i + start):
                    check = trial(work, [roots[edition, side] / kit.CLI, "wagora"])
                    ns = trial(work, ["./" + side], ("0\n", "0\n"))
                    if i >= 2:
                        data[side]["ns"]["check"].append(check)
                        data[side]["ns"]["startup"].append(ns)
            runtime(work, data, start, 100, requests)
            result[edition]["pairs"].append(data)
        print(edition, "timed", flush=True)
        result[edition]["resident_kib"] = resident(work, requests)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for edition in ("lite", "complete"):
        parser.add_argument("--" + edition, type=Path, required=True, nargs=2, metavar=tuple(SIDES))
    parser.add_argument("--samples", type=Path, required=True)
    args = parser.parse_args()
    roots = {(e, side): path.resolve(strict=True) for e in ("lite", "complete")
             for side, path in zip(SIDES, getattr(args, e), strict=True)}
    with tempfile.TemporaryDirectory() as tmp:
        save(args.samples / "replay.json", replay(Path(tmp), roots, args.samples))
