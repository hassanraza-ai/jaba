"""Open the installed manager with a display and a provisioned native SDK."""
import os
from pathlib import Path
import sys
import tempfile
import time
from unittest.mock import patch

source = Path(sys.argv[1]).resolve(strict=True)
sys.path.insert(0, str(source / "scripts"))
sys.dont_write_bytecode = True
from jaba_manager import Manager, tk, kit


def settle():
    end = time.monotonic() + 100
    while gui.pending:
        app.update()
        assert time.monotonic() < end
        time.sleep(.03)
    app.update()
    return gui.details.get("1.0", "end").strip()


with tempfile.TemporaryDirectory(prefix="زما درس ") as temp:
    home = Path(temp)
    os.environ.update(HOME=temp, USERPROFILE=temp, LOCALAPPDATA=temp, APPDATA=temp,
                      XDG_CONFIG_HOME=temp, XDG_DATA_HOME=temp)
    # Do not inherit a prepended kit, development checkout or Python environment.
    if os.name != "nt":
        os.environ["PATH"] = "/usr/bin:/bin"
    start = time.monotonic()
    app = tk.Tk()
    gui = Manager(app, source, home / "private")
    initial = settle()
    assert gui.valid and "Runtime" in initial, initial
    gui.check(True)
    result = settle()
    assert "Native build · Passed" in result, result
    with patch("jaba_manager.filedialog.asksaveasfilename", return_value=str(home / "salam")):
        gui.create()
        settle()
    main = home / "salam/src/main.jaba"
    original = main.read_bytes()
    gui.view(main)
    app.update()
    viewer = next(c for c in app.winfo_children() if isinstance(c, tk.Toplevel))
    check, run, terminal = viewer.winfo_children()[-1].winfo_children()
    with patch("jaba_manager.messagebox.askokcancel", return_value=True) as confirm:
        check.invoke()
        checked = settle()
        assert "غلطي" not in gui.status.get(), checked
        run.invoke()
        output = settle()
        assert confirm.call_count == 2 and output == "سلام دنيا", output
    elapsed = time.monotonic() - start
    gui.close()
    assert original == main.read_bytes() and elapsed < 300
    print("GUI native health, project, check and run passed", kit.HOST, f"{elapsed:.2f}s")
