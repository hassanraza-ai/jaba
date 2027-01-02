"""Keyboard and touch rehearsal. Profiles on Linux do not represent physical devices."""

import os
import shutil
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from playwright.sync_api import expect, sync_playwright


class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def library(browser, origin):
    import json
    import sys

    sys.path.insert(0, str(Path("scripts").resolve()))
    from library_cases import portable
    from library_native import unsupported
    from catalog_matrix import catalog, dictionary, markup

    site = Path("dist/playground")
    data = json.loads((site / "catalog.json").read_text())
    assert data == catalog()
    entries = data["entries"]
    assert (site / "words.txt").read_text() == dictionary(entries)
    assert markup(data) in (site / "catalog.html").read_text()
    page = browser.new_page()
    page.goto(origin + "/catalog.html")
    expect(page.locator("#library article")).to_have_count(len(entries))
    page.fill("#library-query", "average")
    expect(page.locator("#op-Mean")).to_be_visible()
    page.fill("#library-query", "awSat")
    expect(page.locator("#op-Mean")).to_be_visible()
    page.fill("#library-query", "اوسط")
    expect(page.locator("#op-Mean")).to_be_visible()
    page.fill("#library-query", "")
    page.select_option("#library-mode", "native")
    expect(page.locator("#library article:visible")).to_have_count(sum(e["capability"] == "native" for e in entries))
    page.select_option("#library-mode", "shared")
    expect(page.locator("#op-Device")).to_be_hidden()
    programs = list(portable(entries))
    probes = list(unsupported(entries))
    results = page.evaluate("""async programs => {
      const module = await WebAssembly.compile(await (await fetch('jaba.wasm')).arrayBuffer());
      const outputs = [];
      for (const text of programs) {
        const bytes = new TextEncoder().encode(JSON.stringify({
          files: {'main.jaba':text}, mode:'run', stdin:'مريم\\n'
        }));
        const worker = new Worker('worker.js');
        try {
          outputs.push(await new Promise((resolve,reject) => {
            const timer = setTimeout(() => reject(Error("worker timeout")), 15000);
            worker.onmessage = e => {clearTimeout(timer); resolve(e.data)};
            worker.onerror = e => {clearTimeout(timer); reject(Error(e.message))};
            worker.postMessage({module, bytes});
          }));
        } finally { worker.terminate(); }
      }
      return outputs;
    }""", [text for _, text, _ in programs] + [text for _, text in probes])
    for (name, _, expected), result in zip(programs, results[:len(programs)], strict=True):
        assert "error" not in result and result["output"] == "".join(v+"\n" for _, v in expected), (name, result)
    for (op, _), result in zip(probes, results[len(programs):], strict=True):
        assert "J6502" in result.get("error", ""), (op, result)
    seen = set()
    for result in results:
        for call in result["calls"]:
            entry = entries[call["id"]]
            assert (call["module"], call["name"]) == (entry["module"], entry["name"]), call
            assert call["line"] >= 1 and call["column"] >= 1 and call["path"] == "src/main.jaba"
            seen.add(entry["operation"])
    assert seen == {e["operation"] for e in entries}, {e["operation"] for e in entries} - seen
    print(browser.version, len(probes), "native-only diagnoses, library cases and both lessons passed in practice workers", flush=True)
    page.close()


def denied_storage(browser, origin):
    """Deny persistent storage, then prove work can still be run and exported."""
    from zipfile import ZipFile

    page = browser.new_page(viewport={"width": 360, "height": 780})
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.add_init_script("""for (const key of ["localStorage", "caches"])
      Object.defineProperty(window, key, {configurable:true, get() {
        throw new DOMException("Denied", "SecurityError");
      }});""")
    page.goto(origin + "/#blank")
    expect(page.locator("#lesson")).to_be_enabled(timeout=20000)
    page.click("#language")
    code = page.locator("#code .cm-content")
    source = 'وليکه("📚 ۱۲")'
    code.focus()
    page.keyboard.insert_text(source)
    expect(page.locator("#saved")).to_have_text("Unsaved")
    page.click("#projects")
    expect(page.locator("#projectMessage")).to_contain_text("Storage unavailable")
    page.fill("#projectName", "no storage")
    page.click("#saveProject")
    expect(page.locator("#projectMessage")).to_contain_text("Could not save")
    page.keyboard.press("Escape")
    page.click("#offline")
    expect(page.locator("#offlineState")).to_have_attribute("data-state", "error")
    with page.expect_download() as exported:
        page.click("#backupCache")
    with ZipFile(exported.value.path()) as z:
        assert z.read("practice/src/main.jaba") == source.encode()
    page.keyboard.press("Escape")
    for _ in range(3):
        page.click("#run")
        expect(page.locator("#output")).to_have_text("📚 ۱۲")
        page.click("#clear")
        expect(page.locator("#output")).to_have_text("")
    expect(code).to_have_text(source)
    assert not errors, errors
    print(browser.version, "denied storage, export and repeat runs passed", flush=True)
    page.close()


def exercise(browser, origin, profile, options):
    context = browser.new_context(**options)
    page = context.new_page()
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.set_default_timeout(10000)
    page.goto(origin + "/#blank")
    expect(page.locator("#lesson")).to_be_enabled(timeout=20000)
    expect(page.locator("html")).to_have_attribute("lang", "ps")
    expect(page.locator("#state")).to_have_attribute("role", "status")
    expect(page.locator("#saved")).to_have_attribute("role", "status")
    expect(page.locator("#run")).to_have_accessible_name("وچلوه")
    expect(page.locator("#add")).to_have_accessible_name("نوے فايل")
    code = page.locator("#code .cm-content")
    touch = options.get("has_touch", False)

    def activate(selector):
        item = page.locator(selector)
        if touch:
            item.tap()
        else:
            item.focus()
            item.press("Enter")

    activate("#words")
    expect(page.locator("#query")).to_be_focused()
    page.fill("#query", "WALIKA")
    button = page.locator("#choices button").first
    expect(button).to_contain_text("وليکه")
    assert button.bounding_box()["height"] >= 44
    activate("#choices button:first-child")
    expect(code).to_have_text("وليکه")
    expect(code).to_be_focused()
    page.keyboard.insert_text('(۱۶ + 2)')
    activate("#order")
    assert page.locator("#tokens bdi").all_text_contents() == ["وليکه", "(", "۱۶", "+", "2", ")"]
    activate("#orderView button")
    activate("#run")
    expect(page.locator("#output")).to_have_text("18")
    activate("#language")
    expect(page.locator("#state")).to_contain_text("Finished")
    expect(code).to_have_text("وليکه(۱۶ + 2)")
    expect(page.locator("#output")).to_have_text("18")
    expect(page.locator("#add")).to_have_accessible_name("Add file")
    page.reload()
    expect(page.locator("#state")).to_contain_text("Draft restored", timeout=20000)
    expect(code).to_have_text("وليکه(۱۶ + 2)")
    activate("#language")
    expect(page.locator("#state")).to_contain_text("ليکنه")
    # Start from the same empty fixture on every platform. Control+A is not
    # Select All on iOS and previously left the restored program after walik.
    page.once("dialog", lambda dialog: dialog.accept())
    activate("#reset")
    expect(code).to_have_text("")
    code.focus()
    page.keyboard.insert_text("walik")
    expect(code).to_have_text("walik")
    activate("#complete")
    suggestion = page.locator("#options button").first
    expect(suggestion).to_contain_text("walika")
    expect(suggestion).to_be_visible()
    box = suggestion.bounding_box()
    assert box and box["height"] >= 44, (profile, box)
    if touch:
        suggestion.tap()
    else:
        expect(suggestion).to_be_focused()
        suggestion.press("Enter")
    expect(code).to_have_text("وليکه")
    expect(code).to_be_focused()
    if not touch:
        code.press("Control+a")
        page.keyboard.insert_text("walik")
        code.press("Control+Space")
        popup = page.locator(".cm-tooltip-autocomplete li").first
        expect(popup).to_be_visible()
        page.wait_for_timeout(200)
        code.press("Enter")
        expect(code).to_have_text("وليکه")
    page.once("dialog", lambda dialog: dialog.accept())
    activate("#reset")
    expect(code).to_have_text("")
    expect(code).to_be_focused()
    # Give mobile emulation a real key event before the IME text commit.
    code.press("Home")
    page.keyboard.insert_text("راوړه وخت\nوليکه(وخت.اوس())")
    expect(code.locator(".cm-line")).to_have_count(2)
    activate("#check")
    expect(page.locator("#capabilities a")).to_have_attribute("href", "catalog.html#case-Now")
    expect(page.locator("#capabilities")).to_contain_text("J6502")
    activate("#capabilities button")
    expect(code).to_be_focused()
    activate("#run")
    expect(page.locator("#output")).to_contain_text("J6502")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    assert not errors, errors
    print(profile, browser.version, "Pashto, Roman, token order, status and draft passed")
    context.close()


with (
    ThreadingHTTPServer(("127.0.0.1", 0),
                       partial(Quiet, directory=Path("dist/playground"))) as server,
    sync_playwright() as pw,
):
    threading.Thread(target=server.serve_forever, daemon=True).start()
    origin = f"http://127.0.0.1:{server.server_port}"
    engines = os.getenv("PRACTICE_ENGINES", "chromium").split(",")
    for engine in engines:
        exe = (os.getenv("CHROMIUM") or shutil.which("chromium")) if engine == "chromium" else None
        browser = getattr(pw, engine).launch(executable_path=exe, headless=True)
        library(browser, origin)
        denied_storage(browser, origin)
        exercise(browser, origin, engine, {})
        device = {"chromium": "Pixel 5", "webkit": "iPhone 13"}.get(engine)
        if device:
            exercise(browser, origin, engine + " emulated " + device, pw.devices[device])
        browser.close()
    server.shutdown()
