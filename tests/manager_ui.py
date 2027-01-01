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
from jaba_manager import Manager, tk, kit, invoke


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
    assert "Channel" in details()
    gui.tools[0].focus_force()
    root.update()
    root.event_generate("<Tab>")
    root.update()
    assert gui.tools[1] == root.focus_get()
    # Stop an actual long-running process using only the keyboard.
    gui.submit(lambda: invoke(sys.executable, "-c", "import time; time.sleep(40)", stop=gui.stop),
               lambda _: (_ for _ in ()).throw(AssertionError("Cancellation lost")), cancelable=True)
    root.after(300, lambda: root.event_generate("<Escape>"))
    start = time.monotonic()
    settle()
    assert gui.status.get().startswith("Stopped") and time.monotonic() - start < 10
    gui.check(True)
    settle()
    assert "Native build" in details(), details()
    program = home / "-نوم ' $(touch RAN).jaba"
    program.write_text('وليکه("سلام")', encoding="utf-8")
    with patch.object(gui, "local", return_value="checked") as call:
        gui.view(program)
        root.update()
        view = next(c for c in root.winfo_children() if isinstance(c, tk.Toplevel))
        buttons = view.winfo_children()[-1].winfo_children()
        with patch("jaba_manager.messagebox.askokcancel", return_value=False), patch("desktop_actions.terminal") as terminal:
            for button in buttons:
                button.invoke()
            assert not call.called and not terminal.called
        with patch("jaba_manager.messagebox.askokcancel", return_value=True):
            for button, verb in zip(buttons[:2], ("wagora", "wachalawa")):
                button.invoke()
                settle()
                call.assert_called_with(verb, program, folder=home)
            with patch("desktop_actions.terminal") as terminal:
                buttons[2].invoke()
                terminal.assert_called_once_with(home)
            program.write_text("changed")
            with patch("jaba_manager.messagebox.showerror") as error:
                buttons[0].invoke()
                assert error.called and call.call_count == 2
        view.destroy()
        assert not (home / "RAN").exists()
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
        gui.change("uninstall")
        settle()
        assert not entry.exists() and not gui.choice.get()
    gui.close()
    kit.verify(source)
    print("Tk health, canceled and accepted editor setup, project, private install, repair and failed rollback passed")
