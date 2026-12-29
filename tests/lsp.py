"""Exercise actual LSP frames and compare positions against the CLI."""
from pathlib import Path
import json
import shutil
import subprocess as sp
import sys
import tempfile

cli=Path(sys.argv[1]).resolve()
checks=0
def send(method,params=None,request=False):
    global checks
    msg={"jsonrpc":"2.0","method":method,"params":params or {}}
    checks+=1
    if request:
        msg["id"]=checks
    body=json.dumps(msg,ensure_ascii=False).encode()
    proc.stdin.write(f"Content-Length: {len(body)}\r\n\r\n".encode()+body)
    proc.stdin.flush()
    if request:
        value=recv()
        assert value["id"]==checks and "result" in value,value
        return value["result"]

def recv():
    line=proc.stdout.readline()
    assert line.startswith(b"Content-Length:"),line
    size=int(line.split(b":")[1])
    assert proc.stdout.readline()==b"\r\n"
    return json.loads(proc.stdout.read(size))

def show(text,uri,change=False):
    td={"uri":uri,"version":checks}
    if change:
        send("textDocument/didChange",{"textDocument":td,"contentChanges":[{"text":text}]})
    else:
        td.update(languageId="jaba",text=text)
        send("textDocument/didOpen",{"textDocument":td})
    msg=recv()
    assert msg["method"]=="textDocument/publishDiagnostics" and msg["params"]["uri"]==uri,msg
    return msg["params"]["diagnostics"]

def close(uri):
    send("textDocument/didClose",{"textDocument":{"uri":uri}})
    assert not recv()["params"]["diagnostics"]

with tempfile.TemporaryDirectory(prefix="پښتو ") as tmp:
    project=Path(tmp).resolve()/"school"
    shutil.copytree(Path(__file__).resolve().parents[1]/"examples/school",project)
    with sp.Popen([cli,"khidmatgar"],cwd=project,stdin=sp.PIPE,stdout=sp.PIPE) as proc:
        try:
            init=send("initialize",{"rootUri":project.as_uri()},True)
            assert init["capabilities"]["positionEncoding"]=="utf-16"
            send("initialized")
            source=Path(tmp)/"single.jaba"
            uri=source.as_uri()
            bad='نوم="👋"\nx=["👋"،نام]'
            source.write_bytes(bad.encode())
            diag=show(bad,uri)[0]
            result=sp.run([cli,"wagora",source,"--diagnostics=machine"],capture_output=True,text=True)
            d=json.loads(result.stderr.splitlines()[0])
            assert d["code"]==diag["code"]=="J1001",diag
            start=diag["range"]["start"]
            before=bad.encode()[:d["start"]].decode().splitlines()[-1]
            assert start=={"line":1,"character":len(before.encode("utf-16-le"))//2}
            good=bad.replace("نام","نوم")
            assert show(good,uri,True)==[]
            assert source.read_text()==bad
            params={"textDocument":{"uri":uri},"position":{"line":1,"character":start["character"]+1}}
            target=send("textDocument/definition",params,True)
            assert target["range"]["start"]=={"line":0,"character":0} and target["uri"]==uri,target
            choices=send("textDocument/completion",params,True)
            assert any(it["label"]=="وليکه" and it["detail"]=="walika" for it in choices)
            assert any(it["label"]=="نوم" for it in choices)
            edits=send("textDocument/formatting",params,True)
            assert 'نوم = "👋"' in edits[0]["newText"]
            close(uri)
            src=project/"src/main.jaba"
            assert show(src.read_text(),src.as_uri())==[]
            call=next(i for i,line in enumerate(src.read_text().splitlines()) if line.startswith("وليکه"))
            target=send("textDocument/definition",{"textDocument":{"uri":src.as_uri()},"position":{"line":call,"character":7}},True)
            assert target["uri"]==(project/"src/حساب.jaba").as_uri(),target
            assert show("راوړه حساب\nوليکه(حساب.حد())",src.as_uri(),True)[0]["code"]=="J6018"
            close(src.as_uri())
            lib=project/"src/حساب.jaba"
            assert show(lib.read_text().replace('a + b','missing + b'),lib.as_uri())[0]["code"]=="J1001"
            close(lib.as_uri())
            send("shutdown",request=True)
            send("exit")
            assert proc.wait(timeout=4)==0
        finally:
            if proc.poll() is None:proc.kill()
print(checks,"LSP requests and notifications passed")
