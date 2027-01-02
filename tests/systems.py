"""Exercise actual file paths, exit cleanup, pipelines and timeout behavior."""
from catalog_cases import Cases, cli
import subprocess as sp

for mode in ([], ["--release"]):
    t = Cases("فايل لار نظام TOML اختيارونه ليک")
    large = t.root / "large"
    offset = 17 * 1024 * 1024
    with large.open("wb") as stream:
        stream.seek(offset)
        stream.write("1۲🙂۳".encode())
    (t.root / "bad").write_bytes(b"abc\xf0")
    t.add(f'فايل.برخه_واخله("large",{offset},4)', "1۲")
    t.add(f'فايل.برخه_واخله("large",{offset+3},4)', "🙂")
    t.add(f'فايل.برخه_واخله("large",{offset+7},4)', "۳")
    t.add(f'فايل.برخه_واخله("large",{offset+9},4)', "0", 'اوږدوالے(x)')
    for start, limit in [(offset+2,4), (offset+10,4), (-1,4), (0,3), (0,1048577)]:
        t.add(f'فايل.برخه_واخله("large",{start},{limit})', "سم", fail='ليک.پيل(e,"«large»")')
    t.add('فايل.برخه_واخله("bad",0,4)', "سم", fail='ليک.پيل(e,"«bad»")')
    saved = t.root / "نمرې.txt"
    link = t.root / "link"
    link.symlink_to(saved)
    t.add('فايل.بدل_کړه("نمرې.txt","پښتو ۰1")', len("پښتو ۰1".encode()))
    t.add('فايل.ولوله("نمرې.txt")', "پښتو ۰1")
    t.add('فايل.بدل_کړه("نمرې.txt","۸0")', 3)
    t.add('فايل.بدل_کړه("link","changed")', "سم", fail='ليک.پيل(e,"«link»")')
    t.add('فايل.ولوله("نمرې.txt")', "۸0")
    t.add('فايل.بدل_کړه("absent/scores","x")', "سم", fail='ليک.پيل(e,"«absent/scores»")')
    t.add('فايل.پوښۍ("")', '«» — د پوښۍ نوم وليکه')
    t.add('فايل.پوښۍ(".")', "سم")
    t.add('فايل.پوښۍ("زما ټولګی")', "سم")
    t.plain('لار.يوځاے_کړه("زما ټولګی","ټول.txt")', "زما ټولګی/ټول.txt")
    t.plain('لار.برخې("زما ټولګی/ټول.txt")[0]', "زما ټولګی")
    t.plain('لار.برخې("زما ټولګی/ټول.txt")[1]', "ټول.txt")
    t.plain('لار.سمه_کړه("زما ټولګی/./a/../ټول.txt")', "زما ټولګی/ټول.txt")
    t.plain('لار.سمه_کړه("../../b/../a")', "../../a")
    t.plain('لار.وروستاړی("زما ټولګی/ټول.txt")', "txt")
    t.add('لار.ورزيات_کړه("زما ټولګی","۸0.txt")', "زما ټولګی/۸0.txt")
    for leaf in ["", ".", "..", "../b", "/a", "file.", "x ", "C:drive", "a/b", r"a\\b"]:
        t.add(f'لار.ورزيات_کړه("a","{leaf}")', "د فايل يو نوم ورکړه")
    t.add('لار.پروژه("src")', t.root)
    t.add('فايل.وليکه("زما ټولګی/ټول.txt","پښتو")', 8)
    t.add('فايل.ورزيات_کړه("زما ټولګی/ټول.txt","!")', 1)
    t.add('فايل.اندازه("زما ټولګی/ټول.txt")', 9)
    t.add('فايل.ولوله("زما ټولګی/ټول.txt")', 'پښتو!')
    t.add('فايل.فهرست("زما ټولګی")', "ټول.txt", "x[0]")
    t.add('فايل.بدلون("زما ټولګی/ټول.txt",10)', "ناسم")
    t.add('فايل.ولوله("ورک.txt")', "سم", fail='ليک.پيل(e,"«ورک.txt»")')
    t.add('فايل.لنډمهاله("زما ټولګی")', "سم", 'اوږدوالے(x) > 0')
    t.add('نظام.چلوه("/bin/cat",["زما ټولګی/ټول.txt"],"",1000)', "0|پښتو!|", 'يوځاے_کړه(x,"|")')
    t.add('نظام.چلوه("cat",[],"پښتو",1000)', "پښتو", "x[1]")
    t.add('نظام.چلوه("python3",["-c","import sys;sys.stderr.write(sys.argv[1]);sys.exit(7)","a b"],"",3000)', "7||a b", 'يوځاے_کړه(x,"|")')
    t.add('نظام.چلوه("sleep",["5"],"",30)', "سم", "x[0]", 'ليک.پای(e,"مهلت ختم شو")')
    t.add('نظام.چلوه("python3",["-c","import os;os.kill(os.getpid(),15)"],"",3000)', "سم", 'ليک.پيل(x[0],"signal: 15")')
    t.add("نظام.ارزښتونه()", "--input|زما ټولګی/ټول.txt", 'يوځاے_کړه(x,"|")')
    t.plain("نظام.نوم()", "linux-x86_64")
    t.add('نظام.خبرتيا("پام")', "سم")
    t.add('TOML.قيمت("[package]\\nversion = 1","package.version")', "1")
    t.add('TOML.قيمت("a = 1\\nb = ]","b")', "سم", fail='ليک.پيل(e,"TOML parse error at line 2")')
    t.add('TOML.قيمت("a=1","b")', "«b» نشته")
    t.add('اختيارونه.ولوله(["check","--file","a b","--debug","--","-x"],["--debug","--file="])',
          "check|--file=a b|--debug|-x", 'يوځاے_کړه(x,"|")')
    t.add('اختيارونه.ولوله(["--debg"],["--file=","--debug"])', "ناسم اختيار «--debg» — --debug وکاروه", "x[0]")
    t.plain('اختيارونه.مرسته("app",["--debug"])',"app — اختيارونه --debug")
    t.add('فايل.لرې_کړه("زما ټولګی/ټول.txt")', "سم")
    t.add('نظام.وتل(256)', 'قيمت د حد نه بهر دے')
    for expr, expected in [('نظام.چاپېريال("DEMO")', "حسن"), ('نظام.پوښتنه(">")', '>'), ('نظام.پوښتنه(">")', '>EOF')]:
        t.program.append(f'''وګوره {expr}
    کامياب(v)
        وګوره v
            شته(x)
                وليکه(x)
            نشته
                وليکه("EOF")
    غلطي(e)
        وليکه(e)''')
        t.expected.append(expected)
    t.add("نظام.وتل(23)", "never")
    t.expected.pop()
    t.build(*mode)
    out = t.run("./app", "--input", "زما ټولګی/ټول.txt", code=23, stdin="\n", stderr="پام\n", env={"DEMO":"حسن"})
    t.check(out)
    assert saved.read_text() == "۸0" and link.is_symlink()
    assert len(list((t.root / "زما ټولګی").iterdir())) == 1
    print(len(t.expected), "system checks passed", mode, flush=True)
    t.close()

t = Cases("نظام فايل")
t.add('نظام.ارزښتونه()', 'a b|--release', 'يوځاے_کړه(x,"|")')
t.entry.write_text("\n".join(t.program))
t.check(t.run(cli, "wachalawa", "--", "a b", "--release"))
t.program = ["راوړه فايل", 'وليکه("ready")']
t.add('فايل.بدلون("watch",3000)', 'سم')
t.build()
watch = t.root / "watch"
watch.write_text("start")
with sp.Popen(["./app"],cwd=t.root,stdout=sp.PIPE,text=True) as p:
    assert p.stdout.readline() == "ready\n"
    for i in range(50):
        watch.write_text("write" * (i+1))
        try:
            p.wait(timeout=0.03)
            break
        except sp.TimeoutExpired:
            pass
    assert p.communicate(timeout=5)[0] == "سم\n" and p.returncode == 0
t.close()
print("Live watch and command forwarding passed")
