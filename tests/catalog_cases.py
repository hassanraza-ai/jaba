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
        # This is the minimum project format supported by these fixtures.
        # A distribution label from --version can include a beta suffix.
        (self.root / "jaba.toml").write_text('''[package]
name = "demo"
version = "0.1.0"
compiler = "0.6.0"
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


if __name__ == "__main__":
    # Exercise the same project generator against development and packaged CLIs.
    case = Cases("")
    try:
        case.entry.write_text('وليکه("سلام")\n', encoding="utf-8")
        manifest = case.root / "jaba.toml"
        original = manifest.read_text()
        case.run(cli, "wagora", "--offline")
        manifest.write_text(original.replace('compiler = "0.6.0"', 'compiler = "99.0.0"'))
        result = sp.run([cli, "wagora", "--offline"], cwd=case.root, capture_output=True,
                        text=True, encoding="utf-8", timeout=10)
        assert result.returncode == 2 and "J6005" in result.stderr, result
        manifest.write_text(original)
        case.run(cli, "wagora", "--offline")
        print("Catalog project accepted, incompatible minimum rejected, project recovered")
    finally:
        case.close()
