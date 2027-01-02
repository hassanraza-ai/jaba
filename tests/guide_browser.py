"""Check the installed guide with the network disabled and no local server."""

import os
from pathlib import Path
import shutil
import sys
from playwright.sync_api import sync_playwright, expect

site = Path(sys.argv[1]).resolve()
with sync_playwright() as pw:
    browser = pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM") or shutil.which("chromium")
    )
    page = browser.new_page(offline=True)
    failures = []
    page.on("pageerror", lambda exc: failures.append(str(exc)))
    page.on("requestfailed", lambda request: failures.append(request.url))
    pages = list(site.glob("*.html"))
    root = "https://guide.invalid/"
    files = {root + path.name: path for path in site.iterdir() if path.is_file()}

    def serve(route):
        path = files.get(route.request.url)
        if path is None:
            route.abort()
        else:
            route.fulfill(path=path)

    page.route("**/*", serve)
    for width in (360, 1280):
        page.set_viewport_size({"width": width, "height": 720})
        for path in pages:
            page.goto(root + path.name)
            expect(page.locator("nav [aria-current]")).to_have_count(1)
            assert page.evaluate("document.documentElement.scrollWidth") <= width, path
        page.goto(root + "library.html")
        page.fill("#library-query", "SQLite")
        expect(page.locator("#op-SqlVersion")).to_be_visible()
        page.fill("#library-query", "average")
        expect(page.locator("#op-Mean")).to_be_visible()
        page.fill("#library-query", "awSat")
        expect(page.locator("#op-Mean")).to_be_visible()
        page.fill("#library-query", "no-such-library-name")
        expect(page.locator("#library-count")).to_contain_text("No matches")
        page.goto(root + "library.html#case-Mean")
        expect(page.locator("#case-Mean")).to_have_attribute("open", "")
        page.goto(root + "performance.html")
        first = page.locator("tbody tr").first
        expect(first.locator("td").nth(1)).to_have_text("63.53 / 96.67")
        assert first.locator("td").nth(1).bounding_box()["height"] < 60
        page.goto(root + "status.html")
        expect(page.locator("details p")).to_be_hidden()
        page.locator("summary").press("Enter")
        expect(page.locator("details p")).to_be_visible()
        if width == 360:
            assert page.locator("table").evaluate_all(
                "tables => tables.every(t => t.scrollWidth <= t.clientWidth)"
            )
        page.goto(root + "index.html")
        expect(page.locator('p[lang="ps"]').first).to_have_css("direction", "rtl")
        q = page.locator("#q")
        for term, target in [
            ("shopkeeper", "status"),
            ("95th percentile", "performance"),
            ("J1001", "errors"),
            ("وليکه", "index"),
            ("WALIKA", "input"),
        ]:
            q.fill(term)
            expect(page.locator(f'#results a[href="{target}.html"]')).to_have_count(1)
        q.press("Tab")
        expect(page.locator("#results a").first).to_be_focused()
        page.keyboard.press("Enter")
        expect(page).to_have_url(root + "input.html")
        page.goto(root + "learn.html")
        block = page.locator("pre:has(code.language-jaba)").nth(1)
        button = block.locator("xpath=preceding-sibling::button[1]")
        text = block.locator("code").text_content()
        assert "    " in text
        # Use a test double so the real system clipboard is never touched.
        page.evaluate("""Object.defineProperty(navigator, 'clipboard', {
            value: {writeText: async text => {window.copied = text}},
            configurable: true
        })""")
        button.press("Enter")
        expect(button).to_have_text("Copied")
        assert page.evaluate("window.copied") == text
        page.evaluate(
            "Object.defineProperty(navigator, 'clipboard', {value: undefined})"
        )
        button.press("Enter")
        expect(button).to_have_text("Press Ctrl+C")
        # Selection.toString() omits a final newline in Chromium. Inspect the
        # actual selected text nodes to include that final character as well.
        assert (
            page.evaluate("getSelection().getRangeAt(0).cloneContents().textContent")
            == text
        )
    assert not failures, failures
    browser.close()
    print(
        len(pages),
        "pages at two widths, offline search, keyboard, RTL and copying passed",
    )
