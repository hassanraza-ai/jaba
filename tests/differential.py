"""One bounded integer evaluator and generator shared by native and practice."""
import json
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


if __name__ == "__main__":
    cases = list(generate())
    if sys.argv[1] == "--json":
        print(json.dumps(cases, ensure_ascii=False))
        sys.exit()
    cli = Path(sys.argv[1]).resolve(strict=True)
    with TemporaryDirectory() as tmp:
        src = Path(tmp) / "حساب.jaba"
        for flags in ([], ["--release"]):
            for source, expected, code in cases:
                src.write_text(source)
                p = subprocess.run([cli, "wachalawa", src, *flags], timeout=30, capture_output=True, text=True)
                if code:
                    assert p.returncode == 3 and code in p.stderr, (source, p.returncode, p.stderr)
                else:
                    assert p.returncode == 0 and not p.stderr, (source, p.returncode, p.stderr)
                assert p.stdout == expected, (source, expected, p.stdout)
            print(SEED, "240 constant/runtime pairs and 9 faults passed", flags, flush=True)
