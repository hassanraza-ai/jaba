"""Lexical lock release, including nonlocal exits, and static rejection."""
from pathlib import Path
import subprocess as sp
from catalog_cases import Cases, cli
from interop import memory

example = Path(__file__).resolve().parents[1]/"examples/locks.jaba"
prefix = example.read_text().split("counter = تالا")[0]
source = prefix + '''
کار_وکړه repeat(counter: تالا) -> پوره شمېره
    بدلېدونکی i = 0
    تر څو i < 500
        تالا_کړه(counter) په_نوم g
            خوندي_وليکه(g, خوندي_ولوله(g) + 1)
        i = i + 1
    i
کار_وکړه fault(counter: تالا, d: پوره شمېره) -> پوره شمېره
    تالا_کړه(counter) په_نوم g
        واپس ورکړه خوندي_ولوله(g) / d
    1
کار_وکړه busy(counter: تالا) -> پوره شمېره
    تالا_کړه(counter) په_نوم g
        تر څو سم
            خوندي_وليکه(g, 99)
    1
counter = تالا(0)
a = بې_انتظاره(زياتول(counter, -1))
b = بې_انتظاره(fault(counter, 0))
'''
for flags in ([], ["--release"]):
    t = Cases("")
    t.program.append(source)
    t.add("انتظار(a)", 0)
    t.add("انتظار(b)", "د کار غلطي J5002")
    for name in "cdef":
        t.program.append(f"{name} = بې_انتظاره(repeat(counter))")
    for name in "cdef":
        t.add(f"انتظار({name})", 500)
    t.program.append("""تالا_کړه(counter) په_نوم g
    وليکه(خوندي_ولوله(g))
    خلاص_کړه(g)
    تم_شه(1)
child = بې_انتظاره(busy(counter))
تم_شه(10)""")
    t.expected.append("2000")
    t.plain("لغوه_کړه(child)", "سم")
    t.add("انتظار(child)", "کار لغوه شو")
    t.plain("زياتول(counter, 1)", 1)
    t.build(*flags)
    for workers in ("1","2","4"):
        for _ in range(5):
            t.check(t.run("./app",env={"JABA_WORKERS":workers}, timeout=10))
    # Let the thread issuing cancellation compete fairly with the busy worker.
    t.check(t.run(*memory, "--fair-sched=yes", "./app",env={"JABA_WORKERS":"2"},timeout=80))
    assert t.run(cli,"wachalawa",example,*flags)=="0\n1\n42\n"
    print("Lock stress, faults, cancellation and example passed",flags,flush=True)
    t.close()

t = Cases("")
scope = "counter = تالا(1)\nتالا_کړه(counter) په_نوم g\n    "
delay = """کار_وکړه delay()
    تم_شه(1)
کار_وکړه indirect()
    delay()
"""
invalid = [
    ("J3105","counter = تالا(1)\nخوندي_وليکه(counter, 2)"),
    ("J3104",scope+"x = g"),
    ("J3104",scope+"x = قرض(g)"),
    ("J3001",scope+"خلاص_کړه(g)\n    وليکه(خوندي_ولوله(g))"),
    ("J3106",scope+"تم_شه(0)"),
    ("J3106",delay+scope+"indirect()"),
    ("J3106",scope+"که سم نو\n        خلاص_کړه(g)\n    تم_شه(1)"),
    ("J3106",scope+"تالا_کړه(counter) په_نوم h\n        وليکه(1)"),
    ("J3106",scope+"a = بې_انتظاره(زياتول(counter, 1))"),
    ("J3108","counter = تالا(1)\nبدلېدونکی v = 0\nبدلېدونکی edit = حواله(v)\na = بې_انتظاره(زياتول(counter, edit))"),
]
for code, program in invalid:
    t.entry.write_text(prefix+program+"\n")
    p = sp.run([cli,"wagora"],cwd=t.root,text=True,capture_output=True,timeout=10)
    assert p.returncode==1 and code in p.stderr,(code,p.stderr,program)
t.close()
print(len(invalid),"lock diagnostics passed")
