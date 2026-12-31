"""An untimed GTK window. The adjacent compiled Jaba program owns file I/O."""
from pathlib import Path
import subprocess
import sys
import tempfile

import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Gdk, Gtk


def backend(*args):
    exe = Path(__file__).resolve().with_name("text")
    result = subprocess.run([exe, *args], timeout=10, capture_output=True)
    # وليکه always adds exactly one LF. Keep every byte of the original.
    value = result.stdout.removesuffix(b"\n").decode("utf-8")
    if result.returncode:
        raise ValueError(value or "د فايل غلطي")
    return value


class Editor:
    def __init__(self, path):
        self.path = path
        if path.is_symlink() or not path.is_file():
            raise ValueError("عادي فايل وټاکه")
        self.original = backend("open", path)
        if "\0" in self.original:
            raise ValueError("د ليک فايل وټاکه")
        self.window = Gtk.Window(title="ژبه — " + path.name)
        self.window.set_default_size(680, 410)
        layout = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        layout.set_border_width(12)
        self.window.add(layout)
        self.view = Gtk.TextView()
        self.view.set_wrap_mode(Gtk.WrapMode.WORD_CHAR)
        self.view.set_direction(Gtk.TextDirection.RTL)
        self.view.set_accepts_tab(False)
        self.view.get_accessible().set_name("ليک")
        self.buffer = self.view.get_buffer()
        self.buffer.set_text(self.original)
        self.buffer.set_modified(False)
        scroll = Gtk.ScrolledWindow()
        scroll.add(self.view)
        layout.pack_start(scroll, True, True, 0)
        self.button = Gtk.Button(label="وساته  ·  Ctrl+S")
        self.button.connect("clicked", self.save)
        layout.pack_start(self.button, False, False, 0)
        self.message = Gtk.Label(label="Tab  ·  Ctrl+S  ·  Esc")
        self.message.set_selectable(False)
        self.message.set_line_wrap(True)
        layout.pack_start(self.message, False, False, 0)
        self.window.connect("key-press-event", self.key)
        self.window.connect("delete-event", self.confirm)
        self.window.connect("destroy", lambda *_: Gtk.main_quit() if Gtk.main_level() else None)
        self.window.show_all()
        self.view.grab_focus()

    def text(self):
        return self.buffer.get_text(*self.buffer.get_bounds(), True)

    def save(self, *_):
        edited = self.text()
        try:
            with tempfile.TemporaryDirectory() as tmp:
                old, new = Path(tmp) / "old", Path(tmp) / "new"
                old.write_bytes(self.original.encode())
                new.write_bytes(edited.encode())
                size = backend("save", self.path, old, new)
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            self.message.set_text("غلطي — " + str(error))
            return
        self.original = edited
        self.buffer.set_modified(False)
        self.message.set_text("خوندي شو — " + size)

    def key(self, window, event):
        if event.state & Gdk.ModifierType.CONTROL_MASK and event.keyval == Gdk.KEY_s:
            self.save()
            return True
        if event.keyval == Gdk.KEY_Escape:
            window.close()
            return True
        return False

    def confirm(self, *_):
        if not self.buffer.get_modified():
            return False
        dialog = Gtk.MessageDialog(transient_for=self.window, modal=True,
                                   message_type=Gtk.MessageType.QUESTION,
                                   buttons=Gtk.ButtonsType.NONE,
                                   text="بدلونونه لرې کړې؟")
        dialog.add_button("واپس", Gtk.ResponseType.CANCEL)
        dialog.add_button("لرې کړه", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        discard = dialog.run() == Gtk.ResponseType.ACCEPT
        dialog.destroy()
        return not discard


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("editor.py FILE")
    if not Gtk.init_check()[0]:
        sys.exit("کړکۍ نشته — GTK 3")
    try:
        editor = Editor(Path(sys.argv[1]))
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        sys.exit(str(error))
    Gtk.main()
