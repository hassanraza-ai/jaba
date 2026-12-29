"""Compare generated native arithmetic against an independent Decimal oracle."""
from decimal import Decimal, ROUND_DOWN, ROUND_HALF_EVEN
from pathlib import Path
import random
import subprocess
import sys
import tempfile

rng = random.Random(6134)
source, expected = [], []
for i in range(70):
    a = Decimal(rng.randint(-10000, 10000)).scaleb(-2)
    b = Decimal(rng.choice([-1,1])*rng.randint(1,10000)).scaleb(-2)
    places = i % 7
    unit = Decimal(1).scaleb(-places)
    mode, rule = ("نږدې",ROUND_HALF_EVEN) if i%2 else ("پرېکول",ROUND_DOWN)
    for op, value in [("+",a+b),("-",a-b),("*",a*b),("%",a%b)]:
        source.append(f"وليکه({a:f} {op} {b:f})")
        expected.append(value)
    source.append(f'وليکه(اعشاري_تقسيم({a:f}, {b:f}, {places}, "{mode}"))')
    expected.append((a/b).quantize(unit,rounding=rule))

with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp)/"precision.jaba"
    src.write_text("\n".join(source))
    for flags in ([],["--release"]):
        actual = subprocess.check_output([sys.argv[1], "wachalawa", src, *flags], text=True,timeout=60)
        for line, want, got in zip(source,expected,actual.splitlines(),strict=True):
            assert Decimal(got)==want, (line,want,got)
print(len(source)*2, "decimal oracle comparisons passed")
