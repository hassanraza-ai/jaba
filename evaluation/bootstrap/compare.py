"""Build a Jaba expression compiler, then compile its C output and compare."""

from pathlib import Path
import subprocess as sp
import sys
import tempfile

base = Path(__file__).resolve().parent
cli = Path(sys.argv[1]).resolve()
valid = {
    "2 جمع 3 ضرب 4": 14,
    "۵ ضرب ۲ منفي ۳": 7,
    "9 - 5 منفي 2": 2,
    "-8 * -7 + 6": 62,
    "0": 0,
    "-9223372036854775808": -(1 << 63),
    "9223372036854775807": (1 << 63) - 1,
    " * ".join(["1"] * 32): 1,
}
overflow = [
    "9223372036854775807 + 1",
    "-9223372036854775808 منفي 1",
    "9223372036854775807 ضرب 2 * 0",
]
bad = [
    "",
    "2 جمع",
    "1  + 2",
    "1 / 0",
    "1 x 2",
    "3 ضرب bad",
    "0);exit(0);",
    "+7",
    "9223372036854775808",
    " + ".join(["1"] * 33),
]


def run(*args, cwd=None):
    return sp.run(args, cwd=cwd or root, capture_output=True, text=True, timeout=30)


with tempfile.TemporaryDirectory() as d:
    root = Path(d)
    mini = root / "compiler"
    for flags in ([], ["--release"]):
        build = run(cli, "jor", "kra", *flags, "-o", mini, cwd=base)
        assert build.returncode == 0, build
        for expr in [*valid, *overflow]:
            generated = run(mini, expr)
            assert generated.returncode == 0 and not generated.stderr, generated
            (root / "generated.c").write_text(generated.stdout)
            cc = run(
                "clang-18",
                "-std=c17",
                "-Wall",
                "-Werror",
                "-O2",
                "generated.c",
                "-o",
                "example",
            )
            assert cc.returncode == 0, cc
            candidate = run("./example")
            (root / "native.jaba").write_text(f"وليکه({expr})\n")
            native = run(cli, "wachalawa", "native.jaba", *flags)
            if expr in valid:
                assert native.returncode == candidate.returncode == 0, (
                    expr,
                    native,
                    candidate,
                )
                assert native.stdout == candidate.stdout == f"{valid[expr]}\n", (
                    expr,
                    native,
                    candidate,
                )
            else:
                assert (
                    native.returncode
                    and "J5001" in native.stderr
                    and candidate.returncode == 3
                ), (expr, native, candidate)
                assert not native.stdout and not candidate.stdout
        for args in [[], ["1", "2"], *([expr] for expr in bad)]:
            result = run(mini, *args)
            assert result.returncode == 1 and result.stderr and not result.stdout, (
                result
            )
        print(
            len(valid),
            "results,",
            len(overflow),
            "overflow checks and",
            len(bad) + 2,
            "rejections passed",
            flags,
            flush=True,
        )
