"""Integration checks for the optional providers, with no external traffic."""
import http.client
import json
import os
from pathlib import Path
import socket
import subprocess as sp
import sys
import tempfile
import time
import venv
from PIL import Image,ImageDraw,ImageFont,ImageChops,ImageStat
from openpyxl import load_workbook

app=Path(sys.argv[1]).resolve()

def run(*args,env=None):
    return sp.check_output([app,*args],cwd=root,env=env,timeout=25,text=True).strip()

def submit(name,expected):
    with socket.socket() as s:
        s.bind(("127.0.0.1",0))
        port=s.getsockname()[1]
    with sp.Popen([app,"web",str(port)],stdout=sp.PIPE,cwd=root,text=True) as server:
        try:
            for _ in range(100):
                client=http.client.HTTPConnection("127.0.0.1",port,timeout=2)
                try:
                    client.request("GET","/")
                    response=client.getresponse()
                    assert response.status==200 and "نوم" in response.read().decode()
                    break
                except ConnectionRefusedError:
                    time.sleep(.05)
                finally:
                    client.close()
            else:raise AssertionError("web provider did not start")
            reply=run("send",str(port),name)
            assert json.loads(reply)==expected,reply
            answer=server.communicate(timeout=5)[0].strip()
            assert answer==("422" if not name else "200"),answer
        finally:
            if server.poll() is None:server.kill()

with tempfile.TemporaryDirectory() as temp:
    root=Path(temp)
    # RFC 4231 section 4.2. The embedded key is public test data.
    assert run("hmac")=="b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    assert run("matrix")=="11 · 11 · 4" and "ستنې" in run("mismatch")
    assert run("model")=="13.5"
    assert "[1, 2]" in run("shape") and "[1, 1]" in run("shape")
    venv.EnvBuilder(with_pip=False).create(root/"empty")
    missing=run("model",env=dict(os.environ,PATH=str(root/"empty/bin")))
    assert "onnxruntime" in missing and "نصب کړه" in missing,missing
    assert run("report")=="ټول — 39"
    book=root/"report/scores.xlsx"
    sheet=load_workbook(book).active
    assert sheet.sheet_view.rightToLeft and sheet["A1"].value=="د ټولګي راپور"
    assert list(sheet.values)[2:5]==[("حسن",12),("عمر",15),("مريم",12)]
    assert sheet["B6"].value=="=SUM(B3:B5)" and load_workbook(book,data_only=True).active["B6"].value==39
    sp.run(["pdftoppm","-singlefile","-r","144","-png","report/scores.pdf","page"],cwd=root,check=True)
    with Image.open(root/"page.png") as im:
        assert im.size==(900,680)
        expected=Image.new("RGB",im.size,"white")
        font=ImageFont.truetype(os.environ.get("JABA_REPORT_FONT",
            "/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf"),44)
        draw=ImageDraw.Draw(expected)
        for x,y,text in [(820,295,"حسن"),(270,565,"39")]:
            draw.text((x,y),text,font=font,anchor="rs",direction="rtl",fill="#113743")
            region=(x-125,y-50,x,y+18)
            a,b=im.crop(region),expected.crop(region)
            assert ImageStat.Stat(a.convert("L")).mean[0]<250
            # PDF rasterizers can place a pixel center on either edge.
            def difference(dx,dy):
                crop=im.crop((x-125+dx,y-50+dy,x+dx,y+18+dy))
                return max(ImageStat.Stat(ImageChops.difference(crop,b)).mean)
            assert min(difference(i,j) for i in (-1,0,1) for j in (-1,0,1))<4
    assert run("image","page.png")=="900 × 680 · RGB"
    with Image.open(root/"gray.png") as im: assert im.mode=="L" and im.size==(900,680)
    submit("حسن & عمر",{"message":"سلام حسن & عمر"})
    submit("",{"errors":{"name":"نوم وليکه"}})
    print("RFC 4231, matrices, model, missing runtime, report rendering, formula, image and HTTP forms passed")
