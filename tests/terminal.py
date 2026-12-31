"""Clean terminal workflow including source-level debugging without an IDE."""
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
examples = Path(__file__).resolve().parents[1]/"examples"

def run(*args, data="", code=0):
    p = sp.run([cli,*args],input=data,cwd=root,capture_output=True,text=True,
               env=env,timeout=45)
    assert p.returncode==code,(args,p.returncode,p.stdout,p.stderr)
    return p

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    env = {"PATH":"/usr/bin:/bin","HOME":tmp,"LANG":"C.UTF-8"}
    common=Path(__file__).with_name("editor-input.jaba")
    run("walika","mixed.jaba",data=common.read_text()+":save\nyes\n")
    assert (root/"mixed.jaba").read_bytes()==common.read_bytes()
    assert run("wachalawa","mixed.jaba").stdout=="سلام پښتو حَسن 👋\n19\n"
    run("naway","school")
    root = root/"school"
    main = root/"src/main.jaba"
    run("walika","new.jaba",data='walika\t("Jaba")\n:save\nyes\n')
    (root/"new.jaba").replace(main)
    starter = 'وليکه("Jaba")\n'
    assert main.read_text()==starter
    run("taza_ka","--offline")
    run("jor","kra","--locked","--offline")
    assert sp.check_output([root/"school"],env={},text=True)=="Jaba\n"
    main.write_text('وليکه(نام)\n')
    diagnostic=run("wagora",code=1).stderr
    assert "J1001" in diagnostic and "main.jaba:1:" in diagnostic,diagnostic
    assert "J1001" in run("پلټنه",code=1).stderr
    main.write_text('نوم = "Jaba"\nوليکه(نوم)\n')
    tests=root/"tests"
    tests.mkdir()
    (tests/"name.jaba").write_text(main.read_text())
    (tests/"name.stdout").write_text("Jaba\n")
    run("singar_ka","--check")
    run("kara_ka")
    run("wazmoya","--offline","--locked")
    debug=run("palatana","--locked",data="b 2\nc\np نوم\nدوام\n")
    assert "نوم = Jaba" in debug.stderr and debug.stdout=="Jaba\n",debug
    run("sanaduna")
    assert (root/"jaba-api/index.html").is_file()
    print("Offline terminal project with Roman input, diagnostics, tests, debug and docs passed",flush=True)

    for flags in ([],["--release"]):
        p=run("پلټنه",examples/"score.jaba",*flags,
              data="ودرېږه 6\nc\np نوم\ns\np نمرې\np اضافه\nګام\nوښيه ټول\nc\n")
        assert p.stdout=="حسن — 18\n"
        for value in ("نوم = حسن","نمرې = 16","اضافه = 2","ټول = 18","score.jaba:3"):
            assert value in p.stderr,p
        p=run("palatana",examples/"score.jaba",*flags,data="s\np نام\nq\n")
        assert not p.stdout and "«نام» نشته" in p.stderr,p
    root=Path(tmp)/"modules"
    shutil.copytree(examples/"school",root)
    p=run("palatana",data="b حساب.jaba:8\nc\np a\nclear\nc\n")
    assert "a = 16" in p.stderr and p.stdout=="18\n20\n",p
    print("Steps, inspection, early quit and imported breakpoints passed")

    # Imports are resolved by the project loader, not single-file mode.
    root = Path(tmp)
    run("naway", "preview")
    root = root / "preview"
    source = root / "src/main.jaba"
    source.write_text("""راوړه قاموس
راوړه ټولګه
جوړ_کړه زده_کوونکے
    ښکاره نوم: ليک
    ښکاره نمرې: لړۍ[پوره شمېره]

student = زده_کوونکے("مريم"، [0، 18])
marks: قاموس[ليک، پوره شمېره] = قاموس.وساته(قاموس.نوے(), "عمر", 8)
empty: ټولګه[ليک] = ټولګه.نوے()
names = ټولګه.ورزيات_کړه(empty, "حسن")
items = [1,2,3,4,5,6,7,8,9]
longtext = "LONG_TEXT"
وليکه(اوږدوالے(items))
وليکه(student.نوم)
وليکه(اوږدوالے(قاموس.کيلۍ(marks)))
وليکه(اوږدوالے(ټولګه.ارزښتونه(names)))
وليکه(اوږدوالے(longtext))
""".replace("LONG_TEXT", "ژ" * 800), encoding="utf-8")
    line = source.read_text().splitlines().index("وليکه(اوږدوالے(items))") + 1
    commands = f"b {line}\nc\np student\np marks\np names\np items\np longtext\nc\n"
    terminal = run("palatana", data=commands)
    for part in ("مريم", "[0, 18]", "عمر", "حسن", "7, 8, …]", "ژ"*511+"…"):
        assert part in terminal.stderr, (part, terminal)
    env["JABA_DEBUG_PROTOCOL"] = "1"
    commands = [{"command": "continue", "breaks": [[str(source), line]]},
                {"command": "continue", "breaks": []}]
    adapter = run("palatana", data="".join(json.dumps(c)+"\n" for c in commands))
    frames = [json.loads(s[6:]) for s in adapter.stderr.splitlines() if s.startswith("@jaba ")]
    assert [f["reason"] for f in frames] == ["entry", "breakpoint"], frames
    values = frames[1]["frames"][-1]["locals"]
    assert values["marks"] == 'قاموس {"عمر": 8}', values
    assert values["names"] == 'ټولګه {"حسن"}', values
    assert '"مريم", [0, 18]' in values["student"], values
    assert values["items"] == "[1, 2, 3, 4, 5, 6, 7, 8, …]", values
    assert values["longtext"] == "ژ"*511+"…", values
    assert terminal.stdout == adapter.stdout
    print("Bounded record, dictionary, set, list and Unicode previews passed")
