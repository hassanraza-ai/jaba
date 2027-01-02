"""Real service-worker lifecycle with a local origin and replaceable static files."""

import os
from pathlib import Path
import shutil
import sys
import subprocess as sp
from tempfile import TemporaryDirectory
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright

sys.path.insert(0, "scripts")
from practice_offline import generate, verify


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


with TemporaryDirectory() as root, sync_playwright() as pw:
    # Exercise the staged Pages bytes. A failed stage must leave them intact.
    dist = Path(root) / "dist"
    source_site = dist / "playground"
    shutil.copytree("dist/playground", source_site)
    shutil.copytree(source_site / "guide", dist / "site")
    stage = [sys.executable, str(Path("scripts/pages.py").resolve())]
    sp.run(stage, cwd=root, check=True)
    site = dist / "pages/playground"
    assert verify(site) == verify(source_site)
    for name in ("guide/library.html", "catalog.json", "worker.js", "jaba.wasm", "sw.js"):
        f = source_site / name
        original = f.read_bytes()
        f.write_bytes(b"incomplete")
        bad = sp.run(stage, cwd=root, capture_output=True, text=True)
        assert bad.returncode and "Mixed practice build" in bad.stderr, name
        assert (site / name).read_bytes() == original
        f.write_bytes(original)
    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=root))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    origin = f"http://127.0.0.1:{server.server_port}/dist/pages/playground/"
    browser = pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"), headless=True
    )
    context = browser.new_context()
    page = context.new_page()
    errors = []
    page.on("pageerror", lambda err: errors.append(err.stack or str(err)))
    page.on("requestfailed", lambda req: print("Request failed", req.resource_type, req.failure))
    page.on("console", lambda msg: print("Browser", msg.text[:160]) if msg.type == "error" else None)
    page.set_default_timeout(15000)
    page.goto(origin + "#blank")
    expect(page.locator("#lesson")).to_be_enabled(timeout=20000)
    page.click("#language")
    code = page.locator("#code .cm-content")
    source = 'وليکه("سلام ۷")'
    code.focus()
    page.keyboard.insert_text(source)
    page.click("#projects")
    page.fill("#projectName", "offline project")
    page.click("#saveProject")
    expect(page.locator("#topic")).to_have_text("offline project")
    key = page.url
    state = page.locator("#offlineState")

    def status(name):
        expect(state).to_have_attribute("data-state", name, timeout=20000)

    def copy():
        return page.evaluate("document.documentElement.dataset.practice")

    def check():
        expect(code).to_have_text(source, timeout=20000)
        page.click("#run")
        expect(page.locator("#output")).to_have_text("سلام ۷")
        assert page.url == key

    old = copy()
    assert old == generate(site)
    page.evaluate("caches.open('other-application')")
    assert not context.service_workers
    page.click("#offline")
    status("empty")
    page.click("#updateCache")
    status("ready")
    expect(page.locator("#applyCache")).to_be_hidden()
    assert page.evaluate("!!navigator.serviceWorker.controller")
    assert page.evaluate("async () => !!(await caches.match('index.html'))")
    assert page.evaluate("async () => !!(await caches.match('jaba.wasm'))")
    expect(state).to_contain_text(old[:12])
    page.keyboard.press("Escape")
    context.set_offline(True)
    page.reload()
    check()
    # Actually change and persist a project while the server is unreachable.
    code.focus()
    code.press("Control+a")
    source = 'وليکه("سلام ۷") # offline'
    page.keyboard.insert_text(source)
    expect(page.locator("#saved")).to_have_text("Saved locally")
    page.reload()
    check()
    page.goto(origin + "guide/library.html#case-Mean")
    expect(page.locator("#case-Mean")).to_have_attribute("open", "")
    page.goto(origin + "course/#salam")
    expect(page.locator("article")).to_have_count(13)
    page.goto(key)
    check()
    context.set_offline(False)

    # A server starts replacing files while the old UI is still active.
    index = site / "index.html"
    index.write_text(index.read_text().replace("Jaba Playground", "Updated practice"))
    second = generate(site)
    assert second != old
    data = site / "words.txt"
    words = data.read_bytes()
    data.write_bytes(b"truncated")
    page.click("#offline")
    status("ready")
    page.click("#updateCache")
    status("failed")
    assert not any(k.endswith(second) for k in page.evaluate("caches.keys()"))
    context.set_offline(True)
    page.reload()
    check()
    assert copy() == old
    data.write_bytes(words)
    context.set_offline(False)
    # Change the revision again so browser update backoff cannot mask recovery.
    index.write_text(index.read_text().replace("Updated practice", "Recovered practice"))
    guide = site / "guide/index.html"
    guide.write_text(guide.read_text() + "<p id='updated'>New guide</p>")
    final = generate(site)
    peer = context.new_page()
    peer.goto(origin)
    expect(peer.locator("#lesson")).to_be_enabled()
    page.click("#offline")
    expect(page.locator("#updateCache")).to_be_enabled()
    page.click("#updateCache")
    status("pending")
    assert copy() == old
    page.click("#applyCache")
    status("busy")
    peer.close()
    page.click("#applyCache")
    expect(page.locator("html")).to_have_attribute("data-practice", final, timeout=20000)
    check()
    context.set_offline(True)
    page.reload()
    check()
    assert copy() == final
    page.click("#offline")
    status("ready")
    expect(state).to_contain_text(final[:12])
    expect(page.locator("#rollbackCache")).to_be_visible()
    assert any(k.endswith(old) for k in page.evaluate("caches.keys()"))
    page.click("#rollbackCache")
    expect(page.locator("html")).to_have_attribute("data-practice", old, timeout=20000)
    check()
    page.goto(origin + "guide/index.html")
    expect(page.locator("#updated")).to_have_count(0)
    page.goto(key)
    check()
    page.click("#offline")
    status("ready")
    page.click("#rollbackCache")
    expect(page.locator("html")).to_have_attribute("data-practice", final, timeout=20000)
    check()
    page.goto(origin + "guide/index.html")
    expect(page.locator("#updated")).to_have_text("New guide")
    page.goto(key)
    check()
    # Refuse a partial prior set, even when a user explicitly asks to restore it.
    page.evaluate("""async old => {
      const name = (await caches.keys()).find(k => k.endsWith(old));
      await (await caches.open(name)).delete("worker.js");
    }""", old)
    page.click("#offline")
    status("ready")
    page.click("#rollbackCache")
    status("failed")
    assert copy() == final
    with page.expect_download() as backup:
        page.click("#backupCache")
    with ZipFile(backup.value.path()) as archive:
        assert archive.read("practice/src/main.jaba").decode() == source
    page.click("#clearCache")
    status("empty")
    assert page.evaluate("caches.keys()") == ["other-application"]
    context.set_offline(False)
    page.reload()
    check()
    assert not errors, errors
    print(browser.version, "offline workbook, interrupted update, old UI, busy tab, recovery, verified rollback, ZIP and clear passed")
    browser.close()
    server.shutdown()
    server.server_close()
