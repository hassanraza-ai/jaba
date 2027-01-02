"""Download lessons locally, edit a virtual data file and save S7 for native replay."""

from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import shutil
import sys
import threading
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root / "course"))
from lessons import lessons
from practice_exports import EXERCISES

site = root / "dist/playground"
target = Path(sys.argv[1])
if target.exists():
    sys.exit("Choose a new file for S7")


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


with (
    ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=site)) as server,
    sync_playwright() as pw,
):
    threading.Thread(target=server.serve_forever, daemon=True).start()
    engine = os.getenv("PRACTICE_ENGINE", "chromium")
    exe = (os.getenv("CHROMIUM") or shutil.which("chromium")) if engine == "chromium" else None
    browser = getattr(pw, engine).launch(executable_path=exe, headless=True)
    errors = []
    context = browser.new_context()
    book = context.new_page()
    page = context.new_page()
    for tab in (book, page):
        tab.on("pageerror", lambda error: errors.append(str(error)))
        tab.set_default_timeout(10000)
    origin = f"http://127.0.0.1:{server.server_port}/"
    book.goto(origin + "course/")
    expect(book.locator("article")).to_have_count(len(lessons))
    for width in (320, 400, 768, 1280):
        book.set_viewport_size({"width": width, "height": 820})
        assert book.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
    exports = target.with_suffix("")
    exports.mkdir(exist_ok=True)
    page.goto(origin + "#score")
    for index, (key, expected) in enumerate(EXERCISES.items()):
        page.set_viewport_size({"width": 390 if index % 2 else 1280, "height": 840})
        if index:
            page.select_option("#lesson", key)
        expect(page.locator("#output")).to_have_text(expected, timeout=20000)
        page.click("#native")
        with page.expect_download() as archive:
            page.click("#zip")
        archive.value.save_as(exports / (key + ".zip"))
        page.keyboard.press("Escape")
    page.set_viewport_size({"width": 1280, "height": 840})
    page.select_option("#lesson", "blank")
    code = page.locator("#code .cm-content")
    output = page.locator("#output")

    def load(path, name):
        page.click("#projects")
        page.set_input_files("#bundle", path)
        expect(page.locator("#preview")).to_contain_text("main.jaba")
        page.fill("#projectName", name)
        page.click("#saveProject")
        expect(page.locator("#topic")).to_have_text(name)

    def edit(filename, content):
        # Firefox can commit only the deletion for an IME-style multiline
        # insert. Use the editor's plain-text paste handler in every browser.
        code.focus()
        code.press("Control+a")
        code.evaluate("""(element, text) => {
            const data = new DataTransfer();
            data.setData("text/plain", text);
            const paste = new Event("paste", {bubbles: true, cancelable: true});
            Object.defineProperty(paste, "clipboardData", {value: data});
            element.dispatchEvent(paste);
        }""", content)
        # Verify the exact persisted file, including newlines, before running.
        page.wait_for_function("""([file, text]) => {
            const key = "jaba.project.v1." + location.hash.slice(1);
            return JSON.parse(localStorage.getItem(key))?.files[file] === text;
        }""", arg=[filename, content])

    def run(wanted):
        page.click("#run")
        if wanted.startswith("J"):
            expect(output).to_contain_text(wanted)
        else:
            expect(output).to_have_text(wanted)

    for lesson in lessons:
        item = book.locator("#" + lesson.key)
        book.locator(f'nav a[href="#{lesson.key}"]').click()
        item.locator("summary").first.click()
        expect(item.locator("details p")).to_have_text(lesson.hint)
        item.locator("summary").last.click()
        for index, kind in enumerate(("start", "solution")):
            with book.expect_download() as event:
                item.locator("a[download]").nth(index).click()
            file = event.value
            assert file.suggested_filename == f"{lesson.key}-{kind}.zip"
            assert file.path().read_bytes() == (site / "course" / file.suggested_filename).read_bytes()
            load(file.path(), lesson.title + " " + kind)
            if lesson.host != "browser":
                # HTTP takes an address argument. In practice Args is empty.
                run("J6502" if lesson.host == "sqlite" else "پته وليکه")
                expect(page.locator("#capabilities")).to_contain_text("J6502")
                continue
            run(lesson.output if index else lesson.observed)
            if lesson.key != "register" or index:
                continue
            page.click("#jump")
            expect(code).to_be_focused()
            edit("main.jaba", lesson.source(True))
            run("80")
            page.locator("#tabs button", has_text="نمرې.txt").click()
            edit("نمرې.txt", "۰\n۸۰\n۲۰\n")
            page.locator("#tabs button", has_text="main.jaba").click()
            run("100")
            page.click("#native")
            with page.expect_download() as exported:
                page.click("#zip")
            exported.value.save_as(target)
            page.keyboard.press("Escape")
            with ZipFile(target) as archive:
                assert archive.read("practice/نمرې.txt") == "۰\n۸۰\n۲۰\n".encode()
                assert archive.read("practice/src/main.jaba") == lesson.source(True).encode()
            load(target, "نوې نمرې")
            run("100")
            page.reload()
            expect(page.locator("#topic")).to_have_text("نوې نمرې")
            run("100")
        print(lesson.key, lesson.host, "passed", flush=True)
    assert not errors, errors
    print(engine, browser.version, "15 exports, workbook downloads, examples and S7 passed")
    browser.close()
    server.shutdown()
