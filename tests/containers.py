"""Native collection contracts and synchronous function arguments."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli=Path(sys.argv[1]).resolve()
program=["راوړه "+name for name in ("قاموس","ټولګه","لړۍ","کتار","UTF8")]
program.append("""کار_وکړه double(x: پوره شمېره) -> پوره شمېره
    x * 2
کار_وکړه even(x: پوره شمېره) -> هو_نه
    x % 2 == 0
کار_وکړه add(x: پوره شمېره, y: پوره شمېره) -> پوره شمېره
    x + y
کار_وکړه by_key(x: پوره شمېره, y: پوره شمېره) -> هو_نه
    x / 10 < y / 10
کار_وکړه reciprocal(x: پوره شمېره) -> پوره شمېره
    12 / x
d: قاموس = قاموس.نوے()
m = قاموس.وساته(d,"عمر",0)
u = قاموس.وساته(m,"عمر",8)
xs: لړۍ[پوره شمېره] = [1,2,3,4]""")
expected=[]
def plain(expr,want):
    program.append("وليکه("+expr+")")
    expected.append(str(want))
def branch(expr,want,show="v",option=False):
    a,b=("شته","نشته") if option else ("کامياب","غلطي(e)")
    program.append(f'''وګوره {expr}
    {a}(v)
        وليکه({show})
    {b}
        وليکه("none")''')
    expected.append(str(want))
for key,out in [('d','none'),('m',0),('u',8),('قاموس.لرې_کړه(u,"عمر")','none')]:
    branch('قاموس.راواخله('+key+',"عمر")',out,option=True)
plain("قاموس.کيلۍ(m)[0]","عمر")
program.append("""alias: قاموس[ليک، پوره شمېره] = نقل(m)
snapshots: لړۍ[قاموس] = [نقل(alias), نقل(u)]
names: قاموس[ليک، ليک] = قاموس.وساته(قاموس.نوے(), "مريم", "")
more = قاموس.وساته(names, "حسن", "زده کوونکے")
chars: قاموس[حرف، هو_نه] = قاموس.نوے()
flags = قاموس.وساته(chars, 'پ', غلط)
decimals: قاموس[اعشاري شمېره، حرف] = قاموس.نوے()
letters = قاموس.وساته(decimals, 1.50, 'ب')
states: قاموس[هو_نه، (ليک، لړۍ[ليک])] = قاموس.نوے()
items = قاموس.وساته(states, سم, ("علي", []))
بدلېدونکی copy = نقل(more)
د هر name په قاموس.کيلۍ(copy) کښې
    copy = قاموس.لرې_کړه(copy,name)""")
plain("اوږدوالے(قاموس.کيلۍ(copy))",0)
plain("قاموس.کيلۍ(more)[0]","حسن")
plain("قاموس.کيلۍ(more)[1]","مريم")
branch('قاموس.راواخله(more,"مريم")',"",option=True)
branch('قاموس.راواخله(alias,"عمر")',0,option=True)
branch('قاموس.راواخله(snapshots[1],"عمر")',8,option=True)
branch("قاموس.راواخله(flags,'پ')","ناسم",option=True)
branch("قاموس.راواخله(letters,1.5)","ب",option=True)
branch("قاموس.راواخله(items,سم)","علي","v[0]",option=True)
branch("قاموس.راواخله(items,غلط)","none","v[0]",option=True)
program.append("""empty: ټولګه[ليک] = ټولګه.نوے()
one = ټولګه.ورزيات_کړه(empty,"مريم")
two = ټولګه.ورزيات_کړه(one,"حسن")
same = ټولګه.ورزيات_کړه(two,"حسن")
other = ټولګه.ورزيات_کړه(one,"علي")
بدلېدونکی current = نقل(same)
د هر name په ټولګه.ارزښتونه(current) کښې
    current = ټولګه.لرې_کړه(current,name)""")
plain("اوږدوالے(ټولګه.ارزښتونه(empty))",0)
plain("اوږدوالے(ټولګه.ارزښتونه(same))",2)
plain("اوږدوالے(ټولګه.ارزښتونه(current))",0)
plain('ټولګه.شته(two,"حسن")',"سم")
plain('ټولګه.شته(one,"حسن")',"ناسم")
plain('ټولګه.ارزښتونه(ټولګه.لرې_کړه(one,"حسن"))[0]',"مريم")
plain('يوځاے_کړه(ټولګه.ارزښتونه(ټولګه.ګډ(two,other)),",")',"حسن,علي,مريم")
plain("ټولګه.ارزښتونه(ټولګه.شريک(two,other))[0]","مريم")
plain("ټولګه.ارزښتونه(ټولګه.فرق(two,other))[0]","حسن")
plain("ټولګه.شته(xs,1)","سم")
plain("اوږدوالے(ټولګه.ګډ([1,1,2],[2,3]))",3)
plain("ټولګه.شريک([1,2],[2,2])[0]",2)
plain("ټولګه.فرق([1,2],[2,2])[0]",1)
branch("کتار.ورزيات_کړه(xs,5,4)","none","v[0]")
branch("کتار.ورزيات_کړه(xs,5,5)",5,"v[4]")
branch("کتار.اول(xs)",1,option=True)
branch("کتار.اخر(xs)",4,option=True)
branch("کتار.اول_لرې_کړه(xs)",2,"v[0]",True)
branch("کتار.اخر_لرې_کړه([])","none","v[0]",True)
branch("کتار.لومړيتوب([1,4,2])",2,"v[1]",True)
branch("لړۍ.برخه_واخله(xs,1,3)",5,"مجموعه(v)")
branch("لړۍ.برخه_واخله(xs,1,5)","none","مجموعه(v)")
branch("لړۍ.ځاے(xs,20)",4,"اوږدوالے(v)")
branch("لړۍ.کېږده(xs,1,7)",7,"v[1]")
branch("لړۍ.لرې_کړه(xs,2)",4,"v[2]")
plain("لړۍ.شمېرې(xs)[4]",2)
plain("لړۍ.جوړې(xs,[11,12])[3]",12)
plain("لړۍ.نښلوه(xs,xs)[4]",1)
plain("لړۍ.ډلې([2,2,3,1,1])[1]",2)
branch("لړۍ.واخله(xs,100)",4,"اوږدوالے(v)")
program.append("""کار_وکړه minimum(cut: پوره شمېره, x: پوره شمېره) -> هو_نه
    x >= cut
کار_وکړه bump(xs: لړۍ[پوره شمېره], x: پوره شمېره) -> پوره شمېره
    x + xs[0]
کار_وکړه sum_with(xs: لړۍ[پوره شمېره], x: پوره شمېره, y: پوره شمېره) -> پوره شمېره
    x + y + xs[0]
threshold = 3
higher = کار(minimum,قرض(threshold))
steps = [2]
raise_by = کار(bump,نقل(steps))
plus = کار(sum_with,انتقال(steps))
twice = double
accept = even
combine = add
before = by_key""")
plain("مجموعه(لړۍ.چاڼ(xs,higher))",7)
plain("لړۍ.واړوه(xs,raise_by)[3]",6)
plain("لړۍ.راټول_کړه(xs,0,plus)",18)
plain("لړۍ.واړوه(xs,twice)[3]",8)
plain("مجموعه(لړۍ.چاڼ(xs,accept))",6)
plain("لړۍ.راټول_کړه(xs,100,combine)",110)
plain("لړۍ.په_ترتيب([23,11,21,10],before)[2]",23)
plain("لړۍ.واړوه(xs,double)[3]",8)
branch("لړۍ.لږ_واړوه([1,2,3,0],3,reciprocal)",4,"v[2]")
plain("مجموعه(لړۍ.چاڼ(xs,even))",6)
plain("لړۍ.ووېشه(xs,even)[1]",4)
plain("لړۍ.راټول_کړه(xs,100,add)",110)
plain("لړۍ.په_ترتيب([23,11,21,10],by_key)[2]",23)
branch("UTF8.دوه_برخې([216],[168])","ب")
branch("UTF8.زېرمه([1,2,3],2,20)",1,"اوږدوالے(v)")
branch("UTF8.زېرمه([300],0,1)","none","اوږدوالے(v)")
for xs,want in [("[1,2,2,3]",1),("[3,2]","err"),("[]","missing")]:
    program.append(f'''وګوره لړۍ.نيم_لټون({xs},2)
    کامياب(found)
        وګوره found
            شته(i)
                وليکه(i)
            نشته
                وليکه("missing")
    غلطي(e)
        وليکه("err")''')
    expected.append(str(want))
if cli.name == "--matrix":
    print("\n".join(program))
    sys.exit(0)
for module, signature in [("ټولګه","ټولګه[T]"),("قاموس","قاموس[K، V]")]:
    assert signature in sp.check_output([cli,"kitabtoon",module],text=True)
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/"lists"
    sp.run([cli,"naway","lists"],cwd=tmp,check=True,stdout=sp.DEVNULL)
    file=path/"src/main.jaba"
    file.write_text("\n".join(program))
    exe=path/"out"
    for flags in ([],["--release"]):
        sp.run([cli,"jor","kra","-o",exe,*flags],cwd=path,check=True,timeout=40)
        result=sp.check_output([exe],text=True).splitlines()
        for i,(x,y) in enumerate(zip(result,expected,strict=True)):
            assert x==y,(i,x,y)
        sp.run(["valgrind","--quiet","--leak-check=full","--error-exitcode=99",exe],check=True,stdout=sp.DEVNULL,timeout=40)
    lookup=Path(__file__).resolve().parents[1]/"examples/lookup"
    file.write_text((lookup/"src/main.jaba").read_text())
    for flags in ([],["--release"]):
        sp.run([cli,"jor","kra","-o",exe,*flags],cwd=path,check=True,timeout=40)
        result=sp.check_output(["valgrind","--quiet","--leak-check=full","--error-exitcode=99",exe],text=True,timeout=40)
        assert result==(lookup/"expected.txt").read_text(),result
    typed="d: قاموس[پوره شمېره، ليک] = قاموس.نوے()\n"
    sets="s: ټولګه[ليک] = ټولګه.نوے()\n"
    invalid=[
        ("s = ټولګه.نوے()","J2006"),
        ("s: ټولګه[ليک,ليک] = ټولګه.نوے()","J2045"),
        ("s: ټولګه[لړۍ[ليک]] = ټولګه.نوے()","J2050"),
        (sets+"v = ټولګه.ورزيات_کړه(s,1)","J2003"),
        (sets+"v = ټولګه.ګډ(s,[1])","J2003"),
        (sets+"د هر k په ټولګه.ارزښتونه(s) کښې\n    s = ټولګه.لرې_کړه(s,k)","J2009"),
        ("d: قاموس[ليک] = قاموس.نوے()","J2045"),
        ("d: قاموس[لړۍ[ليک],ليک] = قاموس.نوے()","J2050"),
        ("d: قاموس[ليک,تالا] = قاموس.نوے()","J2051"),
        ("جوړ_کړه Loop\n    d: قاموس[ليک، Loop]","J4011"),
        (typed+'m = قاموس.وساته(d,"text","a")',"J2003"),
        (typed+"m = قاموس.وساته(d,1,3)","J2003"),
        (typed+'m = قاموس.راواخله(d,"a")',"J2003"),
        (typed+'m = قاموس.لرې_کړه(d,"a")',"J2003"),
        (typed+"m: قاموس = d","J2003"),
        (typed+"د هر k په قاموس.کيلۍ(d) کښې\n    d = قاموس.لرې_کړه(d,k)","J2009"),
    ]
    for source,code in invalid:
        file.write_text("راوړه قاموس\nراوړه ټولګه\n"+source)
        failure=sp.run([cli,"wagora"],cwd=path,capture_output=True,text=True)
        assert failure.returncode==1 and code in failure.stderr,(source,failure)
    file.write_text("\n".join(program[:6])+"\nوليکه(لړۍ.واړوه(xs,even)[0])")
    failure=sp.run([cli,"wagora"],cwd=path,capture_output=True,text=True)
    assert failure.returncode==1 and "J2036" in failure.stderr,failure
    file.write_text("\n".join(program[:6])+"\npred = even\nوليکه(لړۍ.واړوه(xs,pred)[0])")
    failure=sp.run([cli,"wagora"],cwd=path,capture_output=True,text=True)
    assert failure.returncode==1 and "J2036" in failure.stderr,failure
    file.write_text("\n".join(program[:6])+"\ninv = reciprocal\nوليکه(لړۍ.واړوه([0],inv)[0])")
    failure=sp.run([cli,"wachalawa"],cwd=path,capture_output=True,text=True)
    assert failure.returncode==3 and "J5002" in failure.stderr,failure
    file.write_text("""راوړه لړۍ
کار_وکړه divide(xs: لړۍ[پوره شمېره], n: پوره شمېره) -> پوره شمېره
    xs[0] / n
values = [12]
callback = کار(divide,انتقال(values))
وليکه(لړۍ.واړوه([3,0,4],callback)[0])""")
    for flags in ([],["--release"]):
        sp.run([cli,"jor","kra","-o",exe,*flags],cwd=path,check=True,timeout=40)
        failure=sp.run(["valgrind","--quiet","--leak-check=full","--errors-for-leak-kinds=definite,indirect,possible","--error-exitcode=99",exe],capture_output=True,text=True,timeout=40)
        assert failure.returncode==3 and "J5002" in failure.stderr and failure.stdout=="",failure
print(2*len(expected),"collection results, two lookup sessions,",len(invalid)+5,"rejections or faults and six memory checks passed")
