"""Compare stock and instrumented runtime pairs on the S4 school workload."""
import argparse
from decimal import Decimal, ROUND_HALF_EVEN
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
import time


def roster(size=256):
    """Deterministic fictional pupils, duplicate names, zero and missing marks."""
    assert 5 <= size <= 2048
    commands = []
    pupils = [(1, "حسن", 0), (2, "مريم", "غيرحاضر"), (3, "عمر", 80), (4, "حسن", "بې نمرې")]
    for number in range(5, size + 1):
        name = ["حسن", "مريم", "عمر", "ګلالۍ", "احمد"][number % 5]
        commands.append(f"داخل،{number}،{name}")
        if number % 11 == 0:
            mark = "بې نمرې"
        elif number % 7 == 0:
            mark = "غيرحاضر"
            commands.append(f"غيرحاضر،{number}")
        else:
            mark = number * 37 % 101
            commands.append(f"نمرې،{number}،{mark}")
        pupils.append((number, name, mark))

    def row(pupil):
        return " — ".join(map(str, pupil))

    graded = [p for p in pupils if isinstance(p[2], int)]
    absent = sum(p[2] == "غيرحاضر" for p in pupils)
    total = sum(p[2] for p in graded)
    mean = (Decimal(total) / len(graded)).quantize(Decimal("0.01"), rounding=ROUND_HALF_EVEN)
    report = [f"حاضر — {len(graded)}", f"غيرحاضر — {absent}",
              f"بې نمرې — {size-len(graded)-absent}", f"اوسط — {mean:.2f}".removesuffix("0")]
    commands.extend(["راپور", "پيل", "نمرې،۱،۱۰۰", "غيرحاضر،۳", "داخل،9999،احمد",
                     "نمرې،۲،۱۰۱", "لټون،۱", "لغوه", "راپور", "نوملړ", "ترتيب", "بس"])
    lines = [row(p) for p in pupils[:4]] + report + [
        "بدلونونه پيل شول", "غلطي — د ۰ نه تر ۱۰۰ پورې نمرې وليکه",
        "1 — حسن — 100", "بدلونونه لغوه شول",
    ] + report + [row(p) for p in pupils] + [row(p) for p in sorted(graded, key=lambda p: p[2])]
    return ("\n".join(commands)+"\n", "\n".join(lines)+"\n",
            dict(pupils=size, graded=len(graded), absent=absent, total=total, mean=str(mean)))


def run(*cmd, **options):
    return subprocess.run(cmd, text=True, capture_output=True, timeout=60, **options)


def check_pair(normal, instrumented, samples):
    root = Path(__file__).resolve().parents[1]
    source = root / "examples/roster/src/main.jaba"
    stdin, expected, dataset = roster()
    result = {"host": platform.platform(), "dataset": dataset}
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        fault = work / "bounds.jaba"
        fault.write_text('xs = ["مريم"]\nوليکه(xs[۰])\nوليکه(xs[۱])\n')
        env = os.environ.copy()
        env.pop("JABA_NO_SLOT_OPT", None)
        env.pop("JABA_SLOT_METRICS", None)
        modes = ["baseline", "optimized"]
        faults = []
        for mode in modes:
            result[mode] = {"elapsed_ms": [], "rss_kib": []}
            opts = dict(env, JABA_NO_SLOT_OPT="1") if mode == "baseline" else env
            for name, cli, program in [("count", instrumented, source), ("fault", instrumented, fault),
                                       (mode, normal, source)]:
                app = work / name
                build = run(cli, "jor", "kra", program, "--release", "-o", app, env=opts, cwd=tmp)
                assert build.returncode == 0, build.stderr
                if name == mode:
                    continue
                proc = run(app, input=stdin, env=dict(env, JABA_SLOT_METRICS="1"))
                header, _, diagnostic = proc.stderr.partition("\n")
                assert header.startswith("JABA_SLOT_METRICS "), proc.stderr
                counts = json.loads(header.split(" ", 1)[1])
                assert counts["allocations"] == counts["releases"] > 0 and not counts["live"], counts
                if name == "fault":
                    assert proc.returncode == 3 and "J5004" in diagnostic and proc.stdout == "مريم\n"
                    faults.append(diagnostic)
                else:
                    assert (proc.returncode, proc.stdout, diagnostic) == (0, expected, ""), proc.stderr
                result[mode][name] = counts
        assert faults[0] == faults[1]
        for key in ["copy_calls", "drop_calls", "allocations"]:
            assert result["optimized"]["count"][key] < result["baseline"]["count"][key], result
        for i in range(3 + (30 if samples else 1)):
            for mode in modes[::1 if i%2 else -1]:
                start = time.perf_counter_ns()
                proc = run("/usr/bin/time", "-f", "%M", work / mode, input=stdin, env=env)
                ms = (time.perf_counter_ns() - start)/1e6
                assert (proc.returncode, proc.stdout) == (0, expected), proc.stderr
                if i >= 3:
                    result[mode]["elapsed_ms"].append(round(ms, 4))
                    result[mode]["rss_kib"].append(int(proc.stderr))
    if samples:
        with samples.open("x") as output:
            output.write(json.dumps(result, indent=2, ensure_ascii=False)+"\n")
    print(dataset)
    for mode in modes:
        data = result[mode]
        print(mode, data["count"])
        if samples:
            ordered = sorted(data["elapsed_ms"])
            print("median ms", (ordered[14]+ordered[15])/2, "p95 ms", ordered[28],
                  "max RSS KiB", max(data["rss_kib"]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("compiler", type=Path)
    parser.add_argument("instrumented", type=Path)
    parser.add_argument("--samples", type=Path)
    args = parser.parse_args()
    check_pair(args.compiler.resolve(strict=True), args.instrumented.resolve(strict=True), args.samples)
