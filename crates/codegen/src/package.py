# Generated package implementation. The compiler prepends values.py.
import ctypes as _c
import json as _json
from pathlib import Path as _Path

_version()
_root = _Path(__file__).resolve().parent
_api = _json.loads((_root / "jaba.json").read_text(encoding="utf-8"))
if _api["abi"] != 1:
    raise ImportError("Unsupported Jaba ABI")
_name = {"win32":"jaba.dll", "darwin":"libjaba.dylib"}.get(sys.platform, "libjaba.so")
_lib = _c.CDLL(str(_root / _name))


class _Slot(_c.Structure):
    _fields_ = [("tag", _c.c_int64), ("number", _c.c_int64),
                ("data", _c.c_void_p), ("length", _c.c_size_t)]


_release = _lib.jaba_v1_release
_release.argtypes = [_c.POINTER(_Slot)]
_release.restype = None


def _encode(tag, x, keep):
    value = _value(tag, x)
    if tag in (1, 2, 8):
        return _Slot(tag, value, None, 0)
    buf = (_c.create_string_buffer(value) if tag == 4 else
           (_c.c_int64 * len(value))(*value))
    keep.append(buf)
    return _Slot(tag, 0, _c.addressof(buf), len(value))


def _decode(slot):
    if slot.tag == 0:
        return None
    if slot.tag == 1:
        return slot.number
    if slot.tag == 2:
        return bool(slot.number)
    if slot.tag == 8:
        return _decimal(slot.number)
    if slot.tag == 4:
        return _c.string_at(slot.data, slot.length).decode("utf-8") if slot.length else ""
    if slot.tag == 5:
        return _c.cast(slot.data, _c.POINTER(_c.c_int64))[:slot.length] if slot.length else []
    raise RuntimeError("invalid native result")


def _wrap(item):
    call = getattr(_lib, item["symbol"])
    call.argtypes = [_c.POINTER(_Slot), _c.c_size_t, _c.POINTER(_Slot)]
    call.restype = _c.c_int32

    def invoke(*args):
        if len(args) != len(item["params"]):
            raise TypeError(f"{item['name']} expects {len(item['params'])} arguments")
        keep = []
        slots = (_Slot * len(args))(*[_encode(tag, arg, keep)
                                      for tag, arg in zip(item["params"], args)])
        result = _Slot()
        status = call(slots, len(args), _c.byref(result))
        try:
            if status == 11:
                return None
            if status == 10:
                raise ValueError(_decode(result))
            if status or result.tag != item["result"]:
                raise RuntimeError(f"{item['name']} — Jaba status {status}")
            return _decode(result)
        finally:
            _release(_c.byref(result))

    invoke.__name__ = item["name"]
    return invoke


functions = {f["name"]: _wrap(f) for f in _api["functions"]}
