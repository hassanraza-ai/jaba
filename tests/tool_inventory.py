"""Report actual Lite prerequisites on a prepared builder, without home paths."""
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys


def read(*args):
    return subprocess.check_output(args, text=True, timeout=20).strip()


def report(driver):
    driver = Path(driver)
    details = dict(host=platform.system(), cpu=platform.machine(), driver=read(driver, "--version").splitlines()[0],
                   target=read(driver, "-dumpmachine"), driver_bytes=driver.stat().st_size)
    if sys.platform == "darwin":
        sdk = Path(read("xcrun", "--show-sdk-path"))
        details["sdk"] = read("xcrun", "--show-sdk-version")
        linker = Path(read("xcrun", "--find", "ld"))
        header, library = sdk/"usr/include/stdio.h", sdk/"usr/lib/libSystem.tbd"
    elif sys.platform == "win32":
        def locate(var, name):
            return next(Path(p)/name for p in os.environ[var].split(os.pathsep)
                        if p and (Path(p)/name).is_file())
        details["sdk"] = os.environ.get("WindowsSDKVersion", "").strip("\\")
        linker = Path(shutil.which("link.exe"))
        header, library = locate("INCLUDE", "stdio.h"), locate("LIB", "ucrt.lib")
        details["msvc_bytes"] = locate("LIB", "msvcrt.lib").stat().st_size
    else:
        linker = Path(shutil.which("ld"))
        header, library = Path("/usr/include/stdio.h"), Path(read(driver, "-print-file-name=libc.so"))
        details["sdk"] = read("dpkg-query", "-W", "-f=${Version}", "libc6-dev")
    for item in (linker, header, library):
        details[item.name] = item.stat().st_size
    print("Lite input bytes", json.dumps(details, sort_keys=True), flush=True)
