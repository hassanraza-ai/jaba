"""Check native standard modules, imported signatures and error boundaries."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli=Path(sys.argv[1]).resolve()
source=["راوړه "+mod for mod in ["UTF8","ليک","حساب","احصايه","وخت","تصادفي"]]
want=[]
def plain(expr,output):
    source.append(f"وليکه({expr})")
    want.append(output)
def checked(expr,output="failure",show="x"):
    source.append(f'''وګوره {expr}
    کامياب(x)
        وليکه({show})
    غلطي(e)
        وليکه("failure")''')
    want.append(output)
def captures(pattern,output):
    source.append(f'''وګوره ليک.بڼه("abc123", "{pattern}")
    کامياب(groups)
        وګوره groups
            شته(values)
                وليکه(يوځاے_کړه(values, "-"))
            نشته
                وليکه("absent")
    غلطي(e)
        وليکه("invalid")''')
    want.append(output)

source.append('s: ليک = "بِې"')
plain("UTF8.حرفونه(s)","3")
plain("اوږدوالے(UTF8.بايټونه(s))","6")
plain("UTF8.سم_دے([216])","ناسم")
checked("UTF8.وليکه([216])")
checked("UTF8.وليکه(UTF8.بايټونه(s))","بِې")
checked("ليک.برخه_واخله(s,0,1)","بِ")
checked("ليک.برخه_واخله(s,0,3)")
plain("UTF8.اوږدوالے(s)", "6")
checked("UTF8.برخه_واخله(s,0,4)", "بِ")
checked("UTF8.برخه_واخله(s,1,1)")
checked("UTF8.برخه_واخله(s,0,3)")
checked("ليک.د_حرفونو_برخه(s,1,2)", "ِ")
checked('ليک.برخه_واخله("👩‍💻بِ",0,1)', "👩‍💻")
checked('ليک.د_حرفونو_برخه("👩‍💻",1,2)', "\u200d")
checked('ليک.برخه_واخله("ک‌ت",0,1)', "ک\u200c")
for name,size in [("UTF8.برخه_واخله",6),("ليک.د_حرفونو_برخه",3),("ليک.برخه_واخله",2)]:
    checked(f'{name}("",0,0)',"")
    checked(f"{name}(s,{size},{size})","")
    for first,last in [(-1,0),(1,0),(0,size+1),(4294967296,4294967296),(0,9223372036854775807)]:
        checked(f"{name}(s,{first},{last})")
plain('ليک.پيل("کور","ک")',"سم")
plain('ليک.پای("کور","ر")',"سم")
plain('ليک.يو_شان("é")',"é")
plain('ليک.پرتله("ی","ي") == 0',"ناسم")
plain('ليک.لوری("class.txt")',"\u2068class.txt\u2069")
captures("([a-z]+)([0-9]+)","abc123-abc-123")
captures("z","absent")
captures("(","invalid")
checked('ليک.اعشاري_ولوله("-۱۲.۳")',"-12.3")
checked('ليک.اعشاري_ولوله("۱۲.3")')
checked('ليک.اعشاري_ولوله("1.0000001")')
checked('حساب.لويه_جمع("99999999999999999999","1")',"100000000000000000000")
checked('حساب.لوے_ضرب("-۱۰۰","10")',"-1000")
checked("حساب.مطلق(-9)","9")
checked("حساب.جذر(2.0)","1.414214")
checked("حساب.جذر(-1.0)")
checked("حساب.لوګ(0.0)")
plain("حساب.پای()","3.141593")
plain("حساب.کوساين(0.0)","1.0")
plain("حساب.ساين(0.0)","0.0")
checked("احصايه.اوسط([12,15,12])","13.0")
checked("احصايه.اوسط([])")
checked("احصايه.منځ([1,6,8,2])","4.0")
checked("احصايه.سلنه([10,20],25)","12.5")
checked("احصايه.سلنه([1],101)")
checked("احصايه.توپير([3])","0.0")
checked("احصايه.توپير([1,2,3])","0.666667")
checked("احصايه.روانه_مجموعه([1,2,3])","6","x[2]")
checked("احصايه.روانه_مجموعه([9223372036854775807,1])",show="x[0]")
plain("احصايه.تکرار([12,15,12])[1]","2")
plain("تصادفي.ګډ_کړه([1,2,3], 7)[1] == تصادفي.ګډ_کړه([1,2,3], 7)[1]","سم")
checked("تصادفي.شمېره(0,10)","5")
checked("تصادفي.شمېره(0,0)")
checked("تصادفي.نمونه([1,2],7,3)",show="اوږدوالے(x)")
checked("تصادفي.نمونه([1,2],7,2)","2","اوږدوالے(x)")
plain('ليک.شمېرې("بِې 9٠1۲ ۲۰۲۴")',"بِې 9012 2024")
plain('ليک.پښتو_شمېرې(ليک.شمېرې("1۳٦"))',"۱۳۶")
plain('ليک.شمېرې("")',"")
checked('وخت.نېټه("2023-02-29")')
for day, delta, expected in [
    ("1999-12-31",1,"۲۰۰۰-۰۱-۰۱"), ("2000-02-28",1,"۲۰۰۰-۰۲-۲۹"),
    ("1900-02-28",1,"۱۹۰۰-۰۳-۰۱"), ("۲۰۲۴-03-٠١",-1,"۲۰۲۴-۰۲-۲۹"),
    ("0001-01-01",0,"۰۰۰۱-۰۱-۰۱"), ("9999-12-31",0,"۹۹۹۹-۱۲-۳۱")
]:
    checked(f'وخت.ورزيات_کړه("{day}",{delta})',expected)
for day, delta in [
    ("1900-02-29",1), ("0000-12-31",1), ("9999-12-31",1), ("0001-01-01",-1),
    ("202۴-02-28",1), ("2024-2-28",1), ("2024-01-01",9223372036854775807),
    ("2024-01-01",-9223372036854775808)
]:
    checked(f'وخت.ورزيات_کړه("{day}",{delta})')
checked('وخت.سيمه(-1,"UTC")',"1969-12-31T23:59:59+00:00")
checked('وخت.سيمه(1710053999,"America/New_York")',"2024-03-10T01:59:59-05:00")
checked('وخت.سيمه(1710054000,"America/New_York")',"2024-03-10T03:00:00-04:00")
checked('وخت.سيمه(0,"Unknown/Zone")')
checked('وخت.سيمه(9223372036854775807,"UTC")')
checked('وخت.موده(-1,9223372036854775807)')
checked('وخت.سيمه(0,"Asia/Karachi")',"1970-01-01T05:00:00+05:00")
checked('وخت.ثانيې("1970-01-01T05:00:00+05:00")',"0")
checked("وخت.موده(1,65)","64")
if cli.name == "--matrix":
    print("\n".join(source))
    sys.exit(0)
plain("وخت.اوس() > 0","سم")
source.append("start = وخت.تېر_وخت()")
plain("وخت.تېر_وخت() >= start","سم")

with tempfile.TemporaryDirectory() as tmp:
    project=Path(tmp)/"specs"
    sp.run([cli,"naway","specs"],cwd=tmp,check=True,stdout=sp.DEVNULL)
    main=project/"src/main.jaba"
    main.write_text("\n".join(source))
    for flags in ([],["--release"]):
        output=sp.check_output([cli,"wachalawa",*flags],cwd=project,text=True,timeout=60)
        for i,(actual,expected) in enumerate(zip(output.splitlines(),want,strict=True)):
            assert actual==expected,(i,actual,expected)
    main.write_text("راوړه احصايه\nاحصايه.اوسط([1])")
    r=sp.run([cli,"wagora"],cwd=project,capture_output=True,text=True)
    assert r.returncode==1 and "J2034" in r.stderr,r
    main.write_text("راوړه حساب\nوليکه(حساب.ساين(1))")
    r=sp.run([cli,"wagora"],cwd=project,capture_output=True,text=True)
    assert r.returncode==1 and "حساب.ساين" in r.stderr,r
assert "احصايه.اوسط" in sp.check_output([cli,"kitabtoon","awsat"],text=True)
assert sp.check_output([cli,"wachalawa"],cwd="examples/stats",text=True)=="اوسط ۱۳.۰\n۲۰۲۴-۰۲-۲۹\n"
calendar=Path("examples/calendar")
for flags in ([],["--release"]):
    assert sp.check_output([cli,"wachalawa","--offline",*flags],cwd=calendar,text=True)==(calendar/"expected.txt").read_text()
units=Path("examples/text-units")
for flags in ([],["--release"]):
    assert sp.check_output([cli,"wachalawa",*flags],cwd=units,text=True)==(units/"expected.txt").read_text()
print(2*len(want),"standard results, two diagnostics, catalog and three samples passed")
