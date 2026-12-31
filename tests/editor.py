"""Use a private X server and GTK's simple IM context. Never touch a real document."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile
import time

repo = Path(__file__).resolve().parents[1]
cli = Path(sys.argv[1]).resolve()
os.environ.update(GDK_BACKEND="x11", GTK_IM_MODULE="gtk-im-context-simple",
                  GSETTINGS_BACKEND="memory", NO_AT_BRIDGE="1")


def pump(predicate, message):
    deadline = time.monotonic() + 4
    while time.monotonic() < deadline:
        while ui.Gtk.events_pending():
            ui.Gtk.main_iteration_do(False)
        if predicate():
            return
        time.sleep(.01)
    raise AssertionError(message)


def keys(*names):
    sp.run(["xdotool", "key", "--delay", "35", *names], check=True, timeout=5)


for flags in ([], ["--release"]):
    with tempfile.TemporaryDirectory(prefix="زما ليک ") as d:
        root = Path(d) / "copy"
        shutil.copytree(repo / "examples/editor", root)
        sp.run([cli, "jor", "kra", "--offline", *flags, "-o", "text"], cwd=root,
               check=True, timeout=60)
        spec = importlib.util.spec_from_file_location("ui", root / "editor.py")
        ui = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(ui)
        from gi.repository import GdkX11
        path = root / "د ټولګي نوم.txt"
        original = "بِې 1۲٣\r\nLatin\n"
        path.write_bytes(original.encode())
        missing = sp.run([sys.executable, root / "editor.py", path], env=dict(os.environ, DISPLAY=""),
                         capture_output=True, text=True, timeout=5)
        assert missing.returncode == 1 and "کړکۍ نشته" in missing.stderr, missing
        assert path.read_bytes() == original.encode()
        editor = ui.Editor(path)
        preedit = []
        editor.view.connect("preedit-changed", lambda _, text: preedit.append(text))
        pump(editor.window.get_mapped, "map")
        xid = editor.window.get_window().get_xid()
        sp.run(["xdotool", "windowfocus", str(xid)], check=True, timeout=5)
        pump(editor.view.has_focus, "initial focus")
        assert editor.text() == original
        keys("Tab")
        pump(editor.button.has_focus, "Tab to save")
        keys("shift+Tab")
        pump(editor.view.has_focus, "Shift Tab to document")
        keys("ctrl+End", "ctrl+shift+u", "0", "6", "7", "e", "Return")
        edited = original + "پ"
        pump(lambda: editor.text() == edited, "commit U+067E")
        assert any(preedit) and editor.buffer.get_modified(), preedit
        keys("ctrl+s")
        pump(lambda: not editor.buffer.get_modified(), "keyboard save")
        assert path.read_bytes() == edited.encode()
        assert ui.backend("open", path) == edited
        editor.buffer.insert_at_cursor("!")
        path.write_bytes(b"other session\n")
        editor.save()
        assert "فايل بدل شو" in editor.message.get_text()
        assert editor.buffer.get_modified() and editor.text() == edited + "!"
        assert path.read_bytes() == b"other session\n"
        editor.window.destroy()
        path.write_bytes(b"\xff")
        try:
            ui.backend("open", path)
        except ValueError:
            pass
        else:
            raise AssertionError("invalid UTF-8 accepted")
        assert path.read_bytes() == b"\xff"
        clip = root / "ټولګی 1.mkv"
        sp.run(["ffmpeg", "-v", "error", "-f", "lavfi", "-i", "color=blue:s=48x32:r=2",
                "-frames:v", "2", "-an", "-c:v", "ffv1", clip], check=True, timeout=10)
        assert json.loads(ui.backend("video", clip))["streams"] == [
            {"codec_name": "ffv1", "width": 48, "height": 32}]
        try:
            ui.backend("video", path)
        except ValueError as error:
            assert "ويډيو" in str(error)
        else:
            raise AssertionError("non-video accepted")
        print("GTK simple IM preedit and commit, focus, UTF-8, conflict and no display passed", flags, flush=True)
