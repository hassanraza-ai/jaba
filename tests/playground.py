"""Serve the static bundle on loopback, exercise Chromium and save a lesson."""
from functools import partial
from http.server import ThreadingHTTPServer,SimpleHTTPRequestHandler
from pathlib import Path
import shutil
import os
import sys
import threading
from playwright.sync_api import sync_playwright,expect

site=Path("dist/playground").resolve()
target=Path(sys.argv[1])
class Handler(SimpleHTTPRequestHandler):
    def log_message(self,*args):
        pass
with ThreadingHTTPServer(("127.0.0.1",0),partial(Handler,directory=site)) as server, sync_playwright() as pw:
    threading.Thread(target=server.serve_forever,daemon=True).start()
    browser=pw.chromium.launch(executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"),headless=True)
    page=browser.new_page()
    failures=[]
    page.on("pageerror",lambda exc: failures.append(str(exc)))
    page.goto(f"http://127.0.0.1:{server.server_port}/")
    output=page.locator("#output")
    code=page.locator("#code")
    expect(output).to_have_text("حسن — 18")
    for name,value in [("salam","سلام دنيا"),("marks","3\n2\n39"),("loops","35")]:
        page.select_option("#lesson", name)
        expect(output).to_have_text(value)
    for src,expected in [('وليکه(نام)','J1001'),('وليکه(1 / 0)','J5002'),
                         ('تر څو سم\n    a = 1','J6501'),
                         ('تم_شه(1)','J6502'),('x'*65537,'64 KiB'),
                         ('وليکه(1.25 * 2.0)','2.5')]:
        code.fill(src)
        code.press("Control+Enter")
        expect(output).to_contain_text(expected)
    src='نوم = "پښتو"\nوليکه("سلام {نوم}")\n'
    code.fill(src)
    page.click("#run")
    expect(output).to_have_text("سلام پښتو")
    with page.expect_download() as download:
        page.click("#download")
    assert download.value.suggested_filename=='lesson.jaba'
    download.value.save_as(target)
    assert target.read_bytes()==src.encode()
    page.click("#clear")
    expect(output).to_be_empty()
    for width in (360,1280):
        page.set_viewport_size({"width":width,"height":820})
        assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
    assert not failures,failures
    browser.close()
    server.shutdown()
print("Four samples, faults, limits, recovery, UTF-8 download and two viewports passed")
