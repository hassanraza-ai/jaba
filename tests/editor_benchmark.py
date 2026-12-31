"""Measure end-to-end LSP latency with an imported 10,000-line project."""

import json
import platform
import subprocess
import sys
import tempfile
import time
from pathlib import Path

cli = Path(sys.argv[1]).resolve()


def message(method, params, number=None):
    data = dict(jsonrpc="2.0", method=method, params=params)
    if number is not None:
        data["id"] = number
    body = json.dumps(data, ensure_ascii=False).encode()
    server.stdin.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
    server.stdin.flush()
    if method == "exit":
        return
    length = int(server.stdout.readline().split(b":")[1])
    assert server.stdout.readline() == b"\r\n"
    reply = json.loads(server.stdout.read(length))
    if number is not None:
        assert reply["id"] == number
        return reply["result"]
    assert reply["method"] == "textDocument/publishDiagnostics"
    assert not reply["params"]["diagnostics"], reply


with tempfile.TemporaryDirectory(prefix="ژبه ") as tmp:
    root = Path(tmp)
    src = root / "src"
    src.mkdir()
    (root / "jaba.toml").write_text(Path("examples/school/jaba.toml").read_text())
    main = src / "main.jaba"
    imports = ""
    calls = ""
    for i in range(19):
        body = f"ښکاره برخه m{i}\nښکاره کار_وکړه f{i}()\n" + ("    وليکه(1)\n" * 498)
        (src / f"m{i}.jaba").write_text(body)
        imports += f"راوړه m{i}\n"
        calls += f"m{i}.f{i}()\n"
    source = imports + calls + "وليکه(1)\n" * 462
    main.write_text(source)
    assert sum(len(p.read_text().splitlines()) for p in src.iterdir()) == 10000
    td = {"uri": main.as_uri()}
    diag = []
    complete = []
    with subprocess.Popen(
        [cli, "khidmatgar"], stdin=subprocess.PIPE, stdout=subprocess.PIPE
    ) as server:
        try:
            message("initialize", {"rootUri": root.as_uri()}, 0)
            message(
                "textDocument/didOpen",
                {"textDocument": dict(td, text=source, version=0)},
            )
            for i in range(1, 106):
                start = time.perf_counter()
                message(
                    "textDocument/didChange",
                    {
                        "textDocument": dict(td, version=i),
                        "contentChanges": [
                            {"text": source.replace("(1)", f"({i})", 1)}
                        ],
                    },
                )
                checked = time.perf_counter()
                result = message(
                    "textDocument/completion",
                    {"textDocument": td, "position": {"line": 499, "character": 3}},
                    i,
                )
                end = time.perf_counter()
                assert any(item["label"] == "وليکه" for item in result)
                if i > 5:
                    diag.append((checked - start) * 1000)
                    complete.append((end - checked) * 1000)
            status = Path(f"/proc/{server.pid}/status")
            for cycle in range(21):
                if cycle in (0, 20) and status.exists():
                    rss = next(
                        line
                        for line in status.read_text().splitlines()
                        if line.startswith("VmRSS:")
                    )
                    print(cycle, "reopens", rss)
                if cycle < 20:
                    message("textDocument/didClose", {"textDocument": td})
                    message(
                        "textDocument/didOpen",
                        {"textDocument": dict(td, text=source, version=1)},
                    )
            message("shutdown", {}, 110)
            message("exit", {})
            server.wait(timeout=5)
        finally:
            if server.poll() is None:
                server.kill()
    print(
        platform.platform(),
        subprocess.check_output([cli, "--version"], text=True).strip(),
    )
    for name, values in [("diagnostics", diag), ("completion", complete)]:
        ordered = sorted(values)
        print(name, "p50 ms", round(ordered[49], 2), "p95 ms", round(ordered[94], 2))
    if "--samples" in sys.argv:
        print(json.dumps({"diagnostics_ms": diag, "completion_ms": complete}))
