"""Build small projects from tables of public standard library calls."""
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()


class Cases:
    def __init__(self, modules):
        self.folder = tempfile.TemporaryDirectory()
        self.root = Path(self.folder.name)
        (self.root / "jaba.toml").write_text(f'''[package]
name = "demo"
version = "0.1.0"
compiler = "{sp.check_output([cli, "--version"], text=True).split()[-1]}"
entry = "src/main.jaba"
''')
        self.entry = self.root / "src/main.jaba"
        self.entry.parent.mkdir()
        self.program = ["راوړه " + m for m in modules.split()]
        self.expected = []

    def add(self, expr, expected, show="x", fail="e"):
        self.program.append(f'''وګوره {expr}
    کامياب(x)
        وليکه({show})
    غلطي(e)
        وليکه({fail})''')
        self.expected.append(str(expected))

    def plain(self, expr, expected):
        self.program.append(f"وليکه({expr})")
        self.expected.append(str(expected))

    def run(self, *args, code=0, stdin="", stderr="", env=None, timeout=40):
        p = sp.run(args, cwd=self.root, capture_output=True, text=True, timeout=timeout,
                   input=stdin, env={**os.environ, **(env or {})})
        assert p.returncode == code and p.stderr == stderr, (p.returncode, p.stdout, p.stderr)
        return p.stdout

    def check(self, out):
        got = out.splitlines()
        assert len(got) == len(self.expected), (got, self.expected)
        for i, (x, y) in enumerate(zip(got, self.expected)):
            assert x == y, (i, self.program[i-len(got)], x, y)

    def build(self, *flags):
        self.entry.write_text("\n".join(self.program) + "\n")
        self.run(cli, "jor", "kra", "-o", "app", *flags)

    def close(self):
        self.folder.cleanup()
