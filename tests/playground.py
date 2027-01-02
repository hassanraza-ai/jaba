"""Serve the static bundle on loopback, exercise Chromium and save a lesson."""

import os
import shutil
import sys
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

site = Path("dist/playground").resolve()
target = Path(sys.argv[1])


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


with (
    ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=site)) as server,
    sync_playwright() as pw,
):
    threading.Thread(target=server.serve_forever, daemon=True).start()
    browser = pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"), headless=True
    )
    page = browser.new_context().new_page()
    failures = []
    page.set_default_timeout(6500)
    page.on("pageerror", lambda exc: failures.append(exc.stack or str(exc)))
    page.goto(f"http://127.0.0.1:{server.server_port}/")
    output = page.locator("#output")
    code = page.locator("#code .cm-content")

    def edit(text):
        code.click()
        code.press("Control+a")
        page.keyboard.insert_text(text)

    def run(src, want):
        edit(src)
        code.press("Control+Enter")
        expect(output).to_contain_text(want)

    expect(output).to_have_text("حسن — 18", timeout=20000)
    expect(page.locator("html")).to_have_attribute("lang", "ps")
    expect(page.locator("#run")).to_have_text("وچلوه")
    expect(page.locator("#goal")).to_contain_text("حسن")
    page.click("#language")
    expect(page.locator("#goal")).to_contain_text("Hassan")
    expect(page.locator("html")).to_have_attribute("lang", "en")
    from practice_exports import EXERCISES
    for name, value in EXERCISES.items():
        page.select_option("#lesson", name)
        expect(output).to_have_text(value)
    page.click("#inTab")
    page.fill("#stdin", "عمر")
    page.click("#run")
    expect(page.locator("#state")).to_have_text("✓ Target reached")
    page.select_option("#lesson", "score")
    for line in (5, 6, 3):
        page.click("#step")
        expect(page.locator("#state")).to_contain_text("line " + str(line))
    expect(page.locator("#variables")).to_contain_text("16")
    frames = page.locator("#frames button")
    expect(frames).to_have_count(2)
    frames.nth(1).click()
    expect(page.locator("#variables")).to_contain_text("حسن")
    frames.first.click()
    expect(page.locator("#variables")).to_contain_text("16")
    page.click("#clear")
    page.click("#debug")
    page.fill("#lineNumber", "3")
    page.click("#setPoint")
    page.click("#continue")
    expect(page.locator("#state")).to_contain_text("line 3")
    expect(frames).to_have_count(2)
    page.click("#debug")
    page.fill("#command", "jaba jor kra")
    page.press("#command", "Enter")
    expect(page.locator("#commandResult")).to_contain_text("Unavailable")
    page.fill("#command", "jaba wachalawa")
    page.press("#command", "Enter")
    expect(output).to_have_text("حسن — 18")
    page.select_option("#lesson", "blank")
    code.click()
    page.keyboard.type("walika")
    code.press("Tab")
    expect(code).to_have_text("وليکه")
    code.press("Control+z")
    expect(code).to_have_text("walika")
    code.press("Control+Space")
    popup = page.locator(".cm-tooltip-autocomplete")
    expect(popup).to_be_visible()
    page.wait_for_timeout(200)
    code.press("Tab")
    expect(code).to_have_text("وليکه")
    code.press("Control+z")
    expect(code).to_have_text("walika")
    code.press("Control+Space")
    expect(popup).to_be_visible()
    code.press("Escape")
    expect(popup).to_be_hidden()
    code.press("Tab")
    assert code.inner_text().rstrip("\n") == "walika    ", repr(code.inner_text())
    code.press("Escape")
    code.press("Tab")
    expect(code).not_to_be_focused()
    code.focus()
    code.press("Control+a")
    page.keyboard.type("walika")
    code.press("Tab")
    expect(code).to_have_text("وليکه")
    page.keyboard.insert_text('("walika")')
    code.press("Control+Enter")
    expect(output).to_have_text("walika")
    # Exercise Chromium's composition path independently of a particular IME.
    code.press("Control+a")
    cdp = page.context.new_cdp_session(page)
    for text in ("walika", "وليکه"):
        cdp.send(
            "Input.imeSetComposition",
            {"text": text, "selectionStart": len(text), "selectionEnd": len(text)},
        )
        expect(code).to_have_text(text)
        page.wait_for_timeout(200)
        expect(popup).to_be_hidden()
    cdp.send("Input.insertText", {"text": "وليکه"})
    expect(code).to_have_text("وليکه")
    cdp.detach()
    page.click("#words")
    page.fill("#query", "kar_oka")
    expect(page.locator("#choices")).to_contain_text("کار_وکړه")
    page.keyboard.press("Escape")
    for src, option in [
        ("راوړه وخت\nوخت.warz", "ورزيات_کړه"),
        ("total = 1\nوليکه(tot", "total"),
    ]:
        edit(src)
        code.press("Control+Space")
        expect(popup).to_contain_text(option)
        code.press("Escape")
    run("total = 12\nوليکه(totall)", "J1001")
    expect(page.locator("#quickFix")).to_be_hidden()
    run("total = 12\nوليکه(totel)", "J1001")
    page.click("#quickFix")
    expect(code).to_contain_text("وليکه(total)")
    page.click("#run")
    expect(output).to_have_text("12")
    # Stop immediately, before the worker can answer. Ignore stale results.
    edit("تر څو سم\n    a = 1")
    page.evaluate("document.querySelector('#run').click(); document.querySelector('#stop').click()")
    expect(code).to_be_focused()
    expect(code).to_contain_text("a = 1")
    expect(page.locator("#state")).to_have_text("Stopped")
    edit("n=12\nوليکه(n)")
    page.click("#format")
    expect(code).to_contain_text("n = 12")
    page.click("#check")
    expect(output).to_contain_text("Check passed")
    page.reload()
    expect(code).to_contain_text("n = 12")
    expect(page.locator("#state")).to_contain_text("Draft restored")
    run('راوړه وخت\nوليکه(وخت.اوس())', "J6502")
    expect(page.locator("#capabilities")).to_contain_text("Host clocks")
    expect(page.locator("#capabilities button")).to_have_text("main.jaba:2:11")
    run('راوړه نظام\nوليکه(نظام.نوم())', "browser-wasm32")
    page.click("#capabilities summary")
    expect(page.locator("#capabilities")).to_contain_text("native target")
    run('راوړه ليک\nوليکه(ليک.پښتو_شمېرې("42"))', "۴۲")
    page.click("#capabilities summary")
    expect(page.locator("#capabilities")).to_contain_text("Shared")
    run("وليکه(نام)", "J1001")
    expect(page.locator("#capabilities")).to_be_hidden()
    page.click("#jump")
    expect(code).to_be_focused()
    for src, expected in [
        ("وليکه(1 / 0)", "J5002"),
        ("تر څو سم\n    a = 1", "J6501"),
        ("تم_شه(1)", "J6502"),
        ("وليکه(1.25 * 2.0)", "2.5"),
        ('وليکه("J5002")', "J5002"),
    ]:
        run(src, expected)
    expect(page.locator("#state")).to_contain_text("Finished")
    page.click("#inTab")
    page.fill("#stdin", "x" * 65537)
    page.click("#run")
    expect(output).to_contain_text("64 KiB")
    page.click("#inTab")
    page.fill("#stdin", "")
    run(
        'راوړه فايل\nوګوره فايل.وليکه("data.txt"، "abc")\n    کامياب(x)\n        وليکه(x)\n    غلطي(e)\n        وليکه(e)',
        "3",
    )
    page.click("#fileTab")
    expect(page.locator("#generated")).to_contain_text("data.txt")
    page.click("#add")
    page.fill("#filename", "../test.txt")
    page.click("#newFile .primary")
    expect(page.locator("#fileError")).not_to_be_empty()
    page.fill("#filename", "demo.txt")
    page.click("#newFile .primary")
    edit("Jaba test")
    page.locator("#tabs button").first.click()
    run(
        'وګوره فايل_ولوله("demo.txt")\n    کامياب(x)\n        وليکه(x)\n    غلطي(e)\n        وليکه(e)',
        "Jaba test",
    )
    # Direction markers belong to the display only. Preserve joiners and marks.
    points = [0x061C, 0x200E, 0x200F, *range(0x202A, 0x202F), *range(0x2066, 0x206A)]
    marked = "# پښتو حَسن \u200c\u200d " + "".join(map(chr, points))
    edit(marked)
    markers = code.locator(".jaba-direction")
    expect(markers).to_have_text([f"U+{point:04X}" for point in points])
    for index, point in enumerate(points):
        expect(markers.nth(index)).to_have_accessible_name(
            f"Text direction control U+{point:04X}"
        )
    code.press("Control+a")
    code.press("Control+c")
    code.press("Backspace")
    expect(markers).to_have_count(0)
    code.press("Control+v")
    expect(markers).to_have_count(len(points))
    with page.expect_download() as marked_download:
        page.click("#download")
    assert marked_download.value.path().read_bytes() == marked.encode()
    common = Path(__file__).with_name("editor-input.jaba")
    run(common.read_text(), "سلام پښتو حَسن 👋\n19")
    with page.expect_download() as fixture_download:
        page.click("#download")
    assert fixture_download.value.path().read_bytes() == common.read_bytes()
    src = 'نوم = "پښتو"\nوليکه("سلام {نوم}")\n'
    run(src, "سلام پښتو")
    with page.expect_download() as download:
        page.click("#download")
    assert download.value.suggested_filename == "main.jaba"
    download.value.save_as(target)
    assert target.read_bytes() == src.encode(), target.read_bytes()
    page.click("#clear")
    expect(output).to_be_empty()
    page.select_option("#lesson", "school")
    expect(output).to_have_text("18\n20")
    page.click("#native")
    with page.expect_download() as download:
        page.click("#zip")
    download.value.save_as(target.with_suffix(".zip"))
    page.keyboard.press("Escape")
    # Import is preview-only until the explicit save. Keep the original lesson.
    import io
    import zipfile

    bundle = target.with_suffix(".zip")
    original = page.evaluate("JSON.stringify(localStorage)")
    original_code = code.inner_text()
    for payload, message in [(b"\xff", "UTF-8"), (b"x" * 65536, "would exceed")]:
        page.set_input_files("#upload", {"name": "extra.txt", "mimeType": "text/plain", "buffer": payload})
        expect(page.locator("#toast")).to_contain_text(message)
        assert code.inner_text() == original_code
        assert page.evaluate("JSON.stringify(localStorage)") == original
    page.click("#projects")
    page.set_input_files("#bundle", bundle)
    expect(page.locator("#preview")).to_contain_text("حساب.jaba")
    page.click("#cancelImport")
    assert page.evaluate("JSON.stringify(localStorage)") == original
    with zipfile.ZipFile(bundle) as archive:
        valid = [(name, archive.read(name)) for name in archive.namelist()]
    for damaged in (bundle.read_bytes()[:-1], b"not a ZIP", b"x" * 196609):
        page.set_input_files("#bundle", {"name": "bad.zip", "mimeType": "application/zip", "buffer": damaged})
        expect(page.locator("#projectMessage")).to_contain_text("Cannot import")
        expect(page.locator("#saveProject")).to_be_disabled()
        assert code.inner_text() == original_code
        assert page.evaluate("JSON.stringify(localStorage)") == original
        page.click("#cancelImport")
    for bad in [[("practice/src/../outside.jaba", b"x")],
                [("practice/src/Main.jaba", b"x")],
                [("practice/big.txt", b"x" * 65537)],
                [("practice/a.txt", b"\xff")],
                [("practice/src/e\u0301.jaba", b"x")],
                [("practice/" + str(i) + ".txt", b"") for i in range(33)]]:
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for filename, data in valid + bad:
                archive.writestr(filename, data)
        page.set_input_files("#bundle", {"name": "bad.zip", "mimeType": "application/zip",
                                       "buffer": buf.getvalue()})
        expect(page.locator("#projectMessage")).to_contain_text("Cannot import")
        expect(page.locator("#saveProject")).to_be_disabled()
        page.click("#cancelImport")
        assert page.evaluate("JSON.stringify(localStorage)") == original
    page.set_input_files("#bundle", bundle)
    expect(page.locator("#preview")).to_contain_text("main.jaba")
    page.fill("#projectName", "زما ټولګی")
    page.click("#saveProject")
    expect(page.locator("#topic")).to_have_text("زما ټولګی")
    page.click("#run")
    expect(output).to_have_text("18\n20")
    page.click("#add")
    page.fill("#filename", "notes/نمرې.txt")
    page.click("#newFile .primary")
    expect(page.locator("#complete")).to_be_disabled()
    edit("walika")
    code.press("Control+Space")
    expect(popup).to_be_hidden()
    edit("یادښت ۸۰")
    expect(page.locator("#saved")).to_have_text("Saved locally")
    page.reload()
    expect(page.locator("#tabs")).to_contain_text("notes/نمرې.txt")
    page.click("#native")
    with page.expect_download() as new_zip:
        page.click("#zip")
    with zipfile.ZipFile(new_zip.value.path()) as archive:
        assert archive.read("practice/notes/نمرې.txt").decode() == "یادښت ۸۰"
        assert all(archive.read(name) == data for name, data in valid)
    page.keyboard.press("Escape")
    other = page.context.new_page()
    other.on("pageerror", lambda exc: failures.append(str(exc)))
    other.goto(page.url)
    expect(other.locator("#topic")).to_have_text("زما ټولګی")
    edit('وليکه("first")')
    expect(page.locator("#saved")).to_have_text("Saved locally")
    second = other.locator("#code .cm-content")
    second.click()
    second.press("Control+a")
    other.keyboard.insert_text('وليکه("second")')
    expect(other.locator("#topic")).to_contain_text("recovered")
    expect(other.locator("#saved")).to_have_text("Saved locally")
    assert page.url != other.url
    page.reload()
    other.reload()
    expect(code).to_contain_text("first")
    expect(second).to_contain_text("second")
    other.close()
    page.select_option("#lesson", "school")
    expect(output).to_have_text("18\n20")
    page.select_option("#lesson", "blank")
    page.on("dialog", lambda dialog: dialog.accept())
    page.set_input_files("#upload", target)
    expect(code).to_contain_text("پښتو")
    page.click("#run")
    expect(output).to_have_text("سلام پښتو")
    page.click("#theme")
    for width in (320, 360, 768, 1280):
        page.set_viewport_size({"width": width, "height": 820})
        assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"), width
    assert not failures, failures
    browser.close()
    server.shutdown()
print(
    "15 lessons, ROMAN input, diagnostics, fixes, completions, breakpoints, callers, commands, stop, file handling, project ZIP, UTF-8 download and four widths passed"
)
