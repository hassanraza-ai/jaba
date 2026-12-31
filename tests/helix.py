"""Smoke-test the Jaba language server in a disposable Helix terminal."""

import fcntl
import os
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time
from pathlib import Path

with tempfile.TemporaryDirectory(prefix="ژبه ") as tmp:
    root = Path(tmp)
    cfg = root / "helix"
    cfg.mkdir()
    shutil.copyfile("editors/helix/languages.toml", cfg / "languages.toml")
    source = root / "زده کړه.jaba"
    source.write_text('کور="حسن"\nوليکه(پور)\n')
    fixture = Path(__file__).with_name("editor-input.jaba").read_bytes()
    with source.open("ab") as f:
        f.write(fixture)
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 36, 130, 0, 0))
    log = root / "hx.log"
    env = dict(
        os.environ,
        TERM="xterm-256color",
        XDG_CONFIG_HOME=tmp,
        XDG_CACHE_HOME=tmp,
        HOME=tmp,
    )

    def wait_for(test):
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            if select.select([master], [], [], 0.1)[0]:
                os.read(master, 65536)
            if test():
                return
        raise AssertionError(
            log.read_text()[-1500:] if log.exists() else "missing Helix log"
        )

    with subprocess.Popen(
        ["hx", "-vvv", "--log", log, source],
        stdin=slave,
        stdout=slave,
        stderr=slave,
        env=env,
        start_new_session=True,
    ) as proc:
        try:
            wait_for(lambda: log.exists() and "J1001" in log.read_text())
            os.write(master, b":format\r")
            wait_for(
                lambda: (
                    "textDocument/formatting" in log.read_text()
                    and "newText" in log.read_text()
                )
            )
            time.sleep(0.2)
            os.write(master, b":wq\r")
            wait_for(lambda: proc.poll() is not None)
            assert (
                source.read_bytes() == 'کور = "حسن"\nوليکه(پور)\n'.encode() + fixture
            ), source.read_text()
        finally:
            if proc.poll() is None:
                proc.kill()
            os.close(master)
            os.close(slave)
print("Helix detected J1001, formatted and saved a mixed-script path")
