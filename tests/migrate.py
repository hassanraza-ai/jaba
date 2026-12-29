"""Preview, select one rule, check offline lock replay and abort on errors."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli=Path(sys.argv[1]).resolve()
def run(*args,code=0):
    p=sp.run([cli,*args],cwd=root,text=True,capture_output=True,timeout=30)
    assert p.returncode==code,p
    return p

with tempfile.TemporaryDirectory() as temp:
    root=Path(temp)
    run("naway","school")
    root=root/"school"
    src=root/"src/main.jaba"
    manifest=root/"jaba.toml"
    version=run("--version").stdout.split()[-1]
    old=manifest.read_text().replace(f'"{version}"','"0.3.0-dev" # earlier version')
    manifest.write_text(old)
    original='# غلط\r\nوليکه("غلط")\r\nوليکه(صحيح او غلط)\r\n'
    src.write_bytes(original.encode())
    run("taza_ka","--offline")
    lock=root/"jaba.lock"
    def snapshot():
        return [p.read_bytes() for p in (src,manifest,lock)]
    initial=snapshot()
    plan=run("badlawal").stdout
    assert plan.count("bool ")==2 and "compiler " in plan and snapshot()==initial,plan
    run("بدلول","--apply","bool")
    assert src.read_bytes()==original.replace("صحيح او غلط","سم او ناسم").encode()
    assert snapshot()[1:]==initial[1:]
    before=src.read_bytes()
    src.write_text("وليکه(no_such_variable)\n")
    invalid=snapshot()
    assert "J1001" in run("badlawal","--apply","compiler",code=1).stderr
    assert snapshot()==invalid
    src.write_bytes(before)
    run("badlawal","--apply","compiler")
    assert manifest.read_text()==old.replace("0.3.0-dev",version)
    assert src.read_bytes()==before and lock.read_bytes()!=initial[2]
    run("wagora","--locked","--offline")
    assert run("wachalawa").stdout=="غلط\nناسم\n"
    assert run("badlawal").stdout==""
    after=snapshot()
    run("badlawal","--apply","all")
    assert snapshot()==after
    run("badlawal","--apply","unknown",code=2)
    print("Read-only preview, two selected upgrades, no-write rejection, lock and repeat passed")
