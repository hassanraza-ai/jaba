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
        exercise(browser, origin, engine, {})
        device = {"chromium": "Pixel 5", "webkit": "iPhone 13"}.get(engine)
        if device:
            exercise(browser, origin, engine + " emulated " + device, pw.devices[device])
        browser.close()
    server.shutdown()
