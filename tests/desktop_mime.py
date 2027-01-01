"""Check a trusted local Debian build in an isolated Linux MIME database."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def check(package):
    with tempfile.TemporaryDirectory(prefix="ژبه ") as work:
        root = Path(work)
        env = dict(PATH="/usr/bin:/bin", LANG="C.UTF-8", HOME=work,
                   XDG_DATA_HOME=str(root / "usr/share"), XDG_CONFIG_HOME=work,
                   XDG_DATA_DIRS=str(root / "empty"))
        database = root / "usr/share/mime"
        programs = root / "usr/share/applications"
        programs.mkdir(parents=True)
        default = root / "mimeapps.list"
        default.write_text("[Default Applications]\ntext/plain=personal.desktop\n")
        original = default.read_bytes()
        names = ["-سلام زما.jaba", "نوم ' \".jaba", "test; touch RAN; #.jaba", "$(touch RAN).jaba"]
        sources = [root / name for name in names]
        content = 'وليکه("سلام")\n'.encode()
        for path in sources:
            path.write_bytes(content)

        def run(*args):
            return subprocess.check_output(args, cwd=root, env=env, timeout=45)

        def detect():
            return [run("gio", "info", "-a", "standard::content-type", p)
                    .split(b"standard::content-type: ")[-1].strip() for p in sources]

        baseline = detect()
        assert b"text/x-jaba" not in baseline
        run("dpkg-deb", "--extract", package, root)
        assert not list(programs.iterdir())
        for _ in range(2):
            run("update-mime-database", database)
            assert detect() == [b"text/x-jaba"] * len(sources)
        (database / "packages/io.github.hassanraza_ai.Jaba.xml").unlink()
        run("update-mime-database", database)
        assert detect() == baseline
        assert default.read_bytes() == original and not (root / "RAN").exists()
        assert all(p.read_bytes() == content for p in sources)
        print("GIO recognized four literal filenames and restored the prior types without changing defaults")


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve(strict=True))
