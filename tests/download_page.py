"""Check the staged download journey without network requests or opening installers."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright, expect

root = Path("dist/pages").resolve()
records = json.loads(Path("scripts/beta-downloads.json").read_text())
assert len(records) == 6
prefix = "downloads/v0.12.0-beta.1/"
base = "https://preview.invalid/jaba/"
if len(sys.argv) == 2:
    packages = Path(sys.argv[1])
    for name, record in records.items():
        target = packages / name
        assert target.stat().st_size == record["bytes"]
        assert hashlib.sha256(target.read_bytes()).hexdigest() == record["sha256"]
    assert (packages / "SHA256SUMS").read_text() == "".join(
        f"{r['sha256']}  {n}\n" for n, r in sorted(records.items()))


def serve(route):
    assert route.request.url.startswith(base)
    path = root / route.request.url.removeprefix(base)
    assert path.is_file() and path.resolve().is_relative_to(root), path
    route.fulfill(path=path)


with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"))
    for width, js in [(360, False), (320, True), (1280, True)]:
        page = browser.new_page(java_script_enabled=js, viewport={"width": width, "height": 820})
        page.route("**/*", serve)
        errors = []
        page.on("pageerror", lambda exc: errors.append(str(exc)))
        page.goto(base + "index.html")
        page.locator('nav a[href="install.html"]').click()
        expect(page.locator('nav [aria-current="page"]')).to_have_text("Install")
        links = page.locator(".file a[download]")
        assert sorted(links.evaluate_all("els => els.map(e => e.getAttribute('href'))")) == [
            prefix + name for name in sorted(records)]
        expect(page.locator(".file a:visible")).to_have_count(6)
        for item in page.locator(".file").all():
            name = item.locator("a").get_attribute("href").removeprefix(prefix)
            expect(item.locator("code")).to_have_text(records[name]["sha256"])
            item.locator("summary").click()
        assert page.evaluate("document.documentElement.scrollWidth") <= width
        if js:
            picker = page.locator("#platform")
            picker.focus()
            page.keyboard.press("ArrowDown")
            expect(page.locator("#windows")).to_be_visible()
            expect(page.locator(".file a:visible")).to_have_count(2)
            for target, count in (("apple", 1), ("intel", 1), ("ubuntu", 2), ("all", 6)):
                picker.select_option(target)
                expect(page.locator(".file a:visible")).to_have_count(count)
                if target != "all":
                    expect(page.locator("#" + target)).to_be_visible()
        else:
            expect(page.locator("#filter")).to_be_hidden()
        for link in page.locator("a").all():
            url = urlsplit(link.get_attribute("href"))
            if not url.scheme and not url.path.startswith(("downloads/", "playground/")):
                target = root / url.path
                assert target.is_file(), target
                if url.fragment:
                    assert f'id="{url.fragment}"' in target.read_text(), url
        assert not errors, errors
        page.close()
    browser.close()
print("Six installer links and hashes, versioned removal links, script-free and keyboard selection passed")
