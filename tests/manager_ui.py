"""Real Tk event loop, synthetic dialogs and a disposable user profile."""
from pathlib import Path
import os
import sys
import tempfile
import time
from unittest.mock import patch

source = Path(sys.argv[1]).resolve(strict=True)
sys.dont_write_bytecode = True
sys.path.insert(0, str(source / "scripts"))
from jaba_manager import Manager, tk, kit


def settle():
    end = time.monotonic() + 90
    while gui.pending:
        root.update()
        assert time.monotonic() < end
        time.sleep(.03)
    root.update()


def details():
    return gui.details.get("1.0", "end")


with tempfile.TemporaryDirectory(prefix="ژبه ") as tmp:
    home = Path(tmp)
    os.environ.update(HOME=tmp, XDG_CONFIG_HOME=tmp, APPDATA=tmp, USERPROFILE=tmp, LOCALAPPDATA=tmp)
    store = home / "store"
    root = tk.Tk()
    gui = Manager(root, source, store)
    settle()
    assert "Runtime" in details(), details()
    assert gui.title.get().endswith(kit.verify(source)["id"])
    gui.check(True)
    settle()
    assert "Native build" in details(), details()
    with patch("jaba_manager.messagebox.askokcancel", return_value=False) as cancel:
        gui.adapter("--connect")
        settle()
        assert cancel.called and not list(home.rglob("jaba.lua"))
    with patch("jaba_manager.filedialog.asksaveasfilename", return_value=str(home / "salam")):
        gui.create()
        settle()
        assert (home / "salam/src/main.jaba").exists(), details()
    with patch("jaba_manager.messagebox.askokcancel", return_value=True):
        gui.adapter("--connect")
        settle()
        assert len(list(home.rglob("jaba.lua"))) == 1, details()
        gui.adapter("--disconnect")
        settle()
        assert not list(home.rglob("jaba.lua"))
        gui.change("install")
        settle()
        entry = store / gui.choice.get() / "guide/index.html"
        assert entry.is_file(), details()
        entry.unlink()
        gui.change("repair")
        settle()
        assert entry.is_file(), details()
        gui.change("rollback")
        settle()
        assert "No matching" in details(), details()
    gui.close()
    kit.verify(source)
    print("Tk health, canceled and accepted editor setup, project, private install, repair and failed rollback passed")
