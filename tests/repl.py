"""A cell may commit values once or leave the previous environment intact."""
import sys
from pathlib import Path
import subprocess as sp
import tempfile

cli=Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as root:
    program='''1 جمع 2 * 3
:begin
کار_وکړه once(n: پوره شمېره) -> پوره شمېره
    وليکه("once")
    n + 1
:end
بدلېدونکی n = once(11)
n
n = n + 3
n = 1 / 0
n
n = "bad"
n
xs = [12,n,12]
مجموعه(xs)
xs
d = 3.125
d + 0.125
نوم = "پښتو {{n}}"
m = نوم
نوم
m
q = تالا(5)
:reset
n
سم
:quit
'''
    p=sp.run([cli,"tamreen"],input=program,text=True,capture_output=True,cwd=root,timeout=125)
    assert p.returncode==0 and p.stdout.splitlines()==[
        "7","once","12","15","15","39","[12, 15, 12]","3.25","پښتو {n}","سم"
    ],p
    assert p.stderr.count("J1001")==2 and "J5002" in p.stderr and "J6402" in p.stderr,p
    r=sp.run([cli,"تمرين"],input="2 * 21\n:بس\n",text=True,capture_output=True,cwd=root,timeout=30)
    assert r.returncode==0 and r.stdout=="42\n",r
    assert not list(Path(root).iterdir())
    print("Native REPL state, moves, type errors, runtime rollback, reset and both scripts passed")
