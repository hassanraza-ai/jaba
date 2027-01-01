"""Optional offline Jaba Manager for a trusted development kit. Requires Tk 8.6+."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tkinter as tk
from tkinter import filedialog, messagebox, ttk
import webbrowser

sys.dont_write_bytecode = True
import kit
from kit_manager import manage


def invoke(cli, *args, folder=None):
    with tempfile.TemporaryDirectory() as temp:
        proc = subprocess.run([cli, *args], cwd=folder or temp, capture_output=True,
                              stdin=subprocess.DEVNULL, timeout=60, encoding="utf-8")
        if proc.returncode and "--json" not in args:
            raise ValueError(proc.stderr.strip() or "غلطي")
        return proc.stdout.strip()


class Manager:
    def __init__(self, window, home, store):
        self.window, self.home, self.store = window, home, store
        self.pool = ThreadPoolExecutor(max_workers=1)
        self.pending = None
        self.valid = False
        self.tools = []
        self.choice = tk.StringVar()
        self.client = tk.StringVar(value="neovim")
        self.title = tk.StringVar(value="Jaba · ژبه")
        self.status = tk.StringVar(value="Ready · تيار")
        window.title("Jaba Manager · ژبه")
        window.minsize(570, 460)
        window.protocol("WM_DELETE_WINDOW", self.close)
        frame = ttk.Frame(window, padding=20)
        frame.pack(fill="both", expand=True)
        frame.columnconfigure(0, weight=1)
        frame.rowconfigure(6, weight=1)
        tk.Label(frame, textvariable=self.title, bg="#12463f", fg="white",
                 font=("TkDefaultFont", 16, "bold"), anchor="w", padx=16, pady=14).grid(
                     row=0, column=0, sticky="ew")
        self.buttons(frame, 1, [
            ("Check · حالت", self.check), ("Build check · جوړ کړه", lambda: self.check(True)),
            ("New project · نوی", self.create), ("Guide · لارښود", self.guide)])
        ttk.Separator(frame).grid(row=2, column=0, sticky="ew")
        ttk.Label(frame, text="Editor · اېډيټر").grid(row=3, column=0, sticky="w", pady=(10, 0))
        self.buttons(frame, 4, [("Connect · ونښلوه", lambda: self.adapter("--connect")),
                                ("Disconnect · لرې کړه", lambda: self.adapter("--disconnect"))],
                     self.client, ("neovim", "helix", "vim"))
        ttk.Label(frame, textvariable=self.status, wraplength=510).grid(row=5, column=0, sticky="w")
        self.details = tk.Text(frame, width=67, height=9, wrap="word", padx=10, pady=10,
                               bg="#f3f8f5", fg="#133b35", relief="flat", state="disabled")
        self.details.grid(row=6, column=0, sticky="nsew", pady=8)
        ttk.Label(frame, text="Private store · شخصي بنډلونه").grid(row=7, column=0, sticky="w")
        self.buttons(frame, 8, [("List · نوملړ", self.list_kits),
                                ("Select · وټاکه", lambda: self.change("select")),
                                ("Rollback · واپس", lambda: self.change("rollback"))],
                     self.choice, ())
        self.buttons(frame, 9, [("Install here · نصب", lambda: self.change("install")),
                                ("Repair copy · سم کړه", lambda: self.change("repair"))])
        self.check()

    def buttons(self, parent, index, buttons, var=None, values=None):
        row = ttk.Frame(parent)
        row.grid(row=index, column=0, sticky="ew", pady=7)
        if var is not None:
            combo = ttk.Combobox(row, textvariable=var, state="readonly", values=values, width=17)
            combo.pack(side="left", fill="x", expand=True, padx=(0, 6))
            if var is self.choice:
                self.selector = combo
        for label, action in buttons:
            btn = ttk.Button(row, text=label, command=action)
            btn.pack(side="left", fill="x", expand=True, padx=(0, 4))
            self.tools.append(btn)

    def write(self, text):
        self.details.configure(state="normal")
        self.details.delete("1.0", "end")
        self.details.insert("1.0", text)
        self.details.configure(state="disabled")

    def submit(self, task, done):
        if self.pending is not None:
            return
        self.status.set("Working… · لږ صبر وکړئ")
        for btn in self.tools:
            btn.state(["disabled"])
        self.pending = self.pool.submit(task)

        def poll():
            if not self.pending.done():
                self.window.after(50, poll)
                return
            result, self.pending = self.pending, None
            try:
                self.status.set("Ready · تيار")
                done(result.result())
            except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
                self.status.set("غلطي · Check the details below")
                self.write(str(exc))
            if self.pending is None:
                for button in self.tools if self.valid else self.tools[:1]:
                    button.state(["!disabled"])

        self.window.after(50, poll)

    def close(self):
        if self.pending:
            return
        self.pool.shutdown(wait=False)
        self.window.destroy()

    def local(self, *args, folder=None):
        return invoke(self.home / kit.CLI, *args, folder=folder)

    def check(self, native=False):
        self.valid = False

        def inspect():
            info = kit.verify(self.home)
            flags = ["--native"] if native else []
            report = json.loads(self.local("halat", "--json", *flags))
            clients = json.loads(self.local("editor", "--json"))["editors"]
            return info, report, clients

        def display(result):
            info, report, clients = result
            self.valid = True
            self.title.set("ژبه    Jaba " + info["id"])
            self.status.set("Checks passed · سم دے" if report["ok"] else "Review setup · حالت وګورئ")
            names = ", ".join(c["id"] for c in clients if c["on_path"]) or "—"
            desktop = ", ".join(c["id"] for c in clients if c.get("desktop_entry") and not c["on_path"]) or "—"
            link = {None: "Not tested", True: "Passed", False: "Failed"}[report["native_build"]]
            self.write(f"This kit · {self.home}\nPATH · {report['path']}\n"
                       f"Runtime · {report['runtime']}    {report['driver']} · {report['driver_found']}\n"
                       f"Native build · {link}\nEditors on PATH · {names}\nDesktop entries only · {desktop}\n" + "\n".join(report["issues"]))

        self.submit(inspect, display)

    def adapter(self, mode):
        client = self.client.get()

        def confirm(preview):
            if messagebox.askokcancel("Jaba", f"{client} {mode}\n{preview}", parent=self.window):
                self.submit(lambda: self.local("editor", client, mode), self.write)

        self.submit(lambda: self.local("editor", client), confirm)

    def create(self):
        dest = filedialog.asksaveasfilename(title="New project folder · نوی", parent=self.window,
                                          initialfile="salam", confirmoverwrite=False)
        if dest:
            path = Path(dest)
            self.submit(lambda: self.local("naway", path.name, folder=path.parent),
                        lambda result: self.write(f"{result}\n{path}\n\njaba wachalawa"))

    def guide(self):
        page = self.home / "guide/index.html"
        if not page.is_file() or not webbrowser.open(page.as_uri()):
            self.write(str(page))

    def list_kits(self):
        def display(state):
            ids = list(state["kits"])
            self.selector.configure(values=ids)
            self.choice.set(state["current"] or "")
            self.write("Private selection applies to kit_manager.py run only.\n"
                       f"Current · {state['current']}\nPrevious · {state['previous']}\n" +
                       "\n".join(ids))

        self.submit(lambda: json.loads(manage(self.store, "list")), display)

    def change(self, action):
        name = self.choice.get()
        # Pin the reviewed inventory across the confirmation dialog.
        digest = None

        def operation(preview):
            nonlocal digest
            if action in ("install", "repair"):
                if preview:
                    digest = kit.digest(self.home / kit.MANIFEST)
                return manage(self.store, action, source=self.home, digest=digest, preview=preview)
            return manage(self.store, action, name=name, preview=preview)

        def confirm(preview):
            if messagebox.askokcancel("Jaba", f"{action} · {self.store}\n{preview}", parent=self.window):
                self.submit(lambda: operation(False), lambda _: self.list_kits())

        self.submit(lambda: operation(True), confirm)


if __name__ == "__main__":
    app = tk.Tk()
    Manager(app, Path(__file__).resolve().parents[1], Path.home() / ".jaba-kits")
    app.mainloop()
