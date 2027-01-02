"""Exercise the installed CLI, including an actual Unix pseudo-terminal."""
import json
import os
import pty
import select
import subprocess as sp
import sys
import tempfile
from pathlib import Path

cli = Path(sys.argv[1]).resolve()
runs = 0


def run(*args, status=0, data="", path=None):
    global runs
    env = dict(os.environ)
    if path is not None:
        env["PATH"] = path
    r = sp.run([cli, *args], input=data, capture_output=True, text=True,
               timeout=30, env=env)
    assert r.returncode == status, (args, r.returncode, r.stderr)
    runs += 1
    return r


def terminal(dest):
    master, slave = pty.openpty()
    try:
        with sp.Popen([cli, "walika", dest], stdin=slave, stdout=slave,
                      stderr=slave) as process:
            try:
                assert select.select([master], [], [], 5)[0]
                os.read(master, 4096)
                os.write(master, b'walika\t("ac"\x1b[D\x1b[Db\x1b[C\x1b[C)\n')
                os.write(master, b'\x1b[200~# walika\t\x1b[201~\n:save\nyes\n')
                assert process.wait(timeout=8) == 0
            finally:
                if process.poll() is None:
                    process.kill()
        assert dest.read_text() == 'وليکه("abc")\n# walika\t\n', dest.read_bytes()
    finally:
        os.close(slave)
        os.close(master)


with tempfile.TemporaryDirectory() as tmp:
    os.chdir(tmp)
    f = Path("سبق 1.jaba")
    exe = f.with_suffix("")
    assert run("mrasta").stdout == run("مرسته").stdout
    assert "0.6.0" in run("--version").stdout
    run("jor", status=2)
    terminal(Path("term.jaba"))
    data = 'walika\t("salam\t dunya\t")\n:tokens\n:preview\n:save\nyes\n'
    output = run("وليکه", f, data=data).stdout
    assert "1:1 word" in output and "سلام دنيا" in output
    assert f.read_text() == 'وليکه("سلام دنيا")\n'
    # Type the complete classroom example with an ASCII keyboard.
    classroom = Path("score.jaba")
    keys = """## Add a bonus to a score.
Kar_oka| hisab|(nambre|, izafa| = 2)
    nambre| jama| izafa|

nom| = "hassan|"
tol| = hisab|(digits16|)
ka| tol| 18 ya| zyat| day| no|
    walika|("{nom|} dash| {tol|}")
gani|
    walika|("bia| koshish| okra|")
:save
yes
""".replace("|", "\t")
    assert keys.isascii()
    run("walika",classroom,data=keys)
    direct = Path(__file__).resolve().parents[1] / "examples/score.jaba"
    assert classroom.read_text() == direct.read_text().replace("،", ","), classroom.read_text()
    assert run("wachalawa",classroom).stdout == "حسن — 18\n"
    before = f.read_bytes()
    run("walika", f, data=":undo\n:save\nno\n:quit\n")
    assert before == f.read_bytes()
    run("وګوره", f, path="")
    run("جوړ", "کړه", f)
    assert sp.check_output([exe.resolve()], env={"PATH": ""}) == "سلام دنيا\n".encode()
    assert run("وچلوه", f).stdout == "سلام دنيا\n"
    run("walika", "other.jaba", data="ka\t\x1b\nnom\t\x1a\n:save\nهو\n")
    assert Path("other.jaba").read_text() == "ka\nnom\n"
    old = exe.read_bytes()
    run("jor", "kra", f, path="", status=2)
    Path("clang-18").symlink_to("/bin/false")
    run("jor", "kra", f, path=tmp, status=2)
    run("wachalawa", f, path=tmp, status=2)
    assert exe.read_bytes() == old
    Path("other").symlink_to(f)
    run("jor", "kra", f, "-o", "other", status=2)
    run("jor", "kra", f, "-o", f, status=2)
    exe.write_text("mine")
    run("jor", "kra", f, status=2)
    assert exe.read_text() == "mine" and f.read_bytes() == before
    f.write_text('نوم = "حسن"\r\nوليکه(نام)\r\nوليکه("{بل}")')
    for mode in ["normal", "expert", "beginner", "machine"]:
        err = run("wagora", f, "--diagnostics="+mode, status=1).stderr
        assert err.count("J1001") == 2
        if mode == "machine":
            a, b = map(json.loads, err.splitlines())
            assert (a["line"], a["column"], a["related"]) == (2, 7, [1, 1])
            assert a["suggestions"] and a["schema"] == 1
            for d, word in [(a, "نام"), (b, "بل")]:
                assert f.read_bytes()[d["start"]:d["end"]].decode() == word
        else:
            assert "غلطي" in err and ":2:7" in err
            if mode != "expert":
                assert "وليکه(نوم)" in err and r"\r" not in err
    for src, marker in [
        ("که سم نو\n    که سم نو\n      وليکه(1)", "8"),
        ("که سم نو\n\tوليکه(1)", "J0002"),
        ("x = 1۸", "J0006"), ("x = 1\r", "J0001"),
        ("x\u202ey = 0", "U+202E"), ('x = "abc', "J0005"),
        ("x = 1\nx = 2", "J2009"), ('x = "2" + 1', "J2003"),
        ("که سم\n    وليکه(1)", "نو"), ("x = 1 < 2 < 3", "او"),
        ('a = "hello"\nb = a\nوليکه(a)', "J3001"),
        ("x = 9223372036854775808", "J2002"),
        ("x = 2.5555555", "J2035"), ("x = ۲.5", "J0006"), ("وليکه("+"("*257+"0"+")"*258, "J0008"),
        (b"x = \xff", "UTF-8")
    ]:
        f.write_bytes(src if isinstance(src, bytes) else src.encode())
        failure = run("jor", "kra", f, "-o", "absent", status=1)
        assert marker in failure.stderr and not Path("absent").exists(), (src, failure)
    f.write_text("#\u202e\n"*25 + 'وليکه(1)')
    assert "U+202E" in run("wagora", f).stderr
    f.write_text("x =\ny =")
    assert len(run("wagora", f, "--diagnostics=machine", status=1).stderr.splitlines()) == 2
    f.write_text('x = 1\n' + 'وليکه(missing)\n'*25)
    errors = run("wagora", f, "--diagnostics=machine", status=1).stderr.splitlines()
    assert len(errors) == 21 and json.loads(errors[-1])["code"] == "J0012"
    f.write_bytes(b" " * (4194304+1))
    run("wagora", f, status=2)
print(runs, "CLI calls and terminal walkthrough passed")

# A beginner needs a repair for this literal, including each side of a decimal.
with tempfile.TemporaryDirectory(prefix="زما د ژبې سبق ") as tmp:
    os.chdir(tmp)
    lesson = Path("زما حساب.jaba")
    for literal, ascii_form, local_form, output in [
        ("۷5", "75", "۷۵", "75"),
        ("۲.5", "2.5", "۲.۵", "2.5"),
        ("٠9۳", "093", "۰۹۳", "93"),
    ]:
        original = f'وليکه("بِ")\nوليکه({literal})\n'.encode()
        lesson.write_bytes(original)
        message = run("وګوره", lesson, "--diagnostics=beginner", status=1).stderr
        assert "J0006 غلطي" in message and "کرښه 2" in message
        hint = f"{ascii_form} يا {local_form}"
        assert hint in message and "که سم نو" not in message, message
        raw = run("wagora", lesson, "--diagnostics=machine", status=1).stderr
        errors = list(map(json.loads, raw.splitlines()))
        assert len(errors) == (2 if literal == "٠9۳" else 1)
        for err in errors:
            assert (err["code"], err["line"], err["path"]) == ("J0006", 2, str(lesson))
            assert hint in err["suggestions"][0]
            assert original[err["start"]:err["end"]].decode() in literal
        assert lesson.read_bytes() == original
        for repair in (ascii_form, local_form):
            lesson.write_bytes(original.replace(literal.encode(), repair.encode()))
            run("سينګار_کړه", lesson)
            formatted = lesson.read_bytes()
            run("singar_ka", lesson)
            assert formatted == lesson.read_bytes() and repair.encode() in formatted
            run("wagora", lesson)
            assert run("وچلوه", lesson).stdout == "بِ\n" + output + "\n"
    lesson.write_text("x = 1" + "۲" * 60)
    raw = run("wagora", lesson, "--diagnostics=machine", status=1).stderr
    assert [json.loads(row)["code"] for row in raw.splitlines()] == ["J0006"] * 20 + ["J0012"]
    assert all("۲۲" not in json.loads(row)["suggestions"][0] for row in raw.splitlines()[:-1])
    for case in json.loads(Path(__file__).with_name("diagnostics.json").read_text()):
        if case["code"] not in ("J2003", "J2030"):
            continue
        lesson.write_text(case["source"])
        msg = run("wagora", lesson, "--diagnostics=beginner", status=1).stderr
        assert case["code"] in msg
        if case["code"] == "J2030":
            assert "څانګه" in msg and "شمېره_ولوله" not in msg
        else:
            assert "بېل قسمونه" in msg and "نمرې: لړۍ" not in msg
        lesson.write_text(case["repair"])
        run("وګوره", lesson)
print("Pashto and Roman commands, beginner messages and mixed-digit repairs passed")

# A reader like head may close the catalog before the last row.
if os.name == "posix":
    reader, writer = os.pipe()
    os.close(reader)
    with os.fdopen(writer, "wb") as pipe:
        result = sp.run([cli, "kitabtoon"], stdout=pipe, stderr=sp.PIPE, timeout=10)
    assert result.returncode == 0 and not result.stderr, result
