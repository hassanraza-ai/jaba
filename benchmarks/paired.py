"""Compare two fresh Linux release builds on the same requests in alternating order."""

import argparse
from contextlib import ExitStack
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import select
import signal
import statistics
import subprocess as sp
import tempfile
import time

from run import CASES, cases, command, fixtures


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def measure(proc, request, expected):
    data = (request + "\n").encode()
    start = time.perf_counter_ns()
    proc.stdin.write(data)
    proc.stdin.flush()
    # Even a partial reply must have a deadline.
    answer = bytearray()
    while not answer.endswith(b"\n"):
        limit = 12 - (time.perf_counter_ns() - start) / 1e9
        if limit <= 0 or not select.select([proc.stdout], [], [], limit)[0]:
            raise TimeoutError(request[:40])
        block = os.read(proc.stdout.fileno(), 4096)
        if not block or len(answer) + len(block) > 4096:
            raise RuntimeError("Incomplete or excessive output")
        answer.extend(block)
    elapsed = time.perf_counter_ns() - start
    if answer != (expected + "\n").encode():
        raise RuntimeError((request[:40], expected, answer[:80]))
    return elapsed


def stop(proc):
    if proc.poll() is None:
        os.killpg(proc.pid, signal.SIGKILL)
        proc.wait()


def compare(paths, rounds, work):
    total = fixtures(work)
    env = dict(os.environ, JABA_WORKERS="4")
    for key in ("JABA_NO_SLOT_OPT", "JABA_SLOT_METRICS"):
        env.pop(key, None)
    results = {}
    # Compile both before timing either. Resolve the runtime as the Linux driver does.
    for label, cli in paths.items():
        lib = next((p / "libjaba_runtime.a" for p in [cli.parent, cli.parent.parent / "lib"]
                    if (p / "libjaba_runtime.a").is_file()), None)
        if lib is None:
            raise ValueError(f"{label} runtime unavailable")
        command([cli, "jor", "kra", "--release", "-o", label], work, env)
        results[label] = dict(compiler=sha(cli), runtime=sha(lib), executable=sha(work / label),
                              ns={case: [] for case in CASES})
    with ExitStack() as stack:
        procs = {}
        for label in paths:
            proc = sp.Popen(["/usr/bin/time", "-o", label + ".rss", "-f", "%M", "./" + label],
                            cwd=work, env=env, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.PIPE,
                            start_new_session=True)
            stack.callback(stop, proc)
            procs[label] = proc
        for i in range(rounds + 4):
            for name, pair in zip(CASES, cases(i % 33, total), strict=True):
                for label in (list(paths) if i % 2 == 0 else list(reversed(paths))):
                    ns = measure(procs[label], *pair)
                    if i >= 4:
                        results[label]["ns"][name].append(ns)
        for label, proc in procs.items():
            out, err = proc.communicate(timeout=15)
            if proc.returncode or out or err:
                raise RuntimeError((label, proc.returncode, out[:80], err[:80]))
            results[label]["rss_kib"] = int((work / (label + ".rss")).read_text())
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--rounds", type=int, default=100)
    parser.add_argument("--samples", type=Path, required=True)
    args = parser.parse_args()
    if args.rounds < 30 or args.rounds % 2 or args.samples.exists():
        parser.error("Use an even count >= 30 and a new output path")
    with tempfile.TemporaryDirectory() as tmp:
        results = compare(dict(before=args.before.resolve(strict=True),
                               after=args.after.resolve(strict=True)), args.rounds, Path(tmp))
    with args.samples.open("x") as stream:
        json.dump(dict(host=platform.platform(), cpus=sorted(os.sched_getaffinity(0)),
                       rounds=args.rounds, warmups=4, results=results), stream)
        stream.write("\n")
    for label, result in results.items():
        print(label, "peak KiB", result["rss_kib"], "median / p95 microseconds")
        for case, values in result["ns"].items():
            print(case, statistics.median(values) / 1000, sorted(values)[math.ceil(.95*len(values))-1] / 1000)


if __name__ == "__main__":
    main()
