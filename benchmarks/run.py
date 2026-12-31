"""Ubuntu 24.04 comparison. Keep build, process startup, and requests separate."""
import argparse
import json
import os
from pathlib import Path
import platform
import select
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LANGUAGES = ["C", "Rust", "Go", "Python", "Jaba"]
CASES = ["integer", "text", "array", "parse", "tasks", "school"]


def fixtures(work):
    # Use the real S4 model and calculation, without interactive editing.
    roster = (ROOT / "examples/roster/src/main.jaba").read_text()
    head = roster[:roster.index("کار_وکړه نوملړ()")]
    count = roster[roster.index("کار_وکړه حساب_راپور("):roster.index("کار_وکړه راپور(")]
    text = (HERE / "work.jaba").read_text()
    start = text.index("## The runner")
    (work / "src").mkdir()
    (work / "src/main.jaba").write_text(text[:start]+head+count+text[text.index("کار_وکړه عدد("):])
    (work / "jaba.toml").write_text((ROOT / "examples/roster/jaba.toml").read_text())
    for ext in ("c", "rs", "py", "go"):
        shutil.copyfile(HERE / ("work."+ext), work / ("work."+ext))
    marks = [(i*37+13) % 101 for i in range(2048)]
    (work / "scores.txt").write_text("".join(f"{n}\n" for n in marks))
    pupils = ["1,حسن,0", "2,مريم,-1", "3,عمر,80", "4,حسن,-2"]
    for n in range(5, 257):
        name = ["حسن", "مريم", "عمر", "ګلالۍ", "احمد"][n%5]
        mark = -2 if n%11 == 0 else -1 if n%7 == 0 else n*37%101
        pupils.append(f"{n},{name},{mark}")
    (work / "school.txt").write_text("\n".join(pupils)+"\n")
    return sum(marks)


def cases(i, score_total):
    def cycle(n):
        # Closed form for 10,000 applications of x -> 17x + 3, modulo 1,000,003.
        modulus = 1000003
        m = pow(17, 10000, modulus)
        return (m*n + 3*(m-1)*pow(16, -1, modulus)) % modulus

    text = "پښتو بِ 👩‍💻 ۱۲۳ " * (240 + i)
    weight = sum((1024-j)*((37*j+2000+i)%101) for j in range(1024))
    return [(str(1000+i), str(cycle(1000+i))), ("t|"+text, str(len(text))),
            (str(2000+i), str(weight)), ("3000", str(score_total)),
            (str(4000+i), str(sum(cycle(4000+i+j) for j in range(4)))),
            ("5000", "198 34 24 10234")]


def command(args, work, env):
    p = sp.run(args, cwd=work, env=env, capture_output=True, text=True, timeout=120)
    if p.returncode or p.stderr:
        raise RuntimeError((args, p.returncode, p.stderr[:1500]))
    return p.stdout.strip()


def measured(cmd, work, env, total, rounds):
    start_ms = []
    for _ in range(rounds):
        t = time.perf_counter_ns()
        p = sp.run(cmd, cwd=work, env=env, input="0\n", capture_output=True, timeout=15, text=True)
        start_ms.append((time.perf_counter_ns()-t)/1e6)
        assert (p.returncode, p.stdout, p.stderr) == (0, "0\n", ""), (cmd, p)
    rss = work / "rss"
    proc = sp.Popen(["/usr/bin/time", "-o", rss, "-f", "%M", *cmd], stdin=sp.PIPE,
                    stdout=sp.PIPE, cwd=work, env=env, stderr=sp.PIPE, start_new_session=True)
    samples = {name: [] for name in CASES}
    try:
        for i in range(rounds+3):
            for name, (request, expected) in zip(CASES, cases(i, total), strict=True):
                data = (request+"\n").encode()
                t = time.perf_counter_ns()
                proc.stdin.write(data)
                proc.stdin.flush()
                if not select.select([proc.stdout], [], [], 12)[0]:
                    raise TimeoutError((cmd, name, i))
                actual = proc.stdout.readline()
                us = (time.perf_counter_ns()-t)/1e3
                assert actual == (expected+"\n").encode(), (cmd, name, expected, actual[:100])
                if i >= 3:
                    samples[name].append(us)
        proc.stdin.close()
        assert proc.wait(timeout=15) == 0
        assert not proc.stdout.read() and not proc.stderr.read()
    finally:
        if proc.poll() is None:
            os.killpg(proc.pid, 9)
            proc.wait()
    return dict(start_ms=start_ms, request_us=samples, rss_kib=int(rss.read_text()))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("compiler", type=Path)
    parser.add_argument("--samples", type=Path)
    args = parser.parse_args()
    cli = str(args.compiler.resolve(strict=True))
    rounds = 30 if args.samples else 1
    results = dict(host=platform.platform(), cpu=next(x.split(":")[-1].strip()
                  for x in Path("/proc/cpuinfo").read_text().splitlines() if "model name" in x),
                  cpus=sorted(os.sched_getaffinity(0)), languages={})
    if args.samples and args.samples.exists():
        parser.error("choose a new output file")
    with tempfile.TemporaryDirectory() as d:
        work = Path(d)
        total = fixtures(work)
        env = dict(os.environ, GOCACHE=str(work/"gocache"), GOMAXPROCS="4", JABA_WORKERS="4",
                   GOPROXY="off", GO111MODULE="off", PYTHONUTF8="1")
        env.pop("JABA_NO_SLOT_OPT", None)
        builds = {
            "C": (["clang-18", "-std=c17", "-O2", "-ftrapv", "-pthread", "work.c", "-o", "capp"], ["./capp"]),
            "Rust": (["rustc", "--edition=2024", "-C", "opt-level=2", "-C", "overflow-checks=yes", "work.rs", "-o", "rapp"], ["./rapp"]),
            "Go": (["go", "build", "-o", "gapp", "work.go"], ["./gapp"]),
            "Python": (["python3", "-c", "import py_compile; py_compile.compile('work.py','work.pyc',doraise=True)"], ["python3", "work.pyc"]),
            "Jaba": ([cli, "jor", "kra", "--release", "-o", "japp"], ["./japp"]),
        }
        for name in LANGUAGES:
            build, run = builds[name]
            version = command([build[0], "version" if name == "Go" else "--version"], work, env).splitlines()[0]
            times = []
            for j in range(rounds+1):
                t = time.perf_counter_ns()
                command(build, work, env)
                times.append((time.perf_counter_ns()-t)/1e6)
                if j == 0:
                    # Stop on wrong answers before collecting timing samples.
                    measured(run, work, env, total, 1)
            data = measured(run, work, env, total, rounds)
            data.update(version=version, build=build[1:], first_build_ms=times[0], warm_build_ms=times[1:],
                        bytes=(work/run[-1]).stat().st_size)
            results["languages"][name] = data
            print(name, version, "verified", rounds, "rounds", flush=True)
    if args.samples:
        with args.samples.open("x") as output:
            json.dump(results, output, indent=2)
            output.write("\n")
        for name, metrics in results["languages"].items():
            print(name, [round(statistics.median(xs), 2) for xs in metrics["request_us"].values()])


if __name__ == "__main__":
    main()
