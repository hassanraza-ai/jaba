"""Optional CPython development experiment. Compare one-shot and warm calls."""
from pathlib import Path
import shlex
import statistics
import struct
import subprocess as sp
import sys

import tempfile
import time

root = Path(__file__).resolve().parents[1]
module = root / "examples/bridge/adapter.py"
src = root / "crates/runtime/src"
worker = (src / "values.py").read_text() + "\n" + (src / "worker.py").read_text()
flags = shlex.split(sp.check_output(["python3-config", "--embed", "--cflags", "--ldflags"], text=True))
print(sys.version)
with tempfile.TemporaryDirectory() as folder:
    embed = Path(folder) / "embed"
    sp.run(["cc", "-O2", root / "scripts/python-embed.c", "-o", embed,
            "-Wl,-rpath," + str(Path(sys.base_prefix) / "lib"), *flags], check=True)
    for n in (3, 30000):
        frame = struct.pack("<Bq", 5, n) + struct.pack("<qqq", 12, 15, 12) * (n // 3)
        cold, isolated = [], []
        for _ in range(11):
            start = time.perf_counter()
            sp.check_output([embed, sys.executable, module, str(n), "1"])
            cold.append(time.perf_counter() - start)
            start = time.perf_counter()
            answer = sp.check_output([sys.executable, "-I", "-B", "-c", worker,
                                      module, "class_mean", "8"], input=frame)
            isolated.append(time.perf_counter() - start)
            assert answer == struct.pack("<Bq", 0, 13000000)
        warm = [float(sp.check_output([embed, sys.executable, module, str(n), "100"])) for _ in range(11)]
        print(n, "scores, median ms, embedded cold / embedded warm / worker",
              *(round(statistics.median(group)*1000, 4) for group in (cold,warm,isolated)))
