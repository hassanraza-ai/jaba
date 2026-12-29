"""Classroom report with and without a UTF-8 scores file."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli=Path(sys.argv[1]).resolve()
source=Path("examples/report.jaba").resolve()
samples=[
    ("", "ټول 0\n"),
    ("الف,0", "الف 0\nټول 0\n0.0\n"),
    ("عمر,15\nحسن,۱۲\nمريم,١٢\nغلط\nعمر,17", "غلطي 4\nحسن 12\nمريم 12\nعمر 15\nعمر 17\nټول 56\n13.5\n"),
    ("a,99\r\nb,\r\nc,12x\r\nd,2\r\ne,5\r\n", "غلطي 2\nغلطي 3\nd 2\ne 5\na 99\nټول 106\n5.0\n"),
    (",9\nx,۱2\ny,-1\nz,101\nق,۴,۵", "غلطي 1\nغلطي 2\nغلطي 3\nغلطي 4\nغلطي 5\nټول 0\n"),
]
with tempfile.TemporaryDirectory() as td:
    dst=Path(td)
    for flags in ([],["--release"]):
        exe=dst/"report"
        sp.run([cli,"jor","kra",source,*flags,"-o",exe],check=True,timeout=40)
        for text,want in samples:
            scores=dst/"scores.csv"
            scores.write_text(text)
            assert sp.check_output([exe],cwd=dst,text=True,timeout=10)==want
            scores.unlink()
            stdin=sp.check_output([exe],cwd=dst,input=text,text=True,timeout=10)
            notice,_,result=stdin.partition("\n")
            assert notice.startswith("فايل") and result==want,(text,result)
        sp.run(["valgrind","--quiet","--leak-check=full","--error-exitcode=99",exe],
               cwd=dst,input=samples[2][0],text=True,stdout=sp.DEVNULL,check=True,timeout=40)
print(4*len(samples),"report cases and two memory checks passed")
