"""Exercise actual LSP frames and compare positions against the CLI."""
from pathlib import Path
import json
import os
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
    broken=project/"بل کور"
    (broken/"src").mkdir(parents=True)
    (broken/"jaba.toml").write_text("invalid manifest")
    other=broken/"src/main.jaba"
    other.write_text("x = 1")
    with sp.Popen([cli,"khidmatgar"],cwd=project,stdin=sp.PIPE,stdout=sp.PIPE) as proc:
        try:
            init=send("initialize",{"rootUri":project.as_uri(),"capabilities":{"textDocument":{"synchronization":{},"completion":{},"publishDiagnostics":{"relatedInformation":True}}}},True)
            assert init["capabilities"]["textDocumentSync"]==2
            assert "." in init["capabilities"]["completionProvider"]["triggerCharacters"]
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
            assert diag["relatedInformation"][0]["location"]["range"]["start"]["line"]==0
            start=diag["range"]["start"]
            before=bad.encode()[:d["start"]].decode().splitlines()[-1]
            assert start=={"line":1,"character":len(before.encode("utf-16-le"))//2}
            td={"textDocument":{"uri":uri}}
            huge=(Path(tmp)/"too big.jaba").as_uri()
            assert show("x"*(4194304+1),huge)[0]["code"]=="J6201"
            assert send("textDocument/documentSymbol",{"textDocument":{"uri":huge}},True) is None
            assert not show("x = 1",huge,True)
            close(huge)
            fixes=send("textDocument/codeAction",{**td,"range":diag["range"]},True)
            assert fixes[0]["edit"]["documentChanges"][0]["edits"][0]["newText"]=="نوم",fixes
            good=bad.replace("نام","نوم")
            assert show(good,uri,True)==[]
            assert source.read_text()==bad
            params={"textDocument":{"uri":uri},"position":{"line":1,"character":start["character"]+1}}
            target=send("textDocument/definition",params,True)
            assert target["range"]["start"]=={"line":0,"character":0} and target["uri"]==uri,target
            choices=send("textDocument/completion",{**td,"position":{"line":1,"character":3}},True)
            assert choices["isIncomplete"] and len(choices["items"])==16
            choices=choices["items"]
            assert any(it["label"]=="وليکه" and it["detail"]=="walika" and 'وليکه("سلام")' in it["documentation"] for it in choices)
            assert any(it["label"]=="نوم" for it in choices)
            edits=send("textDocument/formatting",params,True)
            assert 'نوم = "👋"' in edits[0]["newText"]
            assert "ليک" in send("textDocument/hover",params,True)["contents"]
            assert len(send("textDocument/references",{**params,"context":{"includeDeclaration":True}},True))==2
            assert len(send("textDocument/rename",{**params,"newName":"بل"},True)["documentChanges"][0]["edits"])==2
            assert send("textDocument/rename",{**params,"newName":"x"},True) is None
            assert send("textDocument/documentSymbol",td,True)[0]["name"]=="نوم"
            assert send("workspace/symbol",{"query":"نوم"},True)[0]["location"]["uri"]==uri
            assert send("textDocument/semanticTokens/full",td,True)["data"][:5]==[0,0,3,0,0]
            assert send("textDocument/rangeFormatting",{**td,"range":{"start":{"line":0,"character":0},"end":{"line":1,"character":0}}},True)[0]["newText"]=='نوم = "👋"'
            assert show('وليکه("walika") # walika',uri,True)==[]
            for col in [9,21]:
                assert send("textDocument/completion",{**td,"position":{"line":0,"character":col}},True)==[]
            assert show('کار_وکړه f(a، b)\n    a + b\nوليکه(f(1، 2))',uri,True)==[]
            assert send("textDocument/signatureHelp",{**td,"position":{"line":2,"character":11}},True)["activeParameter"]==1
            hints=send("textDocument/inlayHint",{**td,"range":{"start":{"line":2,"character":0},"end":{"line":2,"character":13}}},True)
            assert [h["label"] for h in hints]==["a:","b:"],hints
            call='f[T]("a,b"، g(1, 2)، [1، 2]'
            assert show('کار_وکړه f[T](a، b، c، d)\n    a\n'+call,uri,True)
            sig=send("textDocument/signatureHelp",{**td,"position":{"line":2,"character":len(call)}},True)
            assert sig["activeParameter"]==2 and len(sig["signatures"][0]["parameters"])==4,sig
            assert not show('نوم = "حسن"\nوليکه("👋 {نوم} {{نوم}}") # نوم',uri,True)
            result=send("textDocument/rename",{**td,"position":{"line":0,"character":1},"newName":"بل"},True)
            assert sorted(e["range"]["start"]["character"] for e in result["documentChanges"][0]["edits"])==[0,11],result
            show('که سم نو\n    walika_local = 1\nwalika',uri,True)
            items=send("textDocument/completion",{**td,"position":{"line":2,"character":6}},True)["items"]
            assert items[0]["detail"]=="walika" and not any(i["label"]=="walika_local" for i in items),items
            generic='کار_وکړه copy[T](x: T) -> T\n    نقل(x)\nوليکه(copy[ليک]("ه"))'
            assert not show(generic,uri,True)
            for row,col,expected in [(0,generic.index("T"),"Type parameter"),(2,7,"copy[T](x: T)")]:
                tip=send("textDocument/hover",{**td,"position":{"line":row,"character":col}},True)
                assert expected in tip["contents"],tip
            generic_site={**td,"position":{"line":0,"character":generic.index("T")}}
            assert len(send("textDocument/references",{**generic_site,"context":{"includeDeclaration":False}},True))==2
            changed=send("textDocument/rename",{**generic_site,"newName":"ډول"},True)
            assert len(changed["documentChanges"][0]["edits"])==3,changed
            assert send("textDocument/rename",{**generic_site,"newName":"ليک"},True) is None
            container='جوړ_کړه Box[T]\n    ښکاره values: لړۍ[T]\nb = Box[ليک](["حسن"])\nوليکه(b.values[0])'
            assert not show(container,uri,True)
            site={**td,"position":{"line":0,"character":container.index("T")}}
            assert "Type parameter" in send("textDocument/hover",site,True)["contents"]
            assert len(send("textDocument/references",{**site,"context":{"includeDeclaration":False}},True))==1
            changed=send("textDocument/rename",{**site,"newName":"ډول"},True)
            assert len(changed["documentChanges"][0]["edits"])==2,changed
            # The checker resolves the receiver even with the field unfinished.
            for suffix in ("", "val"):
                partial=container.replace("b.values", "b."+suffix)
                diagnostics=show(partial,uri,True)
                if suffix:
                    assert any(d["code"]=="J2024" and "values" in d["message"] for d in diagnostics),diagnostics
                pos={"line":3,"character":len("وليکه(b."+suffix)}
                fields=send("textDocument/completion",{**td,"position":pos},True)["items"]
                assert [(f["label"],f["kind"]) for f in fields]==[("values",5)],fields
            assert not show(container,uri,True)
            fieldsite={**td,"position":{"line":3,"character":8}}
            assert send("textDocument/rename",{**fieldsite,"newName":"b"},True) is None
            renamed=send("textDocument/rename",{**fieldsite,"newName":"scores"},True)
            assert len(renamed["documentChanges"][0]["edits"])==2,renamed
            ambiguous='جوړ_کړه Pair\n    ښکاره item: ليک\n    ښکاره items: ليک\n    itemSecret: ليک\np = Pair("a", "b", "c")\nوليکه(p.it)'
            diagnostics=show(ambiguous,uri,True)
            assert any(d["code"]=="J2024" and not d["data"] for d in diagnostics),diagnostics
            fields=send("textDocument/completion",{**td,"position":{"line":5,"character":10}},True)["items"]
            assert [f["label"] for f in fields]==["item","items"],fields
            records='جوړ_کړه A\n    ښکاره n: پوره شمېره\nجوړ_کړه B\n    ښکاره n: پوره شمېره\na = A(n = 1)\nb = B(n = 2)\nوليکه(a.n + b.n) # n'
            assert not show(records,uri,True)
            site={**td,"position":{"line":6,"character":8}}
            assert send("textDocument/definition",site,True)["range"]["start"]["line"]==1
            assert "A.n" in send("textDocument/hover",site,True)["contents"]
            renamed=send("textDocument/rename",{**site,"newName":"ټولټال"},True)
            assert [(e["range"]["start"]["line"],e["range"]["start"]["character"]) for e in renamed["documentChanges"][0]["edits"]]==[(1,10),(4,6),(6,8)],renamed
            conflict=show('بدلېدونکی x = "a"\nr = قرض(x)\nx = "b"\nوليکه(r)',uri,True)[0]
            assert conflict["code"]=="J3006" and conflict["range"]["start"]["line"]==2,conflict
            assert [d["location"]["range"]["start"]["line"] for d in conflict["relatedInformation"]]==[1,3],conflict
            moved=show('x = "hello"\ny = x\nوليکه(x)',uri,True)[0]
            assert moved["code"]=="J3001" and moved["relatedInformation"][0]["location"]["range"]["start"]["line"]==1,moved
            for case in json.loads(Path(__file__).with_name("diagnostics.json").read_text()):
                raw=case["source"].encode()
                source.write_bytes(raw)
                cmd=[cli,"wagora",source,"--diagnostics=machine"]
                result=sp.run(cmd,capture_output=True,text=True)
                assert result.returncode==1,result
                d=json.loads(result.stderr.splitlines()[0])
                diag=show(case["source"],uri,True)[0]
                assert d["code"]==diag["code"]==case["code"],(case,d,diag)
                assert raw[d["start"]:d["end"]].decode()==case["token"],(case,d)
                for key in ("start","end"):
                    before=raw[:d[key]].decode()
                    pos={"line":before.count("\n"),"character":len(before.split("\n")[-1].encode("utf-16-le"))//2}
                    assert diag["range"][key]==pos,(diag,pos)
                if case["relatedLine"]:
                    line=diag["relatedInformation"][0]["location"]["range"]["start"]["line"]
                    assert line+1==d["related"][0]==case["relatedLine"],(case,d,diag)
                assert diag["data"]==d["suggestions"] and diag["data"],diag
                assert all(word in diag["message"] for word in case["words"]),(case,diag)
                source.write_bytes(case["repair"].encode())
                assert not show(case["repair"],uri,True),case
                sp.run(cmd,check=True)
            borrowed='x = "حسن"\ny = قرض(x)\nوليکه(y)'
            assert not show(borrowed,uri,True)
            edits=send("textDocument/rename",{**td,"position":{"line":0,"character":0},"newName":"نوم"},True)
            assert len(edits["documentChanges"][0]["edits"])==2,edits
            shadow='x = 1\nکه سم نو\n    x: پوره شمېره = 2\n    وليکه(x)\nوليکه(x) # x'
            assert show(shadow,uri,True)==[]
            result=send("textDocument/rename",{**td,"position":{"line":3,"character":10},"newName":"y"},True)
            assert sorted(e["range"]["start"]["line"] for e in result["documentChanges"][0]["edits"])==[2,3],result
            send("textDocument/didChange",{"textDocument":{"uri":uri,"version":200},"contentChanges":[{"range":{"start":{"line":4,"character":6},"end":{"line":4,"character":7}},"text":"missing"}]})
            assert recv()["params"]["diagnostics"][0]["code"]=="J1001"
            send("textDocument/didChange",{"textDocument":{"uri":uri,"version":199},"contentChanges":[{"text":"x = 5"}]})
            assert send("textDocument/documentSymbol",td,True)[0]["name"]=="x"
            close(uri)
            src=project/"src/main.jaba"
            assert show(src.read_text(),src.as_uri())==[]
            assert show(other.read_text(),other.as_uri())
            call=next(i for i,line in enumerate(src.read_text().splitlines()) if line.startswith("وليکه"))
            target=send("textDocument/definition",{"textDocument":{"uri":src.as_uri()},"position":{"line":call,"character":7}},True)
            assert target["uri"]==(project/"src/حساب.jaba").as_uri(),target
            close(other.as_uri())
            symbols=send("workspace/symbol",{"query":"جمع"},True)
            assert any(x["location"]["uri"].endswith(".jaba") and x["name"]=="جمع" for x in symbols),symbols
            callsite={"textDocument":{"uri":src.as_uri()},"position":{"line":call,"character":7}}
            links=send("textDocument/references",{**callsite,"context":{"includeDeclaration":True}},True)
            assert len(links)==4,links
            assert "جمع" in send("textDocument/hover",callsite,True)["contents"]
            imported={"textDocument":{"uri":src.as_uri()},"position":{"line":0,"character":src.read_text().index("جمع")}}
            changed=send("textDocument/rename",{**imported,"newName":"جمع_کړه"},True)
            assert len(changed["documentChanges"])==2,changed
            assert sum(len(d["edits"]) for d in changed["documentChanges"])==2
            assert send("textDocument/rename",{**callsite,"newName":"f"},True) is None
            assert show("راوړه حساب\nوليکه(حساب.حد())",src.as_uri(),True)[0]["code"]=="J6018"
            imported_error=show('راوړه حساب\nوليکه(حساب.جمع("۲"، 3))',src.as_uri(),True)[0]
            assert imported_error["code"]=="J2003" and "«a»" in imported_error["message"],imported_error
            decl=imported_error["relatedInformation"][0]["location"]
            module=project/"src/حساب.jaba"
            assert decl["uri"]==module.as_uri(),decl
            pos=decl["range"]["start"]
            assert module.read_text().splitlines()[pos["line"]][pos["character"]:].startswith("a:"),decl
            outside=Path(tmp)/"outside.jaba"
            outside.write_text("ښکاره برخه outside\nښکاره کار_وکړه hidden()\n    1\n")
            link=project/"src/outside.jaba"
            try:
                link.symlink_to(outside)
            except OSError as exc:
                # Personal Windows profiles can lack Create symbolic links.
                if getattr(exc,"winerror",None)!=1314 or os.getenv("GITHUB_ACTIONS"):
                    raise
                print("Skipped symlink test: Windows profile lacks permission")
            else:
                assert show("راوړه outside\nوليکه(outside.hidden())",src.as_uri(),True)[0]["code"]=="J6017"
                assert send("workspace/symbol",{"query":"hidden"},True)==[]
                link.unlink()
                print("External import rejected and hidden from workspace search")
            lib=project/"src/حساب.jaba"
            assert not show(src.read_text(),src.as_uri(),True)
            send("textDocument/didOpen",{"textDocument":{"uri":lib.as_uri(),"version":1,"languageId":"jaba","text":lib.read_text().replace("a + b","missing + b")}})
            batch=[recv()["params"] for _ in range(2)]
            by_uri={d["uri"]:d["diagnostics"] for d in batch}
            assert by_uri[lib.as_uri()][0]["code"]=="J1001" and not by_uri[src.as_uri()],batch
            close(lib.as_uri())
            restored=recv()["params"]
            assert restored["uri"]==src.as_uri() and not restored["diagnostics"],restored
            close(src.as_uri())
            module=lib.read_text().replace("    20","    cap = 20\n    cap")
            assert not show(module,lib.as_uri())
            localp={"textDocument":{"uri":lib.as_uri()},"position":{"line":4,"character":5}}
            assert send("textDocument/definition",localp,True)["range"]["start"]["line"]==3
            assert "پوره شمېره" in send("textDocument/hover",localp,True)["contents"]
            rename=send("textDocument/rename",{**localp,"newName":"limit"},True)
            assert len(rename["documentChanges"][0]["edits"])==2,rename
            assert "cap" not in lib.read_text()
            close(lib.as_uri())
            assert show(lib.read_text().replace('a + b','missing + b'),lib.as_uri())[0]["code"]=="J1001"
            close(lib.as_uri())
            public_record=lib.read_text()+'\nښکاره جوړ_کړه Score\n    ښکاره value: پوره شمېره\n'
            assert not show(public_record,lib.as_uri())
            client='د حساب نه راوړه Score\na = Score(value = 5)\nوليکه(a.value)'
            send("textDocument/didOpen",{"textDocument":{"uri":src.as_uri(),"version":1,"languageId":"jaba","text":client}})
            for _ in range(2):
                msg=recv()["params"]
                assert not msg["diagnostics"],msg
            read={"textDocument":{"uri":src.as_uri()},"position":{"line":2,"character":8}}
            assert send("textDocument/definition",read,True)["uri"]==lib.as_uri()
            refs=send("textDocument/references",{**read,"context":{"includeDeclaration":True}},True)
            assert len(refs)==3,refs
            edits=send("textDocument/rename",{**read,"newName":"marks"},True)["documentChanges"]
            assert {d["textDocument"]["uri"]:len(d["edits"]) for d in edits}=={lib.as_uri():1,src.as_uri():2},edits
            assert all(d["textDocument"]["version"] is not None for d in edits)
            assert "Score" not in src.read_text()+lib.read_text()
            send("shutdown",request=True)
            send("exit")
            assert proc.wait(timeout=4)==0
        finally:
            if proc.poll() is None:proc.kill()
# Wire units vary independently of the original UTF-8 compiler spans.
for encoding in ["utf-8","utf-32","utf-16"]:
    def units(s):
        return len(s.encode("utf-8")) if encoding=="utf-8" else len(s.encode("utf-16-le"))//2 if encoding=="utf-16" else len(s)
    with sp.Popen([cli,"khidmatgar"],stdin=sp.PIPE,stdout=sp.PIPE) as proc:
        try:
            caps={"general":{"positionEncodings":["other",encoding,"utf-16"]},"textDocument":{"synchronization":{}}}
            assert send("initialize",{"capabilities":caps},True)["capabilities"]["positionEncoding"]==encoding
            send("initialized")
            uri="untitled:encoding"
            td={"textDocument":{"uri":uri}}
            prefix='x = ["👋"، '
            text='نوم = "حسن"\r\n'+prefix+'نام]'
            diag=show(text,uri)[0]
            assert diag["range"]["start"]=={"line":1,"character":units(prefix)},diag
            assert diag["range"]["end"]["character"]==units(prefix+"نام"),diag
            assert send("textDocument/semanticTokens/full",td,True)["data"][2]==units("نوم")
            send("textDocument/didChange",{"textDocument":{"uri":uri,"version":checks+1},"contentChanges":[{"range":diag["range"],"text":"نوم"}]})
            assert not recv()["params"]["diagnostics"]
            loc=send("textDocument/definition",{**td,"position":diag["range"]["start"]},True)
            assert loc["range"]["end"]=={"line":0,"character":units("نوم")},loc
            if encoding!="utf-32":
                inside={"line":1,"character":units('x = ["')+1}
                assert send("textDocument/definition",{**td,"position":inside},True) is None
            send("shutdown",request=True)
            send("exit")
            assert proc.wait(timeout=4)==0
        finally:
            if proc.poll() is None:proc.kill()
# Open a real locked client with a disconnected mirror and an empty PATH.
# Examining the workspace must not spawn a build, provider or downloader.
with tempfile.TemporaryDirectory(prefix="Jaba offline ") as tmp:
    root = Path(tmp).resolve()
    demo = Path(__file__).resolve().parents[1] / "examples/package-client"
    project = root / "client"
    shutil.copytree(demo / "client", project)
    registry = root / "registry"
    cache = root / "cache"
    env = dict(os.environ, JABA_REGISTRY=str(registry), JABA_CACHE=str(cache))
    sp.run([sys.executable, demo / "mirror.py", registry], check=True, timeout=15)
    sp.run([cli, "taza_ka"], cwd=project, check=True, env=env, timeout=30)
    registry.rename(root / "disconnected")
    src = project / "src/main.jaba"
    saved = src.read_bytes()
    lock = (project / "jaba.lock").read_bytes()
    env["PATH"] = str(root / "empty")
    with sp.Popen([cli, "khidmatgar"], cwd=project, env=env,
                  stdin=sp.PIPE, stdout=sp.PIPE) as proc:
        try:
            send("initialize", {"rootUri":project.as_uri(), "capabilities":{}}, True)
            send("initialized")
            assert show(src.read_text(), src.as_uri()) == []
            bad = 'راوړه summary\nوليکه(summary.report("سلام"))'
            issue = show(bad, src.as_uri(), True)[0]
            assert issue["code"] == "J2003", issue
            assert show(src.read_text(), src.as_uri(), True) == []
            send("shutdown", request=True)
            send("exit")
            assert proc.wait(timeout=5) == 0
        finally:
            if proc.poll() is None:
                proc.kill()
    assert src.read_bytes() == saved and (project / "jaba.lock").read_bytes() == lock
    assert not registry.exists()
print("Disconnected locked dependency analysis and unsaved repair passed")
print(checks,"LSP requests and notifications passed")
