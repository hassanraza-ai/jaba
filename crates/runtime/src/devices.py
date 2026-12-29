"""Optional GTK 3 and SDL 2 providers. Run in a private helper process."""
import json
import sys


def sound(mode, rate, payload):
    import ctypes as c
    import time
    from array import array

    lib = c.CDLL({"win32":"SDL2.dll", "darwin":"libSDL2.dylib"}.get(
        sys.platform, "libSDL2-2.0.so.0"))

    class Spec(c.Structure):
        _fields_ = [("freq", c.c_int), ("format", c.c_uint16),
                    ("channels", c.c_uint8), ("silence", c.c_uint8),
                    ("samples", c.c_uint16), ("padding", c.c_uint16),
                    ("size", c.c_uint32), ("callback", c.c_void_p),
                    ("userdata", c.c_void_p)]

    def function(name, result, *args):
        f = getattr(lib,"SDL_"+name)
        f.argtypes = args
        f.restype = result
        return f

    uint, ptr = c.c_uint32, c.c_void_p
    start = function("Init", c.c_int, uint)
    stop = function("Quit", None)
    opening = function("OpenAudioDevice", uint, c.c_char_p, c.c_int,
                       c.POINTER(Spec), c.POINTER(Spec), c.c_int)
    close = function("CloseAudioDevice", None, uint)
    pause = function("PauseAudioDevice", None, uint, c.c_int)
    queue = function("QueueAudio", c.c_int, uint, ptr, uint)
    queued = function("GetQueuedAudioSize", uint, uint)
    dequeue = function("DequeueAudio", uint, uint, ptr, uint)
    error = function("GetError", c.c_char_p)
    def fail():
        raise RuntimeError(error().decode("utf-8", "replace"))
    capture = mode == "record"
    if start(0x10):
        fail()
    device = 0
    try:
        spec = Spec(rate, 0x8010 if sys.byteorder=="little" else 0x9010, 1, 0, 512)
        device = opening(None, capture, c.byref(spec), None, 0)
        if not device:
            fail()
        if capture:
            pause(device,0)
            while queued(device) < 2 * payload:
                time.sleep(0.005)
            samples = (c.c_int16 * payload)()
            if dequeue(device,samples,c.sizeof(samples)) != c.sizeof(samples):
                fail()
            return list(samples)
        pcm = array("h", payload).tobytes()
        if queue(device,pcm,len(pcm)):
            fail()
        pause(device,0)
        while queued(device):
            time.sleep(0.005)
        time.sleep(512/rate)
        return len(payload)
    finally:
        if device:
            close(device)
        stop()


def form(title, label, choices, ms):
    import gi
    gi.require_version("Gtk", "3.0")
    from gi.repository import Gtk, Gdk, GLib
    if not Gtk.init_check()[0]:
        raise RuntimeError("DISPLAY")
    Gtk.Widget.set_default_direction(Gtk.TextDirection.RTL)
    words = dict(pair.split("=",1) for pair in choices)
    window = Gtk.Window(title=title)
    window.set_default_size(440,210)
    window.set_border_width(18)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL,spacing=10)
    window.add(box)
    box.pack_start(Gtk.Label(label=label,xalign=1),False,False,0)
    entry = Gtk.Entry(max_length=256)
    box.pack_start(entry,False,False,0)
    hint = Gtk.Label(xalign=1)
    box.pack_start(hint,False,False,0)
    button = Gtk.Button(label="سمه ده")
    box.pack_start(button,False,False,0)
    events = []
    result = {"events":events,"value":None}

    def note(event):
        if len(events)<255:
            events.append(event)
        return False

    def submit(*args):
        value = entry.get_text().strip()
        if not value:
            hint.set_text("مهرباني وکړه، نوم وليکه")
            entry.grab_focus()
            return
        result["value"] = value
        events.append("submit "+value)
        window.destroy()

    def key(widget,event):
        if event.keyval == Gdk.KEY_Tab and entry.get_text() in words:
            entry.set_text(words[entry.get_text()])
            entry.set_position(-1)
            note("complete")
            return True
        return note("key "+(Gdk.keyval_name(event.keyval) or "?"))

    def timeout():
        events.append("timeout")
        window.destroy()
        return False

    entry.connect("changed",lambda e:hint.set_text(words.get(e.get_text(),"")))
    entry.connect("key-press-event",key)
    entry.connect("activate",submit)
    button.connect("clicked",submit)
    for widget in (button,entry):
        widget.connect("button-press-event",lambda w,e:note(f"pointer {int(e.x)} {int(e.y)}"))
        widget.connect("focus-in-event",lambda w,e:note("focus"))
    window.connect("size-allocate",lambda w,a:note(f"resize {a.width} {a.height}"))
    window.connect("destroy",lambda *_:Gtk.main_quit())
    GLib.timeout_add(ms,timeout)
    window.show_all()
    entry.grab_focus()
    Gtk.main()
    return result


request = json.load(sys.stdin.buffer)
try:
    reply = form(*request[1:]) if request[0]=="form" else sound(*request)
except Exception as exc:
    label = "کړکۍ نشته — GTK 3" if request[0]=="form" else "د غږ وسيله نشته — SDL 2"
    reply = {"error":label+" — "+str(exc)[:256]}
sys.stdout.buffer.write(json.dumps(reply,ensure_ascii=False).encode("utf-8"))
