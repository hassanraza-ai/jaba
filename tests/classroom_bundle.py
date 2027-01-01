"""Probe a verified private classroom copy. Never alter the supplied folder."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import threading
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright, expect

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from classroom_bundle import verify


def reject(root, digest):
    try:
        verify(root, digest)
    except (ValueError, OSError):
        return
    raise AssertionError("Accepted a changed classroom bundle")


class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


source = Path(sys.argv[1]).resolve(strict=True)
checksum = sys.argv[2]
verify(source, checksum)
with tempfile.TemporaryDirectory(prefix="Jaba ښوونځی ") as work:
    root = Path(work) / "زما ژبه"
    shutil.copytree(source, root)
    reject(root, "0" * 64)
    components = json.loads((root / "COMPONENTS.json").read_bytes())
    assert components["project_license"] == "Apache-2.0" and not components["redistribution_approved"]
    for part in ("kit", "practice", "adapters"):
        sizes = [p.stat().st_size for p in (root / part).rglob("*") if p.is_file()]
        entry = components["components"][part]
        assert entry["files"] == len(sizes) and entry["bytes"] == sum(sizes)
    for rel in ["COMPONENTS.json", "adapters/bundle.json", "practice/jaba.wasm", "kit/guide/index.html"]:
        item = root / rel
        saved = item.read_bytes()
        item.unlink()
        reject(root, checksum)
        item.write_bytes(saved + b"!")
        reject(root, checksum)
        item.write_bytes(saved)
    verify(root, checksum)
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=root)) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            local = f"http://127.0.0.1:{server.server_port}/"
            with sync_playwright() as pw:
                chromium = pw.chromium.launch(executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"))
                page = chromium.new_page(viewport={"width": 360, "height": 760})
                errors = []
                page.on("pageerror", lambda exc: errors.append(str(exc)))

                def local_only(route):
                    url = urlsplit(route.request.url)
                    if url.hostname == "127.0.0.1" and url.port == server.server_port:
                        route.continue_()
                    else:
                        errors.append(route.request.url)
                        route.abort()

                page.route("**/*", local_only)
                page.goto(local + "START.html")
                assert page.evaluate("document.documentElement.scrollWidth") <= 360
                page.locator('a[href="kit/guide/index.html"]').click()
                expect(page.locator("main")).to_be_visible()
                page.goto(local + "practice/#score")
                page.click("#run")
                expect(page.locator("#output")).to_contain_text("حسن — 18", timeout=20000)
                page.goto(local + "practice/course/")
                expect(page.locator("article")).to_have_count(13)
                assert not errors, errors
                chromium.close()
        finally:
            server.shutdown()
            thread.join()
print("Classroom relocation, digest failures, local guide, WebAssembly score and workbook passed")
