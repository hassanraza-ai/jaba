# The compiler prepends values.py.
import contextlib
import importlib.util
import struct


def _arguments(stream):
    while tag := stream.read(1):
        n, = struct.unpack("<q", stream.read(8))
        if tag == b"\x04":
            yield stream.read(n).decode("utf-8")
        elif tag == b"\x05":
            yield list(struct.unpack(f"<{n}q", stream.read(8*n)))
        elif tag == b"\x08":
            yield _decimal(n)
        elif tag == b"\x02":
            yield bool(n)
        else:
            yield n


def _invoke(path, symbol, result):
    _version()
    args = list(_arguments(sys.stdin.buffer))
    spec = importlib.util.spec_from_file_location("jaba_adapter", path)
    if not spec or not spec.loader:
        raise ImportError(path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    tag = int(result)
    value = _value(tag, getattr(module, symbol)(*args))
    if tag == 4:
        return value
    if tag == 5:
        return struct.pack(f"<{len(value)}q", *value)
    return struct.pack("<q", value)


try:
    with contextlib.redirect_stdout(sys.stderr):
        answer = b"\0" + _invoke(*sys.argv[1:])
except BaseException as exc:
    answer = b"\1" + f"{type(exc).__name__} — {exc}"[:4096].encode("utf-8", "replace")
sys.stdout.buffer.write(answer)
