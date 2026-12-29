"""Compile each case with both optimization settings, then execute directly."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
examples = Path(__file__).resolve().parents[1] / 'examples'
score = (examples/'score.jaba').read_text()
cases = [
    ((examples/'salam.jaba').read_text(), "سلام دنيا"),
    (score, "حسن — 18"),
    (score.replace("۱۶","۱۵"), "بیا کوشش وکړه"),
    ((examples/'loops.jaba').read_text(), "35"),
    ((examples/'marks.jaba').read_text(), "3\n2\n39"),
    ("""کار_وکړه f(x: پوره شمېره) -> پوره شمېره
    که x == 0 نو
        واپس ورکړه 1
    x * f(x - 1)
کار_وکړه شروع()
    وليکه(f(5))""","120"),
    ("""کار_وکړه name(x، b = 4)
    a = "hello"
    که x نو
        واپس ورکړه a
    "hi {b}"
وليکه(name(سم))
وليکه(name(b=3,x=غلط))""","hello\nhi 3"),
    ("""بدلېدونکی x = 0
د 1 نه تر 10 پورې
    x = x + 1
د 3 نه تر 3 پورې
    x = x + 1
د 2 نه تر 1 پورې
    x = 0
د 9223372036854775807 نه تر 9223372036854775807 پورې
    x = x + 1
وليکه(x)""","12"),
    ("""بدلېدونکی n = 0
تر څو سم
    x = "a"
    n = n + 1
    که n < 2 نو
        دوام ورکړه
    ودرېږه
وليکه(n)""","2"),
    ('وليکه(2 جمع 3 * 4)\nوليکه((2 جمع 3) ضرب 4)\nوليکه(2 ** 3 طاقت 2)\nوليکه(-2 ** 2)',"14\n20\n512\n-4"),
    ("وليکه(-7 / 3)\nوليکه(-7 % 3)\nوليکه(0 ** 0)\nوليکه(-9223372036854775808)", "-2\n-1\n1\n-9223372036854775808"),
    ("وليکه(سم يا 1 / 0 == 0)\nوليکه(غلط او 1 / 0 == 0)","سم\nناسم"),
    ("x = 18\nوليکه(x د 18 نه کم دے يا x 60 يا زيات دے)\nوليکه(x 18 يا زيات دے او x د 60 نه کم دے)","ناسم\nسم"),
    ('x = ["a","b"]\nوليکه(x[0])\nوليکه(x[1])\nوليکه(شمېر(x، "b"))',"a\nb\n1"),
    ('وليکه("{{نوم}}")\nوليکه(اوږدوالے("بَ"))\nوليکه(123 == ۱۲۳)\nوليکه(١٢٣)\nوليکه(\'پ\')',"{نوم}\n1\nسم\n123\nپ"),
    ('ټاکلے n = 42\nوليکه(n)\nوليکه(2147483648)',"42\n2147483648"),
    ('a: لړۍ[پوره شمېره] = []\nوليکه(مجموعه(a))',"0"),
    ('x = "حسن"\nوليکه(x)\nوليکه(x)\ny = x\nوليکه(y)',"حسن\nحسن\nحسن"),
    ("وليکه(9223372036854775807 + 1)",1),
    ("وليکه(-9223372036854775808 / -1)",1),
    ("وليکه(5 / 0)",2),("وليکه(2 ** -1)",3),
    ("وليکه([10][-1])",4),("وليکه([10][1])",4),
]
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder)/"د ژبې مثال.jaba"
    exe = path.with_suffix("")
    for i,(src,want) in enumerate(cases):
        path.write_text(src)
        for flags in ([],["--release"]):
            p = sp.run([cli,"jor","kra",path,*flags],capture_output=True,text=True,timeout=30)
            assert p.returncode==0, (i,src,p.stderr)
            run = sp.run([exe],env={'PATH':''},capture_output=True,text=True,timeout=5)
            if isinstance(want,int):
                assert run.returncode==3 and f"J500{want}" in run.stderr,(i,run)
            else:
                assert (run.returncode,run.stdout,run.stderr)==(0,want+"\n",""),(i,src,run)
        print("PASS",i+1,flush=True)
print(len(cases)*2,"native executions passed")
