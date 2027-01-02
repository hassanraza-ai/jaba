"""Isolate compiler effects by linking both generated C files to the same counting archive."""
import argparse
import json
from pathlib import Path
import subprocess as sp
import tempfile

from p3 import CFLAGS, ENV, LIBS, SIDES, WORK, command, inputs, kit, prepare, save, sha


def count(work, roots, archive):
    requests, _, hashes = inputs(work)
    info = prepare(work, roots)
    result = dict(counting_runtime=sha(archive), inputs=hashes)
    for side in SIDES:
        data = dict(c_sha256=info["lite", side]["c_sha256"], compiler=sha(roots["lite", side] / kit.CLI))
        command(["/usr/bin/clang-18", *CFLAGS, side + ".c", archive, *LIBS, "-o", side], work, ENV)
        for name, (request, answer) in zip(WORK, requests[0], strict=True):
            if name not in ("array", "school"):
                continue
            p = sp.run(["./" + side], cwd=work, env=dict(ENV, JABA_SLOT_METRICS="1"),
                       text=True, input=request + "\n", capture_output=True, check=True, timeout=15)
            if p.stdout != answer + "\n" or not p.stderr.startswith("JABA_SLOT_METRICS "):
                raise ValueError(p)
            stats = json.loads(p.stderr.removeprefix("JABA_SLOT_METRICS "))
            if stats["live"] or stats["allocations"] != stats["releases"]:
                raise ValueError(stats)
            data[name] = stats
        result[side] = data
    for name, appends in (("array", 1024), ("school", 256)):
        for key in ("allocations", "copy_calls", "releases"):
            if result["before"][name][key] - result["after"][name][key] != appends:
                raise ValueError((name, key, result))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--lite", type=Path, required=True, nargs=2)
    parser.add_argument("--complete", type=Path, required=True, nargs=2)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    roots = {(e, side): path.resolve(strict=True) for e in ("lite", "complete")
             for side, path in zip(SIDES, getattr(args, e), strict=True)}
    with tempfile.TemporaryDirectory() as tmp:
        save(args.output, count(Path(tmp), roots, args.archive.resolve(strict=True)))
