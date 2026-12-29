"""Exercise file and terminal outcomes in compiled programs with no compiler on PATH."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
examples = Path(__file__).resolve().parents[1] / "examples"
count = 0


def expect(exe, data, want, prefix=False):
    global count
    run = sp.run([exe], input=data, capture_output=True, cwd=exe.parent,
                 env={"PATH": ""}, timeout=10)
    assert run.returncode == 0 and not run.stderr, run
    output = run.stdout.decode()
    assert (output.startswith(want) if prefix else output == want+"\n"), (data, run)
    count += 1


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    for flags in ([], ["--release"]):
        for stem in ["register", "read"]:
            sp.run([cli, "jor", "kra", examples/(stem+".jaba"), *flags,
                    "-o", root/stem], check=True, timeout=30)
        read = root/"read"
        expect(read, b"", "پای")
        expect(read, b"\n", "ليک — ")
        expect(read, "حسن\r\n".encode(), "ليک — حسن")
        expect(read, b"abc", "ليک — abc")
        expect(read, b"x\xff", "ناسم UTF-8، بايټ 1")
        register = root/"register"
        path = root/"register.txt"
        expect(register, b"", "فايل لوستل ناکام شول", prefix=True)
        for text, answer in [
            (b"", "نوم نشته"), (b"\xff", "ناسم UTF-8، بايټ 0"),
            ("عمر\n".encode(),"نوم نشته"),
            ("عمر\r\nحسن\nحسن".encode(),"حسن — 1"),
            ("حسن".encode(),"حسن — 0"),
        ]:
            path.write_bytes(text)
            expect(register, b"", answer)
        path.unlink()
print(count, "terminal and file outcome executions passed")
