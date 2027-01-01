"""Check the Pashto stock example against an independent integer ledger."""
from pathlib import Path
import random
import shutil
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve(strict=True)
source = Path(__file__).resolve().parents[1] / "examples/shop"


def balance(pens, books):
    return f"قلمونه — {pens} | کتابونه — {books}"


def simulated_day():
    rng = random.Random(731)
    stock = [0, 0]
    inputs, outputs = [], []
    for i in range(250):
        item, sale = rng.randrange(2), rng.randrange(2)
        n = rng.choice([1, 0, -1, stock[item], stock[item] + 1, 1_000_000,
                        1_000_000 - stock[item], 2**63 - 1, -(2**63), rng.randint(1, 37)])
        digits = ["0123456789", "۰۱۲۳۴۵۶۷۸۹", "٠١٢٣٤٥٦٧٨٩"][i % 3]
        text = str(n).translate(str.maketrans("0123456789", digits))
        sep = [", ", "، "][i % 2]
        inputs.append(sep.join([["راغلل", "خرڅ"][sale], ["قلم", "کتاب"][item], text]))
        updated = stock[item] + (-n if sale else n)
        if n <= 0:
            outputs.append("غلطي — د صفر نه غټ عدد وليکه")
        elif updated < 0:
            outputs.append("غلطي — دومره مال نشته")
        elif updated > 1_000_000:
            outputs.append("غلطي — د مال حد پوره شو")
        else:
            stock[item] = updated
        outputs.append(balance(*stock))
    return "\n".join(inputs), "\n".join(outputs + ["د ورځې حساب", balance(*stock)]) + "\n"


with tempfile.TemporaryDirectory(prefix="زما دوکان ") as d:
    work = Path(d) / "shop"
    shutil.copytree(source, work)

    def run(*cmd, data=""):
        result = sp.run(cmd, cwd=work, capture_output=True, text=True, encoding="utf-8",
                        input=data, timeout=60, check=True)
        assert not result.stderr, result.stderr
        return result.stdout

    run(cli, "taza_ka", "--offline")
    flags = ["--locked", "--offline"]
    run(cli, "wagora", *flags)
    files = [work / f for f in ("day.txt", "expected.txt", "src/main.jaba", "jaba.lock", "jaba.toml")]
    original = [p.read_bytes() for p in files]
    example, expected = (p.read_text(encoding="utf-8") for p in files[:2])
    rows, answer = simulated_day()
    for mode in ([], ["--release"]):
        app = work / ("stock.exe" if sys.platform == "win32" else "stock")
        run(cli, "jor", "kra", *flags, *mode, "-o", app)
        assert run(app) == "د ورځې حساب\n" + balance(0, 0) + "\n"
        for _ in range(2):
            assert run(app, data=example) == expected
            assert run(app, data=rows) == answer
        for bad in ["", "خرڅ، قلم", "خرڅ،قلم،۳،۱", "خرڅ، قلم، ۱2", "خرڅ، قلم، -",
                    "خرڅ، قلم، 9223372036854775808", "خرڅ، نوم، ۲", "x، قلم، ۱"]:
            lines = run(app, data=f"راغلل، قلم، ۷\n{bad}\nخرڅ، قلم، ۲\n").splitlines()
            assert lines[1].startswith("غلطي — "), lines
            assert lines[2:] == [balance(7, 0), balance(5, 0), "د ورځې حساب", balance(5, 0)]
        assert original == [p.read_bytes() for p in files]
        print("Stock ledger, 250 entries twice, eight bad rows, empty day and original bytes passed", mode)
