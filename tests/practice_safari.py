"""Loopback-only Safari exercise on a fresh macOS runner with WebDriver enabled."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import threading

from selenium import webdriver
from selenium.webdriver.common.by import By
from selenium.webdriver.safari.service import Service
from selenium.webdriver.support.ui import WebDriverWait


class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def exercise(driver, origin):
    wait = WebDriverWait(driver, 20)

    def find(selector):
        return driver.find_element(By.CSS_SELECTOR, selector)

    def click(selector):
        button = wait.until(lambda _: find(selector) if find(selector).is_displayed()
                            and find(selector).is_enabled() else False, selector)
        button.click()

    def content(selector, expected):
        def matches(_):
            return find(selector).get_attribute("textContent").strip() == expected
        wait.until(matches, f"{selector} should contain {expected}")

    driver.get(origin + "#score")
    content("#output", "حسن — 18")
    assert find("html").get_attribute("lang") == "ps"
    assert find("#state").get_attribute("role") == "status"
    click("#language")
    assert find("html").get_attribute("lang") == "en"
    content("#output", "حسن — 18")
    click("#check")
    wait.until(lambda _: "Check passed" in find("#output").text)
    print("Default lesson, language and check passed", flush=True)
    # Reload after changing the fragment so the editor restores that lesson.
    driver.get(origin + "#blank")
    driver.refresh()
    wait.until(lambda _: find("#lesson").get_attribute("value") == "blank")
    assert find("html").get_attribute("lang") == "en"
    editor = "#code .cm-content"
    click("#words")
    find("#query").send_keys("walika")
    wait.until(lambda _: "وليکه" in find("#choices button").text)
    click("#choices button")
    content(editor, "وليکه")
    click("#order")
    content("#tokens bdi", "وليکه")
    click("#orderView button")
    driver.refresh()
    wait.until(lambda _: "Draft restored" in find("#state").text)
    content(editor, "وليکه")
    click("#language")
    assert find("html").get_attribute("lang") == "ps"
    print("Roman selection, logical order and retained Pashto draft passed", flush=True)


with ThreadingHTTPServer(("127.0.0.1", 0),
                         partial(Quiet, directory=Path("dist/playground"))) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        with webdriver.Safari(service=Service(executable_path="/usr/bin/safaridriver")) as driver:
            print("Safari", driver.capabilities["browserVersion"], flush=True)
            exercise(driver, f"http://127.0.0.1:{server.server_port}/")
    finally:
        server.shutdown()
