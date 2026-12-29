"""Structured tasks must progress even with a single worker."""
from catalog_cases import Cases, cli
from interop import memory
import subprocess as sp
from pathlib import Path

source = '''کار_وکړه کار(n: پوره شمېره) -> پوره شمېره
    تم_شه(5)
    n + 1
کار_وکړه nworker() -> پوره شمېره
    کارکوونکے()
کار_وکړه داخل(n: پوره شمېره) -> پوره شمېره
    a = بې_انتظاره(کار(n))
    وګوره انتظار(a)
        کامياب(v)
            واپس ورکړه v
        غلطي(e)
            واپس ورکړه 0
کار_وکړه اوږد(xs: لړۍ[پوره شمېره]، text: ليک) -> پوره شمېره
    تم_شه(10)
    مجموعه(xs) + اوږدوالے(text)
کار_وکړه busy(n: پوره شمېره) -> پوره شمېره
    تر څو n > 0
        x = "پښتو"
    0
کار_وکړه early() -> پوره شمېره
    pending = بې_انتظاره(busy(1))
    تم_شه(4)
    واپس ورکړه 3
کار_وکړه divide(n: پوره شمېره) -> پوره شمېره
    10 / n

a = بې_انتظاره(nworker())
b = بې_انتظاره(nworker())
c = بې_انتظاره(داخل(41))
بدلېدونکی xs = [12,15,12]
d = بې_انتظاره(اوږد(xs,"پښتو"))
ورزيات_کړه(xs,100)
e = بې_انتظاره(busy(1))
f = بې_انتظاره(divide(0))
'''


def display(name):
    return f'''وګوره انتظار({name})
    کامياب(result)
        وليکه(result)
    غلطي(why)
        وليکه(why)
'''


source += "".join(map(display, "abcd"))
source += 'وليکه(لغوه_کړه(e))\n'+display("e")+display("f")+'وليکه(early())\n'
source += "pending = بې_انتظاره(busy(1))\n" + display("pending,20")
for flags in ([],["--release"]):
    t = Cases("")
    t.program.append(source)
    t.build(*flags)
    for workers in (1,2,4):
        expected = ["1", str(min(workers,2)), "42", "43", "سم", "کار لغوه شو",
                    "د کار غلطي J5002", "3", "مهلت ختم شو"]
        for i in range(5):
            out = t.run("./app",timeout=10,env={"JABA_WORKERS":str(workers)})
            assert out.splitlines()==expected,(workers,out)
    # Let the thread issuing cancellation compete fairly with the busy worker.
    t.run(*memory, "--fair-sched=yes", "./app", timeout=60, env={"JABA_WORKERS":"1"})
    t.close()
    print("Nested tasks, snapshot, cancellation, early join, fault and timeout passed",flags,flush=True)

t = Cases("")
prefix = source.split("a = بې_انتظاره(nworker())")[0]
for code, invalid in [
    ("J3101",'کار_وکړه say() -> ليک\n    "hello"\nx = بې_انتظاره(say())'),
    ("J3103",'کار_وکړه escape()\n    بې_انتظاره(کار(1))'),
    ("J3001",'x = بې_انتظاره(کار(1))\n'+display("x")+display("x")),
    ("J3100",'x = بې_انتظاره(1)'),
]:
    t.entry.write_text(prefix+invalid)
    p = sp.run([cli,"wagora"],cwd=t.root,text=True,capture_output=True,timeout=10)
    assert p.returncode==1 and code in p.stderr,(code,p.stderr)
example = Path(__file__).resolve().parents[1]/"examples/tasks.jaba"
assert t.run(cli,"wachalawa",example)=="54\n"
t.close()
print("Four task diagnostics and the standalone example passed")
