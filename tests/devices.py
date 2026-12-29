"""Use a private Xvfb display and SDL's dummy backend. No physical devices."""
import ctypes as c
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import time

device,window=map(Path,sys.argv[1:3])
env=dict(os.environ,SDL_AUDIODRIVER="dummy",GDK_BACKEND="x11",NO_AT_BRIDGE="1",
         GSETTINGS_BACKEND="memory",PATH="/usr/bin:/bin")
x=c.CDLL("libX11.so.6")
xt=c.CDLL("libXtst.so.6")
def bind(lib,name,res,*args):
    f=getattr(lib,name)
    f.argtypes=args
    f.restype=res
    return f
p,u,i=c.c_void_p,c.c_ulong,c.c_int
display=bind(x,"XOpenDisplay",p,c.c_char_p)(None)
assert display
code=bind(x,"XKeysymToKeycode",c.c_ubyte,p,u)
focus=bind(x,"XSetInputFocus",i,p,u,i,u)
resize=bind(x,"XResizeWindow",i,p,u,i,i)
move=bind(x,"XWarpPointer",i,p,u,u,i,i,i,i,i,i)
click=bind(xt,"XTestFakeButtonEvent",i,p,i,i,u)
key=bind(xt,"XTestFakeKeyEvent",i,p,i,i,u)
sync=bind(x,"XSync",i,p,i)

def exercise(exe,title):
    with sp.Popen([exe],env=env,stdout=sp.PIPE,stderr=sp.PIPE,text=True) as app:
        try:
            deadline=time.monotonic()+25
            while time.monotonic()<deadline:
                tree=sp.check_output(["xwininfo","-root","-tree"],text=True)
                match=re.search(r'(0x[\da-f]+) "'+title+r'".*?\d{3,}x\d{3,}',tree)
                if match or app.poll() is not None: break
                time.sleep(.04)
            if not match:
                if app.poll() is None:app.kill()
                raise AssertionError((tree,app.communicate()))
            w=int(match[1],16)
            for _ in range(100):
                info=sp.check_output(["xwininfo","-id",match[1]],text=True)
                if "IsViewable" in info:break
                time.sleep(.02)
            assert "IsViewable" in info,info
            focus(display,w,1,0)
            resize(display,w,520,260)
            sync(display,0)
            time.sleep(.12)
            move(display,0,w,0,0,0,0,100,60)
            for down in (1,0):click(display,1,down,0)
            # Complete on Tab, transfer focus to the button with Tab, then Space.
            for symbol in [*map(ord,"hassan"),0xff09,0xff09,32]:
                for down in (1,0):key(display,code(display,symbol),down,0)
            sync(display,0)
            out,err=app.communicate(timeout=15)
            assert app.returncode==0 and not err,(out,err)
            return out.splitlines()
        finally:
            if app.poll() is None:app.kill()

out=exercise(device,"Jaba-event-test")
assert out[:4]==["4","800","0","range"],out
assert out[-2:]==["submit حسن","timeout"],out
for event in ["key h","complete","focus","pointer ","resize 520 260"]:
    assert any(x.startswith(event) for x in out), (event,out)
assert exercise(window,"ژبه")==["سلام حسن"]
missing=sp.check_output([device],text=True,timeout=10,
    env=dict(env,SDL_AUDIODRIVER="missing",DISPLAY="")).splitlines()
assert sum("د غږ وسيله نشته" in s for s in missing)==2,missing
assert sum("کړکۍ نشته" in s for s in missing)==2,missing
print("Playback, capture, validation, missing devices, RTL form, focus, pointer, resize, key and timer passed")
