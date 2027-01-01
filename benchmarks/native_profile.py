"""Profile two trusted Ubuntu release compilers with the same runtime archive."""
import argparse
import json
import os
from pathlib import Path
import platform
import re
import subprocess as sp
import tempfile
import time

from paired import sha
from run import CASES, cases, command, fixtures


def checked(work, label, env, requests, *options):
    result = sp.run(["valgrind", "--error-exitcode=88", *options, "./" + label],
                    input="".join(q + "\n" for q, _ in requests), cwd=work, env=env,
                    text=True, capture_output=True, timeout=120, check=True)
    if result.stdout != "".join(answer + "\n" for _, answer in requests):
        raise ValueError((label, result.stdout[:120], result.stderr[:500]))
    return result.stderr


def profile(work, paths):
    total = fixtures(work)
    env = dict(os.environ, JABA_WORKERS="4", LC_ALL="C.UTF-8")
    for key in ("JABA_NO_SLOT_OPT", "JABA_SLOT_METRICS"):
        env.pop(key, None)
    results = {key: dict(compiler=sha(cli), runtime=sha(cli.with_name("libjaba_runtime.a")),
                         build_ns=[], instructions={}) for key, cli in paths.items()}
    if results["before"]["runtime"] != results["after"]["runtime"]:
        raise ValueError("Expected the same adjacent runtime archive")
    # Capture C only on the untimed warmup. Each timed build starts a new CLI.
    wrapper = work / "clang-18"
    wrapper.write_text("""#!/bin/sh
set -eu
for arg do
    case "$arg" in *.c) cp "$arg" capture.c ;; esac
done
exec /usr/bin/clang-18 "$@"
""")
    wrapper.chmod(0o700)
    for i in range(7):
        for label in (list(paths) if i % 2 else reversed(paths)):
            cmd = [paths[label], "jor", "kra", "--release", "-o", label]
            data = results[label]
            if not i:
                command(cmd, work, dict(env, PATH=str(work) + os.pathsep + env["PATH"]))
                data["c_bytes"] = (work / "capture.c").stat().st_size
                (work / "capture.c").unlink()
                continue
            # Remove only outputs from our previous build in this private directory.
            (work / label).unlink()
            (work / ("." + label + ".jaba-build")).unlink()
            start = time.perf_counter_ns()
            command(cmd, work, env)
            data["build_ns"].append(time.perf_counter_ns() - start)
    for label, data in results.items():
        data["exe_bytes"] = (work / label).stat().st_size
        data["executable"] = sha(work / label)
        for name, pair in zip(CASES, cases(0, total), strict=True):
            report = work / "profile"
            checked(work, label, env, [pair] * 10,
                    "--tool=callgrind", "--callgrind-out-file=" + str(report))
            lines = report.read_text().splitlines()
            if "events: Ir" not in lines:
                raise ValueError("Expected instruction counts")
            data["instructions"][name] = int(next(s[8:] for s in lines if s.startswith("totals: ")))
            report.unlink()
        log = checked(work, label, env, cases(0, total) * 10, "--tool=memcheck",
                      "--leak-check=full", "--errors-for-leak-kinds=definite,indirect,possible")
        if "ERROR SUMMARY: 0 errors" not in log:
            raise ValueError(log)
        counts = re.search(r"total heap usage: ([\d,]+) allocs, ([\d,]+) frees, ([\d,]+) bytes", log)
        data["memcheck"] = dict(zip(["allocs", "frees", "bytes"],
                                     [int(v.replace(",", "")) for v in counts.groups()], strict=True))
        data["memcheck"]["summary"] = [s.split("== ")[-1].strip() for s in log.splitlines()
                                       if "lost:" in s or "reachable:" in s or "ERROR SUMMARY" in s]
    return dict(host=platform.platform(), cpus=sorted(os.sched_getaffinity(0)),
                clang=command(["/usr/bin/clang-18", "--version"], work, env).splitlines()[0],
                valgrind=command(["valgrind", "--version"], work, env), results=results)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--samples", type=Path, required=True)
    args = parser.parse_args()
    if args.samples.exists():
        parser.error("Use a new output path")
    with tempfile.TemporaryDirectory() as tmp:
        report = profile(Path(tmp), dict(before=args.before.resolve(strict=True),
                                         after=args.after.resolve(strict=True)))
    with args.samples.open("x") as output:
        json.dump(report, output, indent=2)
        output.write("\n")
    print(json.dumps(report, indent=2))
