"""Optional classroom providers. Imports stay local to the chosen operation."""
from pathlib import Path


def authenticate(key_hex, message):
    import hmac
    key = bytes.fromhex(key_hex)
    if not key:
        raise ValueError("کيلۍ تشه ده")
    return hmac.digest(key, message.encode("utf-8"), "sha256").hex()


def matrix(left, right, width):
    import numpy as np
    if (width<=0 or not left or not right or len(left)%width or len(right)%width
            or (len(left)//width)*(len(right)//width)>10000):
        raise ValueError("د لومړي جدول ستنې او د دويم قطارونه برابر پکار دي")
    # Python integers keep intermediate products exact. The bridge enforces i64.
    a=np.array(left,dtype=object).reshape(-1,width)
    b=np.array(right,dtype=object).reshape(width,-1)
    return (a @ b).flatten().tolist()


def report(scores):
    from PIL import Image, ImageDraw, ImageFont, features
    import xlsxwriter
    import os
    if len(scores)!=3 or any(x<0 or x>20 for x in scores):
        raise ValueError("درې نمرې د صفر نه تر شلو پورې وليکه")
    if not features.check("raqm"):
        raise ImportError("Pillow RAQM")
    font=ImageFont.truetype(os.environ.get("JABA_REPORT_FONT",
        "/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf"),44)
    root=Path("report")
    root.mkdir(exist_ok=False)
    page=Image.new("RGB",(900,680),"white")
    draw=ImageDraw.Draw(page)
    rows=[("نوم","نمرې"),*zip(("حسن","عمر","مريم"),scores),("ټول",sum(scores))]
    with xlsxwriter.Workbook(root/"scores.xlsx") as book:
        sheet=book.add_worksheet("نمرې")
        sheet.right_to_left()
        sheet.set_column("A:B",22)
        heading=book.add_format({"bold":True,"reading_order":2,"font_name":"Noto Naskh Arabic"})
        sheet.merge_range("A1:B1","د ټولګي راپور",heading)
        draw.text((820,85),"د ټولګي راپور",font=font,anchor="rs",direction="rtl",fill="#135848")
        for i,(name,value) in enumerate(rows):
            y=205+90*i
            draw.line((80,y+22,820,y+22),fill="#8baca0",width=2)
            for x,text in ((820,name),(270,str(value))):
                draw.text((x,y),text,font=font,anchor="rs",direction="rtl",fill="#113743")
            sheet.write(i+1,0,name,heading)
            if i==4:
                sheet.write_formula("B6","=SUM(B3:B5)",None,value)
            else:
                sheet.write(i+1,1,value)
    page.save(root/"scores.pdf",resolution=144,quality=95)
    return sum(scores)


def inspect_image(path):
    from PIL import Image
    with Image.open(path,formats=["PNG","JPEG"]) as im:
        if im.width*im.height>16000000:
            raise ValueError("انځور ډېر لوے دے")
        im.load()
        result=f"{im.width} × {im.height} · {im.mode}"
        with open("gray.png","xb") as out:
            im.convert("L").save(out,"PNG")
        return result


def predict(values):
    import base64
    from decimal import Decimal
    try:
        import onnxruntime as ort
        import numpy as np
    except ImportError as exc:
        raise ImportError("د ماډل دپاره onnxruntime او numpy نصب کړه") from exc
    source=Path(__file__).with_name("mean.onnx.b64")
    config=ort.SessionOptions()
    config.intra_op_num_threads=1
    config.inter_op_num_threads=1
    model=ort.InferenceSession(base64.b64decode(source.read_bytes()),config,
                               providers=["CPUExecutionProvider"])
    arg=model.get_inputs()[0]
    if arg.shape != [1,len(values)]:
        raise ValueError(f"د ماډل اندازه {arg.shape} ده، ورکړې اندازه [1, {len(values)}] ده")
    output=model.run(None,{arg.name:np.asarray([values],dtype=np.float32)})[0]
    return Decimal(str(round(float(output[0,0]),6)))


def serve(port):
    from http.server import HTTPServer,BaseHTTPRequestHandler
    from urllib.parse import parse_qs
    import json
    if not 1024<=port<=65535:
        raise ValueError("پورټ وګوره")

    class Form(BaseHTTPRequestHandler):
        def reply(self,status,value,kind="application/json"):
            self.server.status=status
            self.server.handled=True
            body=value.encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type",kind+"; charset=utf-8")
            self.send_header("Content-Length",str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            if self.path!="/":
                return self.reply(404,"{}")
            self.reply(200,'<form dir="rtl" method="post" action="/name">'
                           '<label>نوم<input name="name"></label><button>سمه ده</button></form>',"text/html")

        def do_POST(self):
            if self.path!="/name":
                return self.reply(404,"{}")
            length=int(self.headers.get("Content-Length","0"))
            if not 0<=length<=1024:
                return self.reply(413,"{}")
            fields=parse_qs(self.rfile.read(length).decode("utf-8"),keep_blank_values=True)
            name=fields.get("name",[""])[0].strip()
            valid=0<len(name)<=50
            result={"message":"سلام "+name} if valid else {"errors":{"name":"نوم وليکه"}}
            self.reply(200 if valid else 422,json.dumps(result,ensure_ascii=False))
            self.server.done=True

    with HTTPServer(("127.0.0.1",port),Form) as server:
        server.timeout=10
        server.done=False
        server.status=0
        while not server.done:
            server.handled=False
            server.handle_request()
            if not server.handled:raise TimeoutError("مهلت ختم شو")
        return server.status
