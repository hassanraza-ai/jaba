"""Batch a cancellation behind a real document analysis and verify recovery."""

import json
import subprocess
import sys
from pathlib import Path
import tempfile


def frame(method, params, number=None):
    packet = {"jsonrpc": "2.0", "method": method, "params": params}
    if number is not None:
        packet["id"] = number
    data = json.dumps(packet, ensure_ascii=False).encode()
    return f"Content-Length: {len(data)}\r\n\r\n".encode() + data


with tempfile.TemporaryDirectory(prefix="ژبه ") as tmp:
    td = {"uri": (Path(tmp) / "example.jaba").as_uri()}
    messages = [
        frame("initialize", {}, 1),
        frame(
            "textDocument/didOpen",
            {"textDocument": dict(td, version=1, text="وليکه(1)\n" * 5000)},
        ),
        frame(
            "textDocument/completion",
            {"textDocument": td, "position": {"line": 0, "character": 0}},
            2,
        ),
        frame("$/cancelRequest", {"id": 2}),
        frame(
            "textDocument/didChange",
            {
                "textDocument": dict(td, version=2),
                "contentChanges": [{"text": "نوم = 1"}],
            },
        ),
        frame("textDocument/documentSymbol", {"textDocument": td}, 3),
        frame("shutdown", {}, 4),
        frame("exit", {}),
    ]
    buf = subprocess.check_output(
        [sys.argv[1], "khidmatgar"], input=b"".join(messages), timeout=30
    )
    responses = {}
    while buf:
        header, payload = buf.split(b"\r\n\r\n", 1)
        n = int(header.split(b":")[1])
        item = json.loads(payload[:n])
        buf = payload[n:]
        if "id" in item:
            responses[item["id"]] = item
    assert responses[2]["error"]["code"] == -32800
    assert responses[3]["result"][0]["name"] == "نوم"
print("Queued request cancelled and subsequent edit analyzed")
