"""All peers are local fixtures. No public DNS or internet connections."""
from catalog_cases import Cases
from contextlib import ExitStack
import base64
import hashlib
import http.server
import socket
import socketserver
import ssl
import subprocess
import threading
import time
from urllib.parse import urlencode


class HTTP(http.server.BaseHTTPRequestHandler):
    def log_message(self,*args):
        pass

    def do_GET(self):
        if self.path == "/follow":
            self.send_response(302)
            self.send_header("Location","/headers")
            self.end_headers()
            return
        if self.path == "/slow":
            time.sleep(.4)
            return
        self.send_response(404 if self.path == "/absent" else 200)
        self.send_header("X-Unit", "demo")
        self.end_headers()
        data = self.headers.get("X-Name","hello") if self.path == "/headers" else "پښتو"
        self.wfile.write(data.encode())

    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        self.send_response(201)
        self.end_headers()
        self.wfile.write(body)


class TCP(socketserver.StreamRequestHandler):
    def handle(self):
        body = self.rfile.read()
        if body == b"wait":
            self.request.settimeout(2)
            time.sleep(.2)
            return
        self.wfile.write(body)


class UDP(socketserver.DatagramRequestHandler):
    def handle(self):
        self.wfile.write(self.rfile.read())


class WS(socketserver.StreamRequestHandler):
    def handle(self):
        # The RFC 6455 opening handshake and one short message.
        route = self.rfile.readline().split()[1]
        headers = http.client.parse_headers(self.rfile)
        token = (headers["Sec-WebSocket-Key"] + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()
        accept = base64.b64encode(hashlib.sha1(token).digest())
        self.wfile.write(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n"
                         b"Connection: Upgrade\r\nSec-WebSocket-Accept: "+accept+b"\r\n\r\n")
        op,n = self.rfile.read(2)
        mask = self.rfile.read(4)
        data = bytes(b ^ mask[i % 4] for i,b in enumerate(self.rfile.read(n & 127)))
        if route == b"/bye":
            self.wfile.write(b"\x88\x02\x03\xe8")
        else:
            self.wfile.write(bytes([op,len(data)])+data)


with ExitStack() as stack:
    def start(cls, handler, context=None):
        server = stack.enter_context(cls(("127.0.0.1",0), handler))
        if context:
            server.socket = context.wrap_socket(server.socket,server_side=True)
        server.daemon_threads = True
        thread = threading.Thread(target=server.serve_forever,args=(.01,),daemon=True)
        thread.start()
        stack.callback(thread.join,2)
        stack.callback(server.shutdown)
        return "%s:%d" % server.server_address

    t = Cases("شبکه URL HTTP WebSocket ليک")
    tcp = start(socketserver.ThreadingTCPServer,TCP)
    udp = start(socketserver.ThreadingUDPServer,UDP)
    web = "http://"+start(http.server.ThreadingHTTPServer,HTTP)
    ws = "ws://"+start(socketserver.ThreadingTCPServer,WS)
    subprocess.run(["openssl","req","-x509","-newkey","rsa:2048","-nodes","-keyout","key.pem",
                    "-out","cert.pem","-days","1","-subj","/CN=localhost"],
                   cwd=t.root,check=True,capture_output=True,timeout=20)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(t.root/"cert.pem", t.root/"key.pem")
    tls = "https://"+start(http.server.ThreadingHTTPServer,HTTP,context)
    with socket.socket() as probe:
        probe.bind(("127.0.0.1",0))
        unused = "%s:%d" % probe.getsockname()
    t.add('شبکه.پته("[0:0:0:0:0:0:0:1]:80")', "[::1]:80")
    t.add('شبکه.پتې("localhost:80")', "سم","اوږدوالے(x) > 0")
    t.add(f'شبکه.TCP("{tcp}","پښتو",1000,8)', "پښتو")
    t.add(f'شبکه.UDP("{udp}","پښتو",1000,8)', "پښتو")
    for op,addr,body,ms,size in [("UDP",udp,"پښتو",1000,7),("TCP",tcp,"wait",50,64),
                                 ("TCP",tcp,"پښتو",2000,7)]:
        t.add(f'شبکه.{op}("{addr}","{body}",{ms},{size})',"failure",fail='"failure"')
    full = web + "/?" + urlencode({"name":"حسن خان"})
    t.add(f'URL.پوښتنه("{web}","name","حسن خان")',full)
    t.program.append(f'''وګوره URL.قيمت("{full}","name")
    کامياب(v)
        وګوره v
            شته(s)
                وليکه(s)
            نشته
                وليکه("missing")
    غلطي(e)
        وليکه(e)''')
    t.expected.append("حسن خان")
    t.add(f'URL.يوځاے_کړه("{web}/a/b","../c")', web+"/c")
    t.add(f'HTTP.راواخله("{web}/absent",[],3000,256)',404,"x[0]")
    t.add(f'HTTP.راواخله("{web}/follow",["X-Name: school"],3000,256)',"school","x[1]")
    t.add(f'HTTP.ولېږه("{web}/","پښتو",3000,256)',"پښتو","x[1]")
    t.add(f'HTTP.راواخله("{web}/",[],3000,8)',"پښتو","x[1]")
    for uri,ms,cap in [(web,3000,7),(web+"/slow",50,256),("http://"+unused,500,256),(tls,2000,256)]:
        t.add(f'HTTP.راواخله("{uri}",[],{ms},{cap})',"failure","x[0]",'"failure"')
    t.add(f'HTTP.خدمت("{unused}","/","[]",50)',"failure",fail='"failure"')
    t.add(f'HTTP.خدمت("0.0.0.0:0","/","[]",50)',"failure",fail='"failure"')
    t.add(f'WebSocket.ليک("{ws}/","پښتو",2000,256)', "text|پښتو",'يوځاے_کړه(x,"|")')
    t.add(f'WebSocket.ليک("{ws}/bye","a",2000,256)', "close|1000",'يوځاے_کړه(x,"|")')
    t.add(f'WebSocket.بايټونه("{ws}/",[0,255],2000,256)',255,"x[1]")
    for paths, bodies in [('[]','[]'), ('["/a"]','[]'), ('["/a","/a"]','["1","2"]'),
                          ('["bad"]','["1"]'), ('["/a?b"]','["1"]'), ('["/a"]','["invalid"]')]:
        t.add(f'HTTP.پتې("{unused}",{paths},{bodies},10000)',"rejected",fail='"rejected"')
    for flags in ([], ["--release"]):
        t.build(*flags)
        t.check(t.run("./app"))
        with socket.socket() as probe:
            probe.bind(("127.0.0.1",int(unused.split(":")[1])))
        print(len(t.expected), "network checks and port reuse passed",flags,flush=True)
    t.close()

# A blocked listener must yield before its sibling can run on the only worker.
t = Cases("HTTP")
t.program.append(f'''کار_وکړه listen(ready: چينل) -> پوره شمېره
    وګوره ولېږه(ready, 1, 5000)
        کامياب(sent)
            وګوره HTTP.پتې("{unused}", ["/report"], ["[]"], 20000)
                کامياب(status)
                    واپس ورکړه status
                غلطي(error)
                    واپس ورکړه -1
        غلطي(error)
            واپس ورکړه -2

کار_وکړه sibling() -> پوره شمېره
    42

ready = چينل(1)
server = بې_انتظاره(listen(ready))''')
t.add("واخله(ready, 5000)", 1)
t.program.append("تم_شه(20)\nother = بې_انتظاره(sibling())")
t.add("انتظار(other, 2000)", 42)
t.plain("لغوه_کړه(server)", "سم")
t.add("انتظار(server)", "کار لغوه شو")
for flags in ([], ["--release"]):
    t.build(*flags)
    for workers in ("1", "2"):
        t.check(t.run("./app", env={"JABA_WORKERS": workers}, timeout=8))
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", int(unused.split(":")[1])))
    print("HTTP cancellation, sibling and listener cleanup passed", flags, flush=True)
t.close()
