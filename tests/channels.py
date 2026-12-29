"""Bounded channels, cooperative cancellation and release of a live UDP socket."""
from catalog_cases import Cases,cli
from interop import memory
from pathlib import Path
import select
import socket
import subprocess as sp

example=Path(__file__).resolve().parents[1]/"examples/channels.jaba"
prefix=example.read_text().split("کار_وکړه جمع_کړه")[0]
for flags in ([],["--release"]):
    t=Cases("")
    t.program.append(prefix+'''
کار_وکړه لوستل(q: چينل) -> پوره شمېره
    وګوره واخله(q,5000)
        کامياب(v)
            واپس ورکړه v
        غلطي(e)
            واپس ورکړه 0

q = چينل(1)
''')
    t.add("ولېږه(q,13,0)","سم")
    t.add("ولېږه(q,14,5)","مهلت ختم شو")
    t.program += ["a = بې_انتظاره(لېږل(q,42))","تم_شه(10)"]
    t.add("واخله(q,1000)",13)
    t.add("انتظار(a)",42)
    t.plain("بند_کړه(q)","سم")
    t.plain("بند_کړه(q)","ناسم")
    t.add("واخله(q,0)",42)
    t.add("واخله(q,0)","چينل بند دے")
    t.add("ولېږه(q,1,0)","چينل بند دے")
    t.program += ["stream = چينل(1)","b = بې_انتظاره(لوستل(stream))","c = بې_انتظاره(لېږل(stream,123))"]
    t.add("انتظار(b)",123)
    t.add("انتظار(c)",123)
    t.program += ["d = بې_انتظاره(لوستل(stream))","تم_شه(10)"]
    t.plain("لغوه_کړه(d)","سم")
    t.add("انتظار(d)","کار لغوه شو")
    t.add("ولېږه(stream,5,1)","سم")
    t.program += ["f = بې_انتظاره(لېږل(stream,8))","تم_شه(10)"]
    t.plain("لغوه_کړه(f)","سم")
    t.add("انتظار(f)","کار لغوه شو")
    t.add("واخله(stream,0)",5)
    t.add("واخله(stream,0)","مهلت ختم شو")
    t.build(*flags)
    for n in ("1","4"):
        t.check(t.run("./app",env={"JABA_WORKERS":n}))
    t.check(t.run(*memory, "--fair-sched=yes", "./app",timeout=60,env={"JABA_WORKERS":"1"}))
    assert t.run(cli,"wachalawa",example,*flags)=="27\n"
    print(len(t.expected),"channel results in three runs, plus example",flags,flush=True)
    t.close()

with socket.socket(type=socket.SOCK_DGRAM) as peer:
    peer.bind(("127.0.0.1",0))
    peer.settimeout(5)
    t=Cases("شبکه")
    t.program.append(f'''کار_وکړه probe() -> پوره شمېره
    وګوره شبکه.UDP("127.0.0.1:{peer.getsockname()[1]}","سلام",30000,32)
        کامياب(v)
            واپس ورکړه 1
        غلطي(e)
            واپس ورکړه 2

child = بې_انتظاره(probe())
وګوره ولوله()
    کامياب(line)
        وګوره line
            شته(s)
                وليکه(لغوه_کړه(child))
            نشته
                وليکه("EOF")
    غلطي(e)
        وليکه(e)
''')
    t.add("انتظار(child)", "کار لغوه شو")
    t.program.append("""وګوره ولوله()
    کامياب(line)
        وګوره line
            شته(s)
                وليکه(s)
            نشته
                وليکه("EOF")
    غلطي(e)
        وليکه(e)""")
    t.build("--release")
    with sp.Popen(["./app"],cwd=t.root,text=True,stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.PIPE) as p:
        try:
            msg,addr=peer.recvfrom(100)
            assert msg.decode()=="سلام"
            p.stdin.write("\n")
            p.stdin.flush()
            import os
            output = b""
            while output.count(b"\n")<2:
                assert select.select([p.stdout],[],[],3)[0],output
                part=os.read(p.stdout.fileno(),1024)
                assert part
                output+=part
            assert output.decode().splitlines()==["سم","کار لغوه شو"],output
            assert p.poll() is None
            with socket.socket(type=socket.SOCK_DGRAM) as check:
                check.bind(addr)
            out,err=p.communicate("done\n",timeout=3)
            assert p.returncode==0 and not err and out=="done\n",(out,err)
        finally:
            if p.poll() is None:
                p.kill()
    print("Live UDP cancellation and immediate local port reuse passed")
    t.close()
