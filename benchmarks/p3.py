"""Paired Ubuntu Lite and Complete measurements on trusted, matching kit inventories."""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess as sp
import sys
import tempfile
import time

from paired import measure, sha, stop
from run import CASES, ROOT, cases, command, fixtures

sys.path.extend([str(ROOT / "scripts"), str(ROOT / "tests")])
import kit
from slot_metrics import roster

SIDES = ("before", "after")
WORK = [*CASES, "digits"]
PHASES = ["check", "compile", "link", "build", "startup", "roster"]
CFLAGS = ["-std=c17", "-O2"]
LIBS = ["-Wl,--gc-sections", "-Wl,--strip-debug", "-ldl", "-lpthread", "-lm"]
ZIG = ["cc", "-target", "x86_64-linux-gnu.2.39"]
ENV = {k: os.environ[k] for k in ("PATH", "HOME")}
ENV.update(JABA_WORKERS="4", LC_ALL="C.UTF-8")


def fingerprint(text):
    return hashlib.sha256(text.encode()).hexdigest()


def inputs(work):
    total = fixtures(work)
    path = work / "src/main.jaba"
    digits = "0123456789" * 100
    marker = "    که n == ۵۰۰۰ نو"
    extra = f'    که n == ۶۰۰۰ نو\n        وليکه(ليک.پښتو_شمېرې("{digits}"))\n'
    path.write_text("راوړه ليک\n" + path.read_text().replace(marker, extra + marker))
    expected = digits.translate(str.maketrans("0123456789", "۰۱۲۳۴۵۶۷۸۹"))
    requests = [cases(i, total) + [("6000", expected)] for i in range(33)]
    data, answer, _ = roster()
    hashes = {name: sha(work / name) for name in ("src/main.jaba", "scores.txt", "school.txt", "jaba.toml")}
    hashes.update(questions_answers=fingerprint(json.dumps(requests)),
                  roster=sha(ROOT / "examples/roster/src/main.jaba"),
                  roster_input=fingerprint(data), roster_output=fingerprint(answer))
    return requests, (data, answer), hashes


def trial(work, cmd, payload=None):
    start = time.perf_counter_ns()
    if payload is None:
        command(cmd, work, ENV)
    else:
        data, answer = payload
        p = sp.run(cmd, cwd=work, env=ENV, input=data.encode(), capture_output=True, timeout=120, check=True)
        if p.stdout != answer.encode() or p.stderr:
            raise ValueError((cmd, p.stdout[:100], p.stderr[:200]))
    return time.perf_counter_ns() - start


def prepare(work, roots):
    info = {}
    for (edition, side), root in roots.items():
        meta = kit.verify(root)
        if bool(meta.get("toolchain")) != (edition == "complete"):
            raise ValueError(edition)
        info[edition, side] = dict(revision=meta["revision"], manifest=sha(root / kit.MANIFEST),
                                   compiler=sha(root / kit.CLI), runtime=sha(root / kit.RUNTIME))
    wrapper = work / "capture"
    wrapper.write_text("""#!/bin/sh
set -eu
for arg do
    case "$arg" in *.c) cp "$arg" "$CAPTURE" ;; esac
done
exec /usr/bin/clang-18 "$@"
""")
    wrapper.chmod(0o700)
    for side in SIDES:
        lite, full = [info[edition, side] for edition in ("lite", "complete")]
        if any(lite[k] != full[k] for k in ("revision", "compiler", "runtime")):
            raise ValueError("Use matching compiler and runtime builds within each pair")
        c = work / (side + ".c")
        command([roots["lite", side] / kit.CLI, "jor", "kra", "--release", "-o", "capture-" + side],
                work, dict(ENV, JABA_CC=str(wrapper), CAPTURE=str(c)))
        count = c.read_text().count(",append_move(&")
        if count != (2 if side == "after" else 0):
            raise ValueError(("unexpected optimized sites", side, count))
        lite["c_sha256"] = full["c_sha256"] = sha(c)
    return info


def alternating(index):
    return SIDES[::1 if index % 2 == 0 else -1]


def builds(work, kits, data, repeat, rounds, roster_io):
    for side in SIDES:
        cli = kits[side] / kit.CLI
        command([cli, "jor", "kra", ROOT / "examples/roster/src/main.jaba", "--release",
                 "-o", side + "-roster"], work, ENV)
    for i in range(rounds + 2):
        for side in alternating(i + repeat):
            root = kits[side]
            cli, lib = root / kit.CLI, root / kit.RUNTIME
            complete = (root / "toolchain").is_dir()
            cc = [root / "toolchain/zig", *ZIG] if complete else ["/usr/bin/clang-18"]
            link = [*cc, *(["-lunwind"] if complete else []), side + ".o", lib, *LIBS]
            for name in (side, "." + side + ".jaba-build", side + ".o", side + "-split"):
                (work / name).unlink(missing_ok=True)
            for key, cmd, payload in [
                ("check", [cli, "wagora"], None),
                ("compile", [*cc, *CFLAGS, "-c", side + ".c", "-o", side + ".o"], None),
                ("link", [*link, "-o", side + "-split"], None),
                ("build", [cli, "jor", "kra", "--release", "-o", side], None),
                ("startup", ["./" + side], ("0\n", "0\n")),
                ("roster", ["./" + side + "-roster"], roster_io),
            ]:
                ns = trial(work, cmd, payload)
                if i >= 2:
                    data[side]["ns"][key].append(ns)
            if i == 0:
                trial(work, ["./" + side + "-split"], ("5000\n", "198 34 24 10234\n"))
    for side in SIDES:
        for key, suffix in [("program", ""), ("register", "-roster")]:
            path = work / (side + suffix)
            data[side][key] = dict(sha256=sha(path), size=path.stat().st_size)


def runtime(work, data, repeat, rounds, requests):
    with ExitStack() as stack:
        procs = {}
        for side in alternating(repeat):
            p = sp.Popen(["./" + side], cwd=work, env=ENV, stdin=sp.PIPE, stdout=sp.PIPE,
                         stderr=sp.PIPE, start_new_session=True)
            stack.callback(stop, p)
            procs[side] = p
        for i in range(rounds + 6):
            for name, pair in zip(WORK, requests[i % len(requests)], strict=True):
                for side in alternating(i + repeat):
                    ns = measure(procs[side], *pair)
                    if i >= 6:
                        data[side]["ns"][name].append(ns)
        for proc in procs.values():
            out, err = proc.communicate(timeout=15)
            if proc.returncode or out or err:
                raise RuntimeError((proc.returncode, out[:80], err[:80]))


def batches(requests, roster_io):
    for name, (q, a) in zip(WORK, requests[0], strict=True):
        yield name, "", ((q + "\n") * 10, (a + "\n") * 10)
    yield "roster", "-roster", roster_io


def memory(work, data, repeat, rounds, requests, roster_io):
    for name, suffix, payload in batches(requests, roster_io):
        for i in range(rounds + 2):
            for side in alternating(i + repeat):
                trial(work, ["/usr/bin/time", "-o", "rss", "-f", "%M", "./" + side + suffix], payload)
                if i >= 2:
                    data[side]["rss_kib"][name].append(int((work / "rss").read_text()))


def profile(work, side, requests, roster_io):
    result = {}
    for name, suffix, (data, answer) in batches(requests, roster_io):
        path = "./" + side + suffix
        args = ["valgrind", "--fair-sched=yes", "--error-exitcode=88"]
        report = work / "profile"
        trial(work, [*args, "--tool=callgrind", "--callgrind-out-file=" + str(report),
                     "--log-file=call.log", path], (data, answer))
        lines = report.read_text().splitlines()
        if "events: Ir" not in lines:
            raise ValueError("No instruction counts")
        ir = int(next(s[8:] for s in lines if s.startswith("totals: ")))
        trial(work, [*args, "--tool=memcheck", "--leak-check=full", "--log-file=mem.log",
                     "--errors-for-leak-kinds=definite,indirect,possible", path], (data, answer))
        log = (work / "mem.log").read_text()
        counts = re.search(r"total heap usage: ([\d,]+) allocs, ([\d,]+) frees, ([\d,]+) bytes", log)
        if not counts or "ERROR SUMMARY: 0 errors" not in log:
            raise ValueError(log)
        allocs, frees, size = (int(v.replace(",", "")) for v in counts.groups())
        result[name] = dict(instructions=ir, allocs=allocs, frees=frees, bytes=size,
                            summary=[s.split("== ")[-1].strip() for s in log.splitlines()
                                     if "lost:" in s or "reachable:" in s or "ERROR SUMMARY" in s])
    return result


def host(roots):
    def version(*args):
        return command(args, ROOT, ENV).splitlines()[0]

    cpu = next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
               if line.startswith("model name"))
    return dict(system=platform.platform(), os=platform.freedesktop_os_release()["PRETTY_NAME"],
                cpu=cpu, cpus=sorted(os.sched_getaffinity(0)), quota=Path("/sys/fs/cgroup/cpu.max").read_text().strip(),
                clang=version("/usr/bin/clang-18", "--version"), rust=version("rustc", "--version"),
                ld=version("ld", "--version"), python=platform.python_version(), workers=ENV["JABA_WORKERS"],
                zig=version(roots["complete", "before"] / "toolchain/zig", "version"),
                valgrind=version("valgrind", "--version"), cflags=CFLAGS, libraries=LIBS, release=True,
                complete=[*ZIG, "-lunwind"], runner=sha(Path(__file__)),
                fixture_code=sha(ROOT / "benchmarks/run.py"), pairing=sha(ROOT / "benchmarks/paired.py"),
                register_code=sha(ROOT / "tests/slot_metrics.py"),
                memory_limit=Path("/sys/fs/cgroup/memory.max").read_text().strip())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for edition in ("lite", "complete"):
        parser.add_argument("--" + edition, type=Path, required=True, nargs=2, metavar=tuple(SIDES))
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--rounds", type=int, default=30)
    parser.add_argument("--requests", type=int, default=300)
    args = parser.parse_args()
    if any(n < 30 or n % 2 for n in [args.rounds, args.requests]):
        parser.error("Use even counts of at least 30")
    roots = {(e, side): path.resolve(strict=True) for e in ("lite", "complete")
             for side, path in zip(SIDES, getattr(args, e), strict=True)}
    args.output.mkdir()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        requests, roster_io, hashes = inputs(work)
        info = prepare(work, roots)
        machine = host(roots)
        for repeat in range(2):
            for edition in ("lite", "complete")[::1 if repeat == 0 else -1]:
                started = time.time_ns()
                print(time.ctime(), edition, repeat + 1, flush=True)
                kits = {side: roots[edition, side] for side in SIDES}
                data = {side: dict(**info[edition, side], ns={k: [] for k in PHASES + WORK},
                                   rss_kib={k: [] for k in WORK + ["roster"]}) for side in SIDES}
                builds(work, kits, data, repeat, args.rounds, roster_io)
                runtime(work, data, repeat, args.requests, requests)
                memory(work, data, repeat, args.rounds, requests, roster_io)
                doc = dict(host=machine, inputs=hashes, edition=edition, run=repeat+1, results=data,
                           started_ns=started, finished_ns=time.time_ns())
                save(args.output / f"{edition}-{repeat+1}.json", doc)
                if repeat == 0:
                    profiles = {side: profile(work, side, requests, roster_io) for side in SIDES}
                    save(args.output / f"{edition}-profile.json", profiles)


def save(path, doc):
    with path.open("x") as out:
        json.dump(doc, out, sort_keys=True, separators=(",", ":"))
        out.write("\n")


if __name__ == "__main__":
    main()
