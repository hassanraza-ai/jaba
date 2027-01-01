"""One bounded integer evaluator and generator shared by native and practice."""
import json
import os
import shutil
from pathlib import Path
from random import Random
import subprocess
import sys
from tempfile import TemporaryDirectory

SEED = 80402
LIMIT = 2**63
WORDS = {"+": "جمع", "-": "منفي", "*": "ضرب", "/": "تقسيم", "%": "باقي", "**": "طاقت"}


def evaluate(tree):
    if isinstance(tree, int):
        return tree
    op, left, right = tree
    x, y = evaluate(left), evaluate(right)
    if op in ("/", "%"):
        if not y:
            raise ArithmeticError(5002)
        q = (abs(x) // abs(y)) * (-1 if (x < 0) != (y < 0) else 1)
        if q >= LIMIT:
            raise ArithmeticError(5001)
        n = q if op == "/" else x - y*q
    elif op == "**":
        if y < 0:
            raise ArithmeticError(5003)
        if y > 63 and abs(x) > 1:
            raise ArithmeticError(5001)
        n = x**y
    else:
        n = {"+": x+y, "-": x-y, "*": x*y}[op]
    if not -LIMIT <= n < LIMIT:
        raise ArithmeticError(5001)
    return n


def generate():
    rng = Random(SEED)

    def expression(depth):
        if depth == 0 or rng.randrange(4) == 0:
            return rng.randrange(-12, 13)
        op = rng.choice(list(WORDS))
        left = expression(depth-1)
        right = rng.randrange(5) if op == "**" else expression(depth-1)
        return op, left, right

    def render(tree):
        if isinstance(tree, int):
            digits = rng.choice(["0123456789", "۰۱۲۳۴۵۶۷۸۹", "٠١٢٣٤٥٦٧٨٩"])
            return "(" + str(tree).translate(str.maketrans("0123456789", digits)) + ")"
        op, left, right = tree
        return f"({render(left)} {rng.choice([op, WORDS[op]])} {render(right)})"

    trees = [("**", x, y) for x in (-1, 0, 1) for y in (0, 2**32, LIMIT-1)]
    trees += [("/", -LIMIT, 1), ("%", -LIMIT, 1), ("**", -2, 63), ("+", LIMIT-2, 1)]
    for _ in range(1000):
        if len(trees) >= 240:
            break
        tree = expression(4)
        if isinstance(tree, int):
            continue
        try:
            evaluate(tree)
        except ArithmeticError:
            continue
        trees.append(tree)
    assert len(trees) == 240
    for start in range(0, len(trees), 20):
        source, expected = [], []
        for i, tree in enumerate(trees[start:start+20]):
            text, value = render(tree), str(evaluate(tree))
            source.extend([f"ټاکلے عدد{i} = {text}", f"وليکه(عدد{i})", f"وليکه({text})"])
            expected.extend([value, value])
        yield "\n".join(source) + "\n", "\n".join(expected) + "\n", None
    for tree in [("+", LIMIT-1, 1), ("-", -LIMIT, 1), ("*", -LIMIT, -1),
                 ("/", -LIMIT, -1), ("%", -LIMIT, -1), ("**", 2, 63),
                 ("**", 2, -1), ("/", 33, 0), ("%", -1, 0)]:
        try:
            evaluate(tree)
        except ArithmeticError as error:
            yield f"وليکه({render(tree)})\n", "", f"J{error}"
        else:
            raise AssertionError(tree)


def unexpected_handle(cli, src, flags):
    """Linux test double for a scalar producer that returns an owning handle."""
    wrapper = src.parent / "clang-18"
    provider = src.with_suffix(".c")
    provider.write_text("""#include <stdint.h>
#include <stdlib.h>
typedef struct { int64_t tag, n; } V;
extern V jb_copy(V);
extern size_t __real_jb_live(void);
V __wrap_jb_len(V input) { return jb_copy(input); }
size_t __wrap_jb_live(void) {
    if (__real_jb_live() != 0) abort();
    return 0;
}
""")
    wrapper.write_text("""#!/bin/sh
exec "$TEST_CLANG" "$TEST_PROVIDER" "$@" -Wl,--wrap=jb_len,--wrap=jb_live
""")
    wrapper.chmod(0o700)
    env = dict(os.environ, TEST_CLANG=shutil.which("clang-18"), TEST_PROVIDER=str(provider),
               PATH=str(src.parent) + os.pathsep + os.environ["PATH"])
    env.pop("JABA_NO_SLOT_OPT", None)
    src.write_text('s = "حسن"\nوليکه(اوږدوالے(s))\n')
    proc = subprocess.run([cli, "wachalawa", src, *flags], env=env,
                          timeout=30, capture_output=True, text=True)
    assert proc.returncode == 3 and ":2:" in proc.stderr and "J5009" in proc.stderr, proc.stderr
    assert proc.stdout == "", proc.stdout
    print("Unexpected owned result released before fault exit", flags, flush=True)


def compare_lowerings(cli, src, flags):
    """Keep full fault locations and traces identical, including partial output."""
    success = """کار_وکړه step(x, n = ۲)
    که x == ۰ نو
        واپس ورکړه n
    x * n
کار_وکړه same(c)
    c
بدلېدونکی i = ۰
تر څو i < ۳
    xs = [step(i), step(i,۳)]
    وليکه(xs[۰] != xs[۱])
    i = i + ۱
وليکه(same('پ'))
d = ۲.۲۵
وليکه(d * ۲.۰)
s = " ۴۲ "
t = صفا_کړه(s)
parts = جلا_کړه(t، "۲")
وليکه(parts[۰])
وليکه(کرښې(t)[۰])
وګوره شمېره_ولوله(t)
    کامياب(n)
        وليکه(n)
    غلطي(e)
        وليکه(e)
وليکه(s)
"""
    nested = """کار_وکړه inner(n: پوره شمېره) -> پوره شمېره
    names = ["حسن", "مريم"]
    وليکه(names[۱])
    EXPRESSION
کار_وکړه outer(x)
    inner(x)
وليکه(outer(INPUT))
"""
    checks = [(success, "سم\nسم\nسم\nپ\n4.5\n۴\n۴۲\n42\n ۴۲ \n", None)]
    for expr, arg, fault in [
        ("-n", -LIMIT, "J5001"), ("n + ۱", LIMIT-1, "J5001"),
        ("۱۰ / n", 0, "J5002"), ("۲ ** n", -1, "J5003"),
        ("[۲, ۳][n]", 2, "J5004"),
    ]:
        checks.append((nested.replace("EXPRESSION", expr).replace("INPUT", str(arg)), "مريم\n", fault))
    env = os.environ.copy()
    env.pop("JABA_NO_SLOT_OPT", None)
    for program, expected, fault in checks:
        src.write_text(program)
        results = []
        for mode in [dict(env, JABA_NO_SLOT_OPT="1"), env]:
            proc = subprocess.run([cli, "wachalawa", src, *flags], env=mode,
                                  timeout=30, capture_output=True, text=True)
            assert proc.returncode == (3 if fault else 0), (program, proc.stderr)
            assert proc.stdout == expected, (program, proc.stdout, expected)
            if fault:
                assert fault in proc.stderr and ":4:" in proc.stderr and proc.stderr.count("↳") >= 2, proc.stderr
            else:
                assert not proc.stderr, proc.stderr
            results.append((proc.returncode, proc.stdout, proc.stderr))
        assert results[0] == results[1], results
    print("6 baseline/optimized scalar and fault comparisons passed", flags, flush=True)


if __name__ == "__main__":
    cases = list(generate())
    if sys.argv[1] == "--json":
        print(json.dumps(cases, ensure_ascii=False))
        sys.exit()
    cli = Path(sys.argv[1]).resolve(strict=True)
    with TemporaryDirectory() as tmp:
        src = Path(tmp) / "حساب.jaba"
        for flags in ([], ["--release"]):
            if sys.platform == "linux" and "--portable" not in sys.argv[2:]:
                unexpected_handle(cli, src, flags)
            compare_lowerings(cli, src, flags)
            for source, expected, code in cases:
                src.write_text(source)
                p = subprocess.run([cli, "wachalawa", src, *flags], timeout=30, capture_output=True, text=True)
                if code:
                    assert p.returncode == 3 and code in p.stderr, (source, p.returncode, p.stderr)
                else:
                    assert p.returncode == 0 and not p.stderr, (source, p.returncode, p.stderr)
                assert p.stdout == expected, (source, expected, p.stdout)
            print(SEED, "240 constant/runtime pairs and 9 faults passed", flags, flush=True)
