"""Exercise desktop registration with temporary profiles and literal source paths."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile
import uuid

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import desktop_actions as desktop


def rejects(fn, *args):
    try:
        fn(*args)
    except ValueError:
        return
    raise AssertionError("Unexpectedly accepted a conflict")


def windows(root):
    import winreg as reg
    key = "Software\\JabaTest-" + uuid.uuid4().hex
    with reg.CreateKey(reg.HKEY_CURRENT_USER, key + r"\.jaba") as ext:
        reg.SetValueEx(ext, "", 0, reg.REG_SZ, "Personal.Editor")
    desktop.windows(root, "add", key)
    desktop.windows(root, "add", key)
    with reg.OpenKey(reg.HKEY_CURRENT_USER, key + r"\.jaba", 0, reg.KEY_SET_VALUE) as ext:
        reg.SetValueEx(ext, "", 0, reg.REG_SZ, "Another.Editor")
    rejects(desktop.windows, root / "other", "remove", key)
    desktop.windows(root, "remove", key)
    assert reg.QueryValue(reg.HKEY_CURRENT_USER, key + r"\.jaba") == "Another.Editor"
    for name in (r"\.jaba\OpenWithProgids", r"\.jaba", ""):
        reg.DeleteKey(reg.HKEY_CURRENT_USER, key + name)


def linux(root):
    data = root / "data"
    default = data / "applications/mimeapps.list"
    default.parent.mkdir(parents=True)
    default.write_bytes(b"[Default Applications]\ntext/x-jaba=my.desktop\n")
    launcher = Path(desktop.linux(root, "preview", data))
    assert not launcher.exists()
    desktop.linux(root, "add", data)
    initial = launcher.read_bytes()
    assert b' --open %f' in initial and b'%%' in initial
    if shutil.which("desktop-file-validate"):
        subprocess.run(["desktop-file-validate", launcher], check=True)
    desktop.linux(root, "add", data)
    default.write_bytes(b"[Default Applications]\ntext/x-jaba=other.desktop\n")
    launcher.write_bytes(b"personal")
    rejects(desktop.linux, root, "remove", data)
    rejects(desktop.linux, root, "add", data)
    assert launcher.read_bytes() == b"personal"
    launcher.write_bytes(initial)
    desktop.linux(root, "remove", data)
    assert not launcher.exists() and b"other.desktop" in default.read_bytes()


with tempfile.TemporaryDirectory(prefix="ژبه Jaba ") as folder:
    root = Path(folder)
    if os.name == "nt":
        windows(root)
    elif sys.platform == "linux":
        linux(root / "100% $tools")
    names = ["-فایل.jaba", "نوم's lesson.jaba", "test; touch RAN; #.jaba", "$(touch RAN).jaba"]
    if os.name != "nt":
        names.append('زما "درس".jaba')
    for name in names:
        path = root / name
        path.write_text('وليکه("سلام")', encoding="utf-8")
        assert desktop.source_file(path) == (path, 'وليکه("سلام")')
        if os.name != "nt":
            link = root / "link.jaba"
            link.symlink_to(path)
            rejects(desktop.source_file, link)
            link.unlink()
    assert not (root / "RAN").exists()
    rejects(desktop.source_file, root / "absent.jaba")
    print("Desktop preview, literal filenames and isolated profile passed", sys.platform)
