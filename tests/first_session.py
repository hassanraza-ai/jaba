"""Time an automated first session using an installed compiler and runtime."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


def exercise(kit, label):
    start = time.monotonic()
    cli = kit / ("bin/jaba.exe" if os.name == "nt" else "bin/jaba")
    with tempfile.TemporaryDirectory(prefix="Jaba ټولګی ") as tmp:
        root = Path(tmp).resolve()
        env = dict(os.environ, HOME=str(root), JABA_CACHE=str(root / "cache"),
                   PATH=str(kit / "bin") + os.pathsep + os.environ["PATH"])
        env.pop("JABA_TOKEN", None)
        env.pop("JABA_DEBUG_PROTOCOL", None)

        def run(*args, cwd=root, data="", status=0):
            proc = subprocess.run([cli, *args], cwd=cwd, input=data, env=env, timeout=65,
                                  capture_output=True, text=True, encoding="utf-8")
            assert proc.returncode == status, (args, proc)
            return proc

        assert (kit / "guide/index.html").is_file()
        assert "راپور.jaba" in (kit / "guide/development.html").read_text(encoding="utf-8")
        run("walika", "salam.jaba", data='walika\t("سلام")\n:save\nyes\n')
        source = root / "salam.jaba"
        assert source.read_text(encoding="utf-8") == 'وليکه("سلام")\n'
        assert run("wachalawa", source).stdout == "سلام\n"
        source.write_text('نوم = "مريم"\nوليکه(نام)\n', encoding="utf-8")
        assert "J1001" in run("wagora", source, status=1).stderr
        source.write_text('نوم = "مريم"\nوليکه(نوم)\n', encoding="utf-8")
        run("wagora", source)
        assert run("wachalawa", source).stdout == "مريم\n"
        greeting = time.monotonic() - start

        # Exercise actual CRLF bytes even when this host normally writes LF.
        crlf = 'walika\t("سلام")\r\n:save\r\nyes\r\n'.encode()
        subprocess.run([cli, "walika", "crlf.jaba"], cwd=root, env=env, input=crlf,
                       capture_output=True, timeout=20, check=True)
        assert (root / "crlf.jaba").read_bytes() == 'وليکه("سلام")\n'.encode()

        project = root / "زما ښوونځے"
        shutil.copytree(kit / "examples/handoff", project)
        run("taza_ka", "--offline", cwd=project)
        flags = ["--offline", "--locked"]
        run("wazmoya", *flags, cwd=project)
        run("jor", "kra", *flags, "--release", "-o", "register", cwd=project)
        exe = project / ("register.exe" if os.name == "nt" else "register")
        expected = "مريم\n18\n"
        output = subprocess.check_output([exe], cwd=project, env=env, encoding="utf-8", timeout=15)
        assert output == expected, output
        debug = run("palatana", *flags, data="b راپور.jaba:8\nc\np کس\ns\nc\n", cwd=project)
        assert "راپور.jaba:8" in debug.stderr and "کس = " in debug.stderr, debug
        assert "مريم" in debug.stderr and "18" in debug.stderr and debug.stdout == expected, debug
        print(f"Scripted first session {label}: greeting and repair {greeting:.2f}s, "
              f"including school build, test and debug {time.monotonic()-start:.2f}s", flush=True)


if __name__ == "__main__":
    exercise(Path(sys.argv[1]).resolve(strict=True), sys.argv[2])
