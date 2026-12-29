"""Build locked graphs from local, registry and GitHub mirrors without Internet."""
from pathlib import Path
import hashlib
import io
import json
import os
import subprocess as sp
import sys
import tarfile
import tempfile
import tomllib

cli=Path(sys.argv[1]).resolve()
checks=0

def run(project,*args,code=None):
    global checks
    result=sp.run([cli,*args],cwd=project,env=env,text=True,capture_output=True,timeout=30)
    assert result.returncode==(2 if code else 0),(args,result)
    if code:
        assert code in result.stderr,(code,result)
    checks+=1
    return result.stderr if code else result.stdout

def library(name,version,value,extra=""):
    return {"jaba.toml":f"""[package]
name="{name}"
version="{version}"
compiler="0.3.0-dev"
entry="src/lib.jaba"
[dependencies]
{extra}
""","src/lib.jaba":f"ښکاره برخه {name}\nښکاره کار_وکړه value()\n    {value}\n"}

def write(root,files):
    for path,data in files.items():
        p=root/path
        p.parent.mkdir(exist_ok=True,parents=True)
        p.write_text(data)

def archive(path,files):
    path.parent.mkdir(exist_ok=True,parents=True)
    with tarfile.open(path,"w:gz") as t:
        for file,text in files.items():
            b=text.encode()
            info=tarfile.TarInfo("bundle/"+file)
            info.size=len(b)
            t.addfile(info,io.BytesIO(b))
    return hashlib.sha256(path.read_bytes()).hexdigest()

def registry(name,versions):
    folder=reg/name
    index={}
    for version,value in versions.items():
        index[version]=archive(folder/(version+".tar.gz"),library(name,version,value))
    (folder/"index.json").write_text(json.dumps(index))

def new(name):
    run(root,"naway",name)
    return root/name

def github(rev,value):
    write(mirror,{"repos/demo/math/commits/main":json.dumps({"sha":rev})})
    archive(mirror/"demo/math/tar.gz"/rev,library("math","1.2.0",value))

with tempfile.TemporaryDirectory(prefix="Jaba ") as tmp:
    root=Path(tmp)
    cache=root/"cache"
    mirror=root/"mirror"
    reg=root/"registry"
    env=dict(os.environ,JABA_CACHE=str(cache),JABA_REGISTRY=str(reg),JABA_GITHUB_MIRROR=str(mirror))
    env.pop("JABA_TOKEN",None)
    snapshots=[]
    for i,(add,remove,refresh) in enumerate([("shamil_ka","lare_ka","taza_ka"),("شامل_کړه","لرې_کړه","تازه_کړه")]):
        parent=root/str(i)
        parent.mkdir()
        run(parent,"نوی","student")
        proj=parent/"student"
        write(proj/"vendor/math",library("math","1.0.0",42))
        main=proj/"src/main.jaba"
        main.write_text("راوړه math\nوليکه(math.value())")
        manifest=proj/"jaba.toml"
        lock=proj/"jaba.lock"
        run(proj,add,"math","--path","vendor/math","--version","^1")
        snapshots.append((manifest.read_text(),lock.read_text()))
        assert run(proj,"wachalawa","--offline","--locked")=="42\n"
        run(proj,"khpor_ka",code="J6030")
        manifest.write_text(manifest.read_text()+"\n# changed")
        run(proj,"wagora","--locked",code="J6025")
        run(proj,refresh,"--offline")
        write(proj/"vendor/math",library("math","1.0.0",99))
        run(proj,"wagora","--locked",code="J6025")
        run(proj,refresh)
        assert run(proj,"وچلوه","--locked")=="99\n"
        run(proj,remove,"math")
        assert tomllib.loads(manifest.read_text())["dependencies"]=={}
        run(proj,add,"bad","--path","..",code="J6024")
        assert tomllib.loads(manifest.read_text())["dependencies"]=={}
    assert snapshots[0]==snapshots[1]
    proj=new("demo")
    (proj/"src/main.jaba").write_text("راوړه math\nوليکه(math.value())")
    github("a"*40,7)
    run(proj,"shamil_ka","math","--github","demo/math","--rev","main")
    lock=proj/"jaba.lock"
    assert "a"*40 in lock.read_text()
    github("b"*40,9)
    assert run(proj,"wachalawa","--offline","--locked")=="7\n"
    run(proj,"taza_ka")
    assert "b"*40 in lock.read_text()
    assert run(proj,"wachalawa","--locked")=="9\n"
    pin=tomllib.loads(lock.read_text())["packages"]["math"]
    folder=cache/pin["checksum"]
    folder.rename(root/"missing")
    assert "math" in run(proj,"wagora","--offline",code="J6026")
    run(proj,"taza_ka")
    (folder/"src/lib.jaba").write_text("changed")
    run(proj,"wagora","--locked",code="J6029")
    registry("size",{"1.2.0":12,"1.10.0":110,"2.0.0":20})
    proj=new("numbers")
    run(proj,"shamil_ka","size","--version","^1")
    (proj/"src/main.jaba").write_text("راوړه size\nوليکه(size.value())")
    assert run(proj,"wachalawa","--locked")=="110\n"
    assert run(proj,"خپور_کړه","--dry-run").splitlines()==["jaba.toml","src/main.jaba"]
    (reg/"size/index.json").write_text(json.dumps({"1.10.0":"0"*64}))
    run(proj,"taza_ka",code="J6023")
    assert run(proj,"wachalawa","--locked")=="110\n"
    registry("size",{"1.2.0":12,"1.10.0":110,"2.0.0":20})
    proj=new("conflict")
    write(proj/"a",library("a","1.0.0",1,'size="^1"'))
    write(proj/"b",library("b","1.0.0",1,'size="^2"'))
    run(proj,"shamil_ka","a","--path","a")
    old=(proj/"jaba.lock").read_bytes()
    msg=run(proj,"shamil_ka","b","--path","b",code="J6028")
    assert "a -> size ^1" in msg and "b -> size ^2" in msg,msg
    assert (proj/"jaba.lock").read_bytes()==old
    write(proj/"b",library("b","1.0.0",1,'size="=1.2.0"'))
    run(proj,"shamil_ka","b","--path","b")
    assert tomllib.loads((proj/"jaba.lock").read_text())["packages"]["size"]["version"]=="1.2.0"
    # A private module of a library can import that library's dependencies.
    write(proj/"a",library("a","1.0.0","size.value()", 'size="^1"'))
    lib=proj/"a/src/lib.jaba"
    lib.write_text(lib.read_text().replace("ښکاره برخه a","ښکاره برخه a\nراوړه size"))
    (proj/"src/main.jaba").write_text("راوړه a\nوليکه(a.value())")
    run(proj,"taza_ka")
    assert run(proj,"wachalawa","--offline","--locked")=="12\n"
    write(proj/"a",library("a","1.0.0",1,'b={path="../b"}'))
    write(proj/"b",library("b","1.0.0",2,'a={path="../a"}'))
    run(proj,"taza_ka",code="J6022")
    proj=new("archive")
    # Even an archive with the expected checksum must stay inside its cache.
    bundle=reg/"unsafe/1.0.0.tar.gz"
    bad=archive(bundle,{"../outside.jaba":"bad"})
    write(reg,{"unsafe/index.json":json.dumps({"1.0.0":bad})})
    run(proj,"shamil_ka","unsafe",code="J6023")
    assert not (cache/"outside.jaba").exists()
    # Missing credentials must fail before transport opens any connection.
    env["JABA_REGISTRY"]="https://registry.invalid"
    run(proj,"khpor_ka","--publish",code="J6023")
print(checks,"package checks passed")
