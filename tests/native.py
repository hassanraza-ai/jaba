"""Compile each case with both optimization settings, then execute directly."""
from pathlib import Path
import subprocess as sp
import sys
import os
import tempfile
import json

cli = Path(sys.argv[1]).resolve()
examples = Path(__file__).resolve().parents[1] / 'examples'
score = (examples/'score.jaba').read_text()
cases = [
    ((examples/'salam.jaba').read_text(), "سلام دنيا"),
    (score, "حسن — 18"),
    (score.replace("۱۶","۱۵"), "بیا کوشش وکړه"),
    ((examples/'loops.jaba').read_text(), "35"),
    ((examples/'marks.jaba').read_text(), "3\n2\n39"),
    ("""کار_وکړه f(x: پوره شمېره) -> پوره شمېره
    که x == 0 نو
        واپس ورکړه 1
    x * f(x - 1)
کار_وکړه شروع()
    وليکه(f(5))""","120"),
    ("""کار_وکړه name(x، b = 4)
    a = "hello"
    که x نو
        واپس ورکړه a
    "hi {b}"
وليکه(name(سم))
وليکه(name(b=3,x=غلط))""","hello\nhi 3"),
    ("""بدلېدونکی x = 0
د 1 نه تر 10 پورې
    x = x + 1
د 3 نه تر 3 پورې
    x = x + 1
د 2 نه تر 1 پورې
    x = 0
د 9223372036854775807 نه تر 9223372036854775807 پورې
    x = x + 1
وليکه(x)""","12"),
    ("""بدلېدونکی n = 0
تر څو سم
    x = "a"
    n = n + 1
    که n < 2 نو
        دوام ورکړه
    ودرېږه
وليکه(n)""","2"),
    ('وليکه(2 جمع 3 * 4)\nوليکه((2 جمع 3) ضرب 4)\nوليکه(2 ** 3 طاقت 2)\nوليکه(-2 ** 2)',"14\n20\n512\n-4"),
    ("وليکه(-7 / 3)\nوليکه(-7 % 3)\nوليکه(0 ** 0)\nوليکه(-9223372036854775808)", "-2\n-1\n1\n-9223372036854775808"),
    ("وليکه(سم يا 1 / 0 == 0)\nوليکه(غلط او 1 / 0 == 0)","سم\nناسم"),
    ("x = 18\nوليکه(x د 18 نه کم دے يا x 60 يا زيات دے)\nوليکه(x 18 يا زيات دے او x د 60 نه کم دے)","ناسم\nسم"),
    ('x = ["a","b"]\nوليکه(x[0])\nوليکه(x[1])\nوليکه(شمېر(x، "b"))',"a\nb\n1"),
    ('وليکه("{{نوم}}")\nوليکه(اوږدوالے("بَ"))\nوليکه(123 == ۱۲۳)\nوليکه(١٢٣)\nوليکه(\'پ\')',"{نوم}\n1\nسم\n123\nپ"),
    ('ټاکلے n = 42\nوليکه(n)\nوليکه(2147483648)',"42\n2147483648"),
    ('a: لړۍ[پوره شمېره] = []\nوليکه(مجموعه(a))',"0"),
    ('x = "حسن"\nوليکه(x)\nوليکه(x)\ny = x\nوليکه(y)',"حسن\nحسن\nحسن"),
    ("وليکه(9223372036854775807 + 1)",1),
    ("وليکه(-9223372036854775808 / -1)",1),
    ("وليکه(5 / 0)",2),("وليکه(2 ** -1)",3),
    ("وليکه([10][-1])",4),("وليکه([10][1])",4),
    ('ټاکلے a = "a"\nټاکلے b = a\nوليکه(b)\nوليکه(a)',"a\na"),
    ('نوم = "حسن"\r\nscore = ۱۶ # 17\r\nوليکه("{نوم} # {score}")', "حسن # 16"),
    ('که سم نو\n    که رښتيا نو\n        وليکه(صحيح)\nوليکه(دروغ)', "سم\nناسم"),
    ('کار_وکړه add(x, y)\n    x+y\nوليکه(add(1,2))\nوليکه(add(1،2))', "3\n3"),
    ('عمر = 18\nوليکه(عمر د 18 نه زيات دے)\nوليکه(عمر د 18 سره برابر نه دے)\nوليکه(نه عمر == 17 او سم)',"ناسم\nناسم\nسم"),
    ('د 1 نه تر 10 پورې\n    وليکه("سلام")', "\n".join(["سلام"]*10)),
    ('وليکه(-9223372036854775808 % -1)', 1),
    ('وليکه(مجموعه([9223372036854775807, 1]))', 1),
    ('کار_وکړه f(x: پوره شمېره) -> پوره شمېره\n    f(x)\nوليکه(f(1))',8),
    ('کار_وکړه id(x)\n    وليکه(x)\n    x\nکار_وکړه f(a,b=id(35))\n    a+b\nوليکه(f(b=id(2),a=id(3)))\nوليکه(f(id(1)))',"2\n3\n5\n1\n35\n36"),
    ('کار_وکړه early()\n    x = ["a","b"]\n    د هر s په x کښې\n        وليکه(s)\n        واپس ورکړه\nearly()', "a"),
    ('x = ["a"]\nوليکه(x[3])',4),
    ('x = "a"\nوليکه(x)\nوليکه(10%0)',2),
    ('بدلېدونکی a = "a"\nb = a\na = "b"\nوليکه(b)\nوليکه(a)',"a\nb"),
]
functions = (examples.parent / "plan/functions.md").read_text().split("```text\n")
for source, answer in zip(functions[1:], ["15", "15\n7"], strict=True):
    cases.append((source.split("```")[0],answer))
cases.extend([(score.rstrip().replace("\n", "\r\n")+"\r\n", "حسن — 18"),
              (score.rstrip(), "حسن — 18")])
cases.extend([
    ((examples/"traffic.jaba").read_text(),"ودرېږه\nپام کوه\nځه"),
    ((examples/"event.jaba").read_text(),"7\nحسن — 18\nغيرحاضر"),
    ("""انتخاب E
    X(پوره شمېره)
    Y
کار_وکړه make() -> E
    وليکه(1)
    E.X(4)
کار_وکړه value() -> پوره شمېره
    وګوره make()
        Y
            واپس ورکړه 0
        X(n)
            واپس ورکړه n
وليکه(value())""","1\n4"),
])
cases.extend([
    ("""کار_وکړه pick(flag: هو_نه) -> امکان[پوره شمېره]
    که flag نو
        واپس ورکړه شته(5)
    نشته
کار_وکړه plus(flag: هو_نه) -> امکان[پوره شمېره]
    v = کوشش_وکړه(pick(flag))
    شته(v + 1)
د هر f په [سم، غلط] کښې
    وګوره plus(f)
        شته(v)
            وليکه(v)
        نشته
            وليکه(0)""","6\n0"),
    ("""کار_وکړه read(flag: هو_نه) -> نتيجه[ليک، پوره شمېره]
    که flag نو
        واپس ورکړه کامياب("حسن")
    غلطي(7)
کار_وکړه size(flag: هو_نه) -> نتيجه[پوره شمېره، پوره شمېره]
    x = کوشش_وکړه(read(flag))
    کامياب(اوږدوالے(x))
د هر f په [سم، غلط] کښې
    وګوره size(f)
        کامياب(v)
            وليکه(v)
        غلطي(e)
            وليکه(e)""","3\n7"),
])
cases.extend([
    ((examples/"decimals.jaba").read_text(),"37.5\n0.3\n5.36\n2.34\n-2"),
    ("""ټاکلے a = 0.1 جمع 0.2
وليکه(a == 0.3)
وليکه(١.٢٥ * 2.0)
وليکه(1.2 طاقت 2)
وليکه(-1.25 % 0.5)
وليکه(-0.25 د 0.0 نه کم دے)
وليکه(0.0 ** 0)""", "سم\n2.5\n1.44\n-0.25\nسم\n1.0"),
    ("""x: لړۍ[اعشاري شمېره] = []
وليکه(مجموعه(x))
وليکه(مجموعه([0.5، 0.375]))
وليکه(شمېر([1.25,1.250],1.25))
وليکه(پوره_کړه(9223372036854.775807، "نږدې"))
وليکه(-9223372036854.775808)""","0.0\n0.875\n2\n9223372036855\n-9223372036854.775808"),
    ("وليکه(1.0 / 3.0)",6),
    ("وليکه(0.000001 * 0.000001)",6),
    ("وليکه(1.0 / 0.0)",2),
    ("وليکه(9223372036854.775807 + 0.000001)",1),
    ("وليکه(0.5 ** -1)",3),
    ('وليکه(ګرد_کړه(1.25, 7, "نږدې"))',6),
    ('وليکه(پوره_کړه(1.0, "unknown"))',6),
])
cases.extend([
    ("""x = 12
y = x
وليکه(x)
وليکه(y)
b = سم
a = b
وليکه(b)
c = 'پ'
d = c
وليکه(c)
وليکه([x, x][1])
وليکه(x)""", "12\n12\nسم\nپ\n12\n12"),
])
cases.extend([
    ((examples/"loans.jaba").read_text(),"حسن\nعمر\nعمر\nحسن"),
    ("بدلېدونکی x = 1\nبدلېدونکی r = حواله(x)\nr = r + 1\nوليکه(x)", "2"),
    ("x = 1.5\ny = x\nوليکه(x)\nوليکه(y)","1.5\n1.5"),
    ('x = ["a"]\ny = نقل(x)\nوليکه(x[0])\nوليکه(y[0])', "a\na"),
    ('کار_وکړه f(x: ليک) -> ليک\n    نقل(x)\nx = "حسن"\nوليکه(f(x))\nوليکه(x)', "حسن\nحسن"),
])
cases.extend([
    ((examples/"traits.jaba").read_text(),"سلام حسن\nسلام عمر"),
    ("""کار_وکړه copy[T](x: T) -> T
    نقل(x)
کار_وکړه pair[T, U](x: T,y: U) -> T
    copy[T](x)
وليکه(pair[ليک, هو_نه]("hi",سم))
وليکه(copy[پوره شمېره](5))
وليکه(copy[لړۍ[ليک]](["a","b"])[1])""","hi\n5\nb"),
    ("""کار_وکړه wrap[T](مالک x: T) -> امکان[T]
    شته(x)
وګوره wrap[ليک]("abc")
    شته(s)
        وليکه(s)
    نشته
        وليکه("missing")""", "abc"),
    ("""کار_وکړه f[T](x:T, n: پوره شمېره) -> T
    که n == 0 نو
        واپس ورکړه نقل(x)
    f[T](x,n-1)
وليکه(f[ليک]("hi",5))""", "hi"),
])
cases.extend([
    ((examples/"collections.jaba").read_text(),"12\n15\n12\n15\nسلام عمر"),
    ("""x: لړۍ[ليک] = []
وګوره لوے(x)
    شته(s)
        وليکه(s)
    نشته
        وليکه("empty")""", "empty"),
    ("""بدلېدونکی x = ["پ", "ب"]
بدلېدونکی r = حواله(x)
ورزيات_کړه(r, "ا")
ترتيب_کړه(r)
وليکه(يوځاے_کړه(x, " "))
سرچپه_کړه(x)
وليکه(يوځاے_کړه(x, ""))""","ا ب پ\nپبا"),
    ("""a = جلا_کړه("بِې", "")
وليکه(اوږدوالے(a))
وليکه(a[0])
وليکه(بدل_کړه("a", "", "z"))
وليکه(بدل_کړه("aaaaa", "aa", "b"))""","2\nبِ\na\nbba"),
    ("""بدلېدونکی x = [1.2, -5.9, 0.0]
ترتيب_کړه(x)
وليکه(x[0])""","-5.9"),
])
roster = examples/"roster"
aggregate_start = len(cases)
cases.extend([
    ((examples/"context.jaba").read_text(), "0\n2\nمريم\n5"),
    ((examples/"patterns.jaba").read_text(), "صفر\n80\nغيرحاضر\nنشته\nمريم\n18"),
    ("""انتخاب Bit
    A
    B
انتخاب Product
    Pair(Bit, Bit)
د هر pair په [Product.Pair(Bit.B, Bit.A), Product.Pair(Bit.A, Bit.B), Product.Pair(Bit.A, Bit.A), Product.Pair(Bit.B, Bit.B)] کښې
    وګوره pair
        Pair(A(), A())
            وليکه("aa")
        Pair(Bit.A, right)
            وليکه("ab")
        Pair(left, A())
            وليکه("ba")
        Pair(B(), B())
            وليکه("bb")""", "ba\nab\naa\nbb"),
    ((examples/"closures.jaba").read_text(), "ناسم\nسم\nسم\nمريم — 90\nمريم — 100"),
    ("""کار_وکړه add(a: پوره شمېره, b: پوره شمېره, c: پوره شمېره) -> پوره شمېره
    a + b + c
x = 4
y = 8
f = کار(add, قرض(x), قرض(y))
وليکه(f(7))
g = کار(add, نقل(x), نقل(y), نقل(7))
وليکه(g())""", "19\n19"),
    ("""کار_وکړه first(xs: لړۍ[ليک], i: پوره شمېره) -> ليک
    نقل(xs[i])
xs = ["حسن"]
f = کار(first,انتقال(xs))
وليکه(f(2))""", 4),
    ((examples/"callbacks.jaba").read_text(), "80\n100\n0\n79"),
    ("""کار_وکړه greet() -> تش
    وليکه("سلام")
کار_وکړه name(x: ليک) -> ليک
    نقل(x)
کار_وکړه run[T](action: کار(T) -> T، item: T) -> T
    action(item)
f: کار() -> تش = greet
f()
items = [name, name]
g = نقل(items[0])
وليکه(run[ليک](g, "حسن"))
وليکه(g("مريم"))""", "سلام\nحسن\nمريم"),
    ("""کار_وکړه ratio(x: پوره شمېره) -> پوره شمېره
    12 / x
f = ratio
وليکه(f(0))""", 2),
    ((examples/"containers.jaba").read_text(), "حسن\n38\nعلي\n15"),
    ("""جوړ_کړه Box[T]
    ښکاره item: T
جوړ_کړه Pair[K,V]
    ښکاره key: K
    ښکاره value: Box[V]
x = Pair[ليک,لړۍ[ليک]]("a",Box[لړۍ[ليک]]([]))
بدلېدونکی items = نقل(x.value.item)
ورزيات_کړه(items, "b")
وليکه(items[0])
وليکه(اوږدوالے(x.value.item))
y = Box[Box[ليک]](Box[ليک]("حسن"))
وليکه(y.item.item)""", "b\n0\nحسن"),
    ((examples/"tuples.jaba").read_text(), "راپور\nحسن\n18\nسم\nحسن\n38"),
    ("""before: (ليک, لړۍ[ليک]) = ("مريم", [])
(name, values) برابر کړه نقل(before)
وليکه(before[0])
وليکه(name)
وليکه(اوږدوالے(values))
pair = (("a", "b"), (2 + 3))
(first, second) = نقل(pair[0])
وليکه(second)
وليکه(pair[1])""", "مريم\nمريم\n0\nb\n5"),
    ('(x,y) = ("حسن",[1])\nوليکه(y[1])', 4),
    ((examples/"matrix.jaba").read_text(), "50\n30\n0\n16\n18"),
    ("""جوړ_کړه Student
    ښکاره name: ليک
rows = [[], [Student("مريم")]]
وليکه(اوږدوالے(rows[0]))
وليکه(rows[1][0].name)
deep = [[[[7]]]]
وليکه(deep[0][0][0][0])""", "0\nمريم\n7"),
    ('rows: لړۍ[لړۍ[ليک]] = [[]]\nوليکه(rows[0][0])', 4),
    ((roster/"src/main.jaba").read_text(), (roster/"expected.txt").read_text().rstrip("\n")),
    ("""انتخاب Status
    Present(ليک)
    Away
جوړ_کړه Student
    ښکاره id: پوره شمېره
    ښکاره status: Status
کار_وکړه first[T](xs: لړۍ[T]) -> T
    نقل(xs[0])
بدلېدونکی xs = [Student(1, Status.Present("مريم")), Student(2, Status.Away)]
old = نقل(xs)
سرچپه_کړه(xs)
وليکه(xs[0].id)
وليکه(first[Student](old).id)
arr = [Status.Away, Status.Present("حسن")]
وګوره arr[1]
    Present(name)
        وليکه(name)
    Away
        وليکه(0)
""", "2\n1\nحسن"),
    ('جوړ_کړه Box\n    ښکاره text: ليک\nxs = [Box("حسن")]\nوليکه(xs[1].text)', 4),
])
pairs = json.loads(Path(__file__).with_name("ownership.json").read_text())
cases.extend((pair["valid"], pair["output"]) for pair in pairs)
if sys.argv[1] == "--practice-cases":
    print(json.dumps(cases, ensure_ascii=False))
    sys.exit(0)

memory_checks = 0
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder)/"د ژبې مثال.jaba"
    exe = path.with_suffix(".exe" if os.name=="nt" else "")
    for pair in pairs:
        path.write_bytes(pair["invalid"].encode("utf-8"))
        bad = sp.run([cli,"wagora",path,"--diagnostics=machine"],capture_output=True,text=True,timeout=15)
        assert bad.returncode==1 and json.loads(bad.stderr.splitlines()[0])["code"]==pair["code"],(pair["name"],bad)
    print(len(pairs),"paired ownership rejections passed",flush=True)
    for i,(src,want) in enumerate(cases):
        path.write_bytes(src.encode("utf-8"))
        for flags in ([],["--release"]):
            p = sp.run([cli,"jor","kra",path,*flags],capture_output=True,text=True,timeout=30)
            assert p.returncode==0, (i,src,p.stderr)
            run = sp.run([exe],stdin=sp.DEVNULL,env={'PATH':'', **{k:v for k,v in os.environ.items() if k.lower()=='systemroot'}},capture_output=True,text=True,timeout=5)
            if isinstance(want,int):
                assert run.returncode==3 and f"J500{want}" in run.stderr,(i,run)
            else:
                assert (run.returncode,run.stdout,run.stderr)==(0,want+"\n",""),(i,src,run)
            if "--memory" in sys.argv and (i >= aggregate_start or i in (0,1,2,4,6,8,34,35,36,37,42,43,44,45,46,58,61,62,63,64,65,66,67,68,69,70,71)):
                vg = sp.run(["valgrind", "--quiet", "--leak-check=full",
                             "--errors-for-leak-kinds=definite,indirect,possible",
                             "--error-exitcode=99", exe], stdin=sp.DEVNULL, capture_output=True, timeout=40)
                assert (vg.returncode, vg.stdout) == (run.returncode, run.stdout.encode()), vg
                memory_checks += 1
            if i == 0 and sys.platform == "linux":
                with open("/dev/full", "wb", buffering=0) as full:
                    fault = sp.run([exe], stdout=full, stderr=sp.PIPE,timeout=10)
                    assert fault.returncode == 3 and b"J5005" in fault.stderr
        print("PASS",i+1,flush=True)
print(memory_checks,"memory checks passed")
print(len(cases)*2,"native executions passed")
