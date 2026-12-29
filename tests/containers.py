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
    file.write_text("\n".join(program[:6])+"\nوليکه(لړۍ.واړوه(xs,even)[0])")
    failure=sp.run([cli,"wagora"],cwd=path,capture_output=True,text=True)
    assert failure.returncode==1 and "J2036" in failure.stderr,failure
    file.write_text("\n".join(program[:6])+"\nوليکه(لړۍ.واړوه([0],reciprocal)[0])")
    failure=sp.run([cli,"wachalawa"],cwd=path,capture_output=True,text=True)
    assert failure.returncode==3 and "J5002" in failure.stderr,failure
print(2*len(expected),"collection results, two rejected calls or faults and two memory checks passed")
