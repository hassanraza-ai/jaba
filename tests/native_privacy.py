"""Check the static practice-to-native handoff after scripts/playground.sh."""

import os
import secrets
import shutil
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright

assets = {"/", "/style.css", "/bundle.js", "/worker.js", "/words.txt",
          "/catalog.json", "/jaba.wasm", "/examples.json", "/favicon.ico"}
marker = secrets.token_hex(12)
failures = []
served = set()


def allowed(method, path, headers):
    lower = {k.lower(): v for k, v in headers.items()}
    return (method == "GET" and path in assets
            and not {"cookie", "authorization", "proxy-authorization",
                     "transfer-encoding", "content-length"}.intersection(lower)
            and marker not in str(lower))


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        if not allowed(self.command, self.path, self.headers):
            failures.append(self.path)
            self.send_error(403)
            return
        served.add(self.path)
        super().do_GET()


with (
    ThreadingHTTPServer(("127.0.0.1", 0),
                        partial(Handler, directory=Path("dist/playground"))) as server,
    sync_playwright() as pw,
):
    threading.Thread(target=server.serve_forever, daemon=True).start()
    origin = f"http://127.0.0.1:{server.server_port}"

    def restrict(route):
        request = route.request
        if (request.url.startswith(origin + "/") and not request.post_data_buffer
                and allowed(request.method, request.url[len(origin):], request.all_headers())):
            route.continue_()
        else:
            failures.append((request.method, request.url))
            route.abort()

    def reject_socket(socket):
        failures.append(socket.url)
        socket.close()

    browser = pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"), headless=True
    )
    context = browser.new_context(service_workers="block")
    context.route("**/*", restrict)
    context.route_web_socket("**/*", reject_socket)
    page = context.new_page()
    page.set_default_timeout(10000)
    page.on("pageerror", lambda exc: failures.append(exc.stack or str(exc)))
    page.goto(origin + "/#blank")
    code = page.locator("#code .cm-content")
    source = f'وليکه("سلام {marker}")'
    data = f"data-{marker}".encode()
    stdin = f"input-{marker}"
    code.click()
    code.press("Control+a")
    page.keyboard.insert_text(source)
    page.click("#inTab")
    page.fill("#stdin", stdin)
    page.set_input_files("#upload", {"name": "demo.txt", "mimeType": "text/plain",
                                     "buffer": data})
    expect(code).to_contain_text(data.decode())
    page.reload()
    expect(code).to_have_text(source)
    expect(page.locator("#stdin")).to_have_value(stdin)
    page.click("#run")
    expect(page.locator("#output")).to_have_text(f"سلام {marker}")
    page.click("#native")
    link = page.locator('a[href^="https://codespaces.new/"]')
    expect(link).to_have_attribute("href", "https://codespaces.new/hassanraza-ai/jaba")
    expect(link).to_have_attribute("rel", "noopener noreferrer")
    with page.expect_download() as download:
        page.click("#zip")
    with ZipFile(download.value.path()) as archive:
        assert sorted(archive.namelist()) == [
            "practice/demo.txt", "practice/jaba.toml", "practice/src/main.jaba",
            "practice/stdin.txt",
        ]
        assert archive.read("practice/src/main.jaba") == source.encode()
        assert archive.read("practice/stdin.txt") == stdin.encode()
        assert archive.read("practice/demo.txt") == data
        assert marker.encode() not in archive.read("practice/jaba.toml")
    page.keyboard.press("Escape")
    page.once("dialog", lambda dialog: dialog.accept())
    page.click("#reset")
    page.reload()
    expect(code).not_to_contain_text(marker)
    expect(page.locator("#stdin")).to_have_value("")
    assert marker not in page.evaluate("JSON.stringify(localStorage)")
    assert not context.cookies()
    assert len(context.pages) == 1
    context.close()
    browser.close()
    server.shutdown()
    assert not failures, failures
    assert {"/worker.js", "/jaba.wasm"} <= served, served
    print("Chromium", browser.version, "anonymous draft, run, ZIP and reset passed",
          sorted(served))
