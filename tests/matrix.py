"""Produce real native output and source ranges for the browser parity check."""
from pathlib import Path
import json
import subprocess as sp
import sys
import tempfile


def extra():
    modules = "ازموينه JSON CSV بايټ زېرمه فايل لار نظام TOML اختيارونه"
    lines = ["راوړه " + name for name in modules.split()]

    def checked(expr, show="result"):
        lines.append(f'''وګوره {expr}
    کامياب(result)
        وليکه({show})
    غلطي(reason)
        وليکه("failure")''')

    checked('ازموينه.شمېره(1,1)')
    checked('ازموينه.ليک("پښتو","پښتو")')
    checked('ازموينه.قطارونه([1],[1])')
    checked('ازموينه.غلطي("a","abc")')
    checked('JSON.قيمت("[1]","/0")')
    checked('JSON.ليک("[\\"حسن\\"]","/0")')
    checked('JSON.شمېره("[1]","/0")')
    checked('JSON.سينګار_کړه("[1]")')
    checked('JSON.لړۍ(["1","2"])')
    checked('JSON.قطارونه("1 2",3)', "result[1]")
    checked('CSV.ولوله("a,b",",")', "result[0]")
    checked('CSV.سرليک("a,b\\n1,2",",")', "result[0]")
    checked('CSV.وليکه(["[\\"a\\",\\"b\\"]"],",")')
    checked('بايټ.شپاړس([244])')
    checked('بايټ.ولوله("ff")', "result[0]")
    checked('بايټ.واړوه([65])')
    checked('بايټ.راواړوه("QQ==")', "result[0]")
    checked('بايټ.وليکه(1,2,سم)', "اوږدوالے(result)")
    checked('بايټ.شمېره([1,0],0,2,سم)')
    lines.append("""وګوره زېرمه.کم_کړه([42])
    کامياب(data)
        وګوره زېرمه.خلاص_کړه(data,20)
            کامياب(bytes)
                وليکه(bytes[0])
            غلطي(error)
                وليکه("failure")
    غلطي(error)
        وليکه("failure")""")
    checked('فايل.وليکه("marks","۸")')
    checked('فايل.ورزيات_کړه("marks","0")')
    checked('فايل.ولوله("marks")')
    checked('فايل.اندازه("marks")')
    checked('فايل.فهرست(".")', "result[0]")
    checked('فايل.لرې_کړه("marks")')
    lines += ['وليکه(لار.يوځاے_کړه("a","b"))', 'وليکه(لار.برخې("a/b")[1])',
              'وليکه(لار.سمه_کړه("a/../b"))', 'وليکه(لار.وروستاړی("a.txt"))',
              'وليکه(اوږدوالے(نظام.نوم()) > 0)', 'وليکه(اختيارونه.مرسته("app",["--help"]))']
    checked('لار.ورزيات_کړه("a","b")')
    checked('نظام.ارزښتونه()', 'اوږدوالے(result)')
    checked('TOML.قيمت("a=1","a")')
    checked('اختيارونه.ولوله(["--debug"],["--debug"])', 'اوږدوالے(result)')
    lines.append("""وګوره نظام.پوښتنه(">")
    کامياب(value)
        وګوره value
            شته(line)
                وليکه(line)
            نشته
                وليکه("empty")
    غلطي(reason)
        وليکه("failure")""")
    return "\n".join(lines) + "\n"


def shared():
    return {**{name: sp.check_output([sys.executable, "tests/" + name + ".py", "--matrix"],
                                    text=True) for name in ("standard", "containers")},
            "extra": extra()}


def paired(cli, project, source):
    """Compare real native executions with the same sources in a fresh VM."""
    from differential import generate
    import re

    def rejected(text, code):
        source.write_text(text, encoding="utf-8")
        p = sp.run([cli, "wagora", "--diagnostics=machine"], cwd=project,
                   capture_output=True, text=True, timeout=10)
        assert p.returncode == 1, (text, p)
        error = json.loads(p.stderr.splitlines()[0])
        assert error["code"] == code, (text, error)
        return dict(text=text, diagnostic=error)

    def executed(text, code=None):
        source.write_text(text, encoding="utf-8")
        p = sp.run([cli, "wachalawa"], cwd=project, input="", capture_output=True,
                   text=True, timeout=40)
        assert p.returncode == (3 if code else 0), (text, p.stderr)
        fault = None
        if code:
            m = re.search(r"main\.jaba:(\d+):(\d+) (J\d+)", p.stderr)
            assert m and m[3] == code, (text, p.stderr)
            fault = [int(m[1]), int(m[2]), code]
        else:
            assert not p.stderr, p.stderr
        return dict(text=text, output=p.stdout, fault=fault)

    for item in json.loads(Path("tests/ownership.json").read_text()):
        yield rejected(item["invalid"], item["code"])
        good = executed(item["valid"])
        assert good["output"].rstrip("\n") == item["output"], item
        yield good
    for item in json.loads(Path("tests/diagnostics.json").read_text()):
        yield rejected(item["source"], item["code"])
        yield executed(item["repair"])
    yield rejected('نوم = "👩🏽‍💻"\nوليکه("🌷 {نام}")', "J1001")
    yield rejected('وليکه("📘")\nوليکه(۱۲3)', "J0006")
    for text, expected, code in generate():
        result = executed(text, code)
        assert result["output"] == expected
        yield result
    yield executed('وليکه("📚")\nوليکه(اوږدوالے("👩🏽‍💻") / ۰)', "J5002")


def main():
    cli = Path(sys.argv[1]).resolve()
    matrix = json.loads(Path("dist/playground/catalog.json").read_text())
    result = {"programs": [], "diagnostics": []}
    cases = shared()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        sp.run([cli, "naway", "parity"], cwd=root, check=True, stdout=sp.DEVNULL)
        project = root / "parity"
        source = project / "src/main.jaba"
        result["paired"] = list(paired(cli, project, source))
        blank = root / "empty"
        blank.mkdir()
        for name, text in cases.items():
            source.write_text(text)
            exe = root / name
            sp.run([cli, "jor", "kra", "-o", exe], cwd=project, check=True,
                   stdout=sp.DEVNULL, timeout=60)
            output = sp.check_output([exe], cwd=blank, text=True, input="مريم\n", timeout=20)
            assert not list(blank.iterdir())
            if name == "extra":
                assert "failure" not in output, output
            result["programs"].append(dict(name=name, text=text, output=output))
        for item in matrix["entries"]:
            module = item["module"]
            call = module + "." + item["name"] + "("
            if item["capability"] != "native":
                assert any(call in text for text in cases.values()), item
            # Extra arguments must be rejected at the same source span in both engines.
            text = f'راوړه {module}\nوليکه({call}1,2,3,4,5))'
            source.write_text(text)
            p = sp.run([cli, "wagora", "--diagnostics=machine"], cwd=project,
                       capture_output=True, text=True, timeout=10)
            assert p.returncode == 1, (text, p)
            error = json.loads(p.stderr.splitlines()[0])
            assert error["line"] == 2, (text, error)
            result["diagnostics"].append(dict(text=text, error=error))
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
