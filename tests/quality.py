from catalog_cases import Cases, cli
import json
import subprocess as sp
from pathlib import Path

previous = None
for flags in ([], ["--release"]):
    t = Cases("ازموينه ریکارډ وخت فايل لار")
    t.program.append('''کار_وکړه square(x: پوره شمېره) -> هو_نه
    x * x >= 0

کار_وکړه negative(x: پوره شمېره) -> هو_نه
    x * x < 0

کار_وکړه fixture() -> نتيجه[ليک]
    path = کوشش_وکړه(ازموينه.پوښۍ())
    size = کوشش_وکړه(فايل.وليکه(لار.يوځاے_کړه(path، "ازموينه")، "حسن"))
    clean = کوشش_وکړه(ازموينه.پاک_کړه(path))
    کامياب(path)

وليکه(ازموينه.ساعت(1234))
''')
    t.add("ازموينه.تېر_کړه(2)", 1236)
    t.plain("وخت.اوس()",1236)
    t.add('ریکارډ.وليکه(1,2,"hidden",سم)', "ناسم")
    t.add('ریکارډ.وليکه(2,1,"سلام حسن",سم)', "سم")
    t.add('ریکارډ.وليکه(3,1,"پام",ناسم)', "سم")
    t.add("ازموينه.شمېره(2,2)", "سم")
    t.add('ازموينه.ليک("حسن","عمر")', "")
    t.add('ازموينه.غلطي("UTF-8","ناسم UTF-8")', "سم")
    t.add("ازموينه.قطارونه([1,2],[1,3])", "")
    t.add("ازموينه.خاصيت(77,500,square)","سم")
    t.add("ازموينه.خاصيت(77,500,negative)", "")
    t.add("ازموينه.خاصيت(77,500,negative)", "")
    t.add("fixture()", "")
    t.add('ازموينه.پاک_کړه(".")', "")
    t.plain('ریکارډ.تفصيل("CSV","قطار 2")',"")
    t.plain("ازموينه.اصلي_وخت() > 1236","سم")
    t.build(*flags)
    result = sp.run(["./app"],cwd=t.root,text=True,check=True,capture_output=True,timeout=15)
    lines = result.stdout.splitlines()
    assert lines.pop(0) == "1234"
    assert len(lines)==len(t.expected),lines
    for actual, expected in zip(lines,t.expected):
        if expected:
            assert actual==expected, (actual,expected)
    assert "main.jaba:" in lines[6] and "«حسن»" in lines[6] and "«عمر»" in lines[6],lines
    assert "قطار 2" in lines[8] and "«3»" in lines[8]
    assert lines[10] == lines[11] and "تخم 77" in lines[10]
    if previous is not None:
        assert previous == lines[10]
    previous = lines[10]
    assert Path(lines[12]).is_absolute() and not Path(lines[12]).exists()
    assert "پوښۍ نشته" in lines[13]
    assert "CSV — قطار 2" in lines[14] and "main.jaba:" in lines[14]
    first,second = result.stderr.splitlines()
    event = json.loads(first)
    assert event["message"]=="سلام حسن" and event["time"]==1236 and event["level"]=="پام"
    assert "main.jaba:" in event["source"] and "پام" in second
    t.program=['''کار_وکړه divide(x: پوره شمېره) -> پوره شمېره
    8 / x
کار_وکړه outer(x: پوره شمېره) -> پوره شمېره
    divide(x)
وليکه(outer(0))''']
    t.build(*flags)
    result = sp.run(["./app"],cwd=t.root,text=True,capture_output=True,timeout=10)
    assert result.returncode==3 and "J5002" in result.stderr
    for line in (2,4,5):
        assert f"main.jaba:{line}:" in result.stderr,result.stderr
    t.close()
    print("Assertions, seed, clock, cleanup, filtering, JSON and traces passed",flags,flush=True)
