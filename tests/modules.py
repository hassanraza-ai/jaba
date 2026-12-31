"""Exercise import resolution, isolation, visibility and source maps."""
from pathlib import Path
import json
import shutil
import subprocess as sp
import sys
import tempfile

cli=Path(sys.argv[1]).resolve()
calls=0
def run(*args,status=0,code=None,file="main.jaba",line=1,stdin=""):
    global calls
    r=sp.run([cli,*args],cwd=project,input=stdin,capture_output=True,text=True,timeout=25)
    assert r.returncode==status,(args,r)
    calls+=1
    if code:
        d=json.loads(r.stderr.splitlines()[0])
        assert d['code']==code and Path(d['path']).name==file and d['line']==line,d
    return r

def error(text,code,file="main.jaba",line=1):
    main.write_text(text)
    run("wagora","--diagnostics=machine",status=1,code=code,file=file,line=line)

with tempfile.TemporaryDirectory() as tmp:
    project=Path(tmp)/"school"
    shutil.copytree(Path(__file__).resolve().parents[1]/"examples/school",project)
    src=project/"src"
    main=src/"main.jaba"
    math=src/"حساب.jaba"
    original=math.read_text()
    assert run("وچلوه").stdout=="18\n20\n"
    roster=Path(__file__).resolve().parents[1]/"examples/roster"
    main.write_text((roster/"src/main.jaba").read_text())
    assert run("wachalawa").stdout==(roster/"expected.txt").read_text()
    for flags in ([],["--release"]):
        assert run("wachalawa",*flags,stdin=(roster/"commands.txt").read_text()).stdout==(roster/"session.txt").read_text()
    (src/"tools").mkdir()
    util=src/"tools/bonus.jaba"
    util.write_text("""ښکاره برخه tools.bonus
راوړه حساب
کار_وکړه حد()
    3
ښکاره کار_وکړه total(x: پوره شمېره)
    حساب.جمع(x,حد())
""")
    main.write_text("""راوړه tools.bonus په_نوم b
راوړه حساب
وليکه(b.total(14))
وليکه(حساب.جمع(9,8))""")
    assert run("wachalawa","--release").stdout=="17\n17\n"
    error('راوړه حساب\nوليکه(حساب.حد())','J6018',line=2)
    error('د حساب نه راوړه حد','J6018')
    error('راوړه حساب\nراوړه حساب','J6016',line=2)
    error('راوړه حساب\nحساب = 4','J6016',line=2)
    error('راوړه other','J6017')
    error('راوړه a..b','J6010')
    for body,code,line in [
        ("برخه حساب","J6015",1),
        ("ښکاره برخه base","J6015",1),
        ("ښکاره برخه حساب\nراوړه tools.bonus","J6011",2),
        ("ښکاره برخه حساب\nوليکه(1)","J6019",2),
        ("ښکاره برخه حساب\nکار_وکړه a()\n    وليکه(typo)","J1001",3),
        ("ښکاره برخه حساب\nکار_وکړه a()\n    @","J0010",3),
    ]:
        math.write_text(body)
        error("راوړه حساب",code,"bonus.jaba" if code=="J6011" else math.name,line)
    math.write_text("""ښکاره برخه حساب
ښکاره کار_وکړه f(x: پوره شمېره)
    7 / x""")
    main.write_text("راوړه حساب\nوليکه(حساب.f(0))")
    assert "حساب.jaba:3:" in run("wachalawa",status=3).stderr
    math.write_text("""ښکاره برخه حساب
ښکاره جوړ_کړه Box
    value: پوره شمېره
    کار_وکړه secret(خپل)
        خپل.value
    ښکاره کار_وکړه get(خپل)
        خپل.secret()
ښکاره کار_وکړه same[T](x:T) -> T
    نقل(x)
ښکاره کار_وکړه pair[T](x:T) -> (ليک، T)
    ("حسن"، نقل(x))
ښکاره جوړ_کړه Row[T]
    ښکاره items: لړۍ[T]
ښکاره کار_وکړه first[T](row: Row[T]) -> T
    نقل(row.items[0])
ښکاره کار_وکړه twice(x: پوره شمېره) -> پوره شمېره
    x * 2
ښکاره کار_وکړه invoke(f: کار(پوره شمېره) -> پوره شمېره) -> پوره شمېره
    f(9)""")
    main.write_text("راوړه حساب\nf = حساب.twice\nوليکه(حساب.invoke(f))")
    assert run("wachalawa").stdout=="18\n"
    main.write_text("راوړه حساب\nx: حساب.Box = حساب.Box(8)\nوليکه(حساب.same[پوره شمېره](x.get()))")
    assert run("wachalawa").stdout=="8\n"
    main.write_text("راوړه حساب\n(name, box) = حساب.pair[حساب.Box](حساب.Box(9))\nوليکه(name)\nوليکه(box.get())")
    assert run("wachalawa").stdout=="حسن\n9\n"
    main.write_text('راوړه حساب\nrow: حساب.Row[ليک] = حساب.Row[ليک](["مريم"])\nوليکه(حساب.first[ليک](row))')
    assert run("wachalawa").stdout=="مريم\n"
    main.write_text('راوړه حساب\nrow: حساب.Row[ليک] = حساب.Row(["حسن"])\nname: ليک = حساب.first(row)\nوليکه(name)')
    assert run("wachalawa").stdout=="حسن\n"
    error("راوړه حساب\nx: حساب.Row[ليک] = حساب.Row[پوره شمېره]([1])","J2003",line=2)
    error("راوړه حساب\nx = حساب.Box(9)\nوليکه(x.secret())","J6018",line=3)
    error("راوړه حساب\nx = حساب.Box(9)\nوليکه(x.value)","J2025",line=3)
    math.write_text("ښکاره برخه حساب\nکار_وکړه f()\n    وليکه(hidden)")
    error("راوړه حساب\nټاکلے hidden = 1","J1001",math.name,3)
    math.write_text(original)
    symlink=src/"other.jaba"
    symlink.symlink_to(math)
    error("راوړه other","J6017")
print(calls,"module checks passed")
