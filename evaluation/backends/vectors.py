"""Common signed overflow and ABI checks for the backend experiments."""
import ctypes as c
import random


def reference(x, y):
    for n in [x * 7, y - 3, x * 7 + y - 3]:
        if not -(1 << 63) <= n < 1 << 63:
            return 5001, None
    return 0, n


rng = random.Random(318)
edge = [-(1 << 63), -(1 << 62), -3, 0, 3, 5, (1 << 62), (1 << 63) - 1]
samples = [(x, y) for x in edge for y in edge]
for bits in (12, 60, 63):
    samples.extend(
        (rng.randrange(-(2**bits), 2**bits), rng.randrange(-(2**bits), 2**bits))
        for _ in range(500)
    )


def check(lib):
    kernel = c.CDLL(str(lib)).kernel
    kernel.argtypes = [c.c_int64, c.c_int64, c.POINTER(c.c_int64)]
    kernel.restype = c.c_int
    for x, y in samples:
        out = c.c_int64(37)
        code = kernel(x, y, c.byref(out))
        expect, value = reference(x, y)
        assert (code, out.value) == (expect, value if expect == 0 else 37), (
            x,
            y,
            code,
            out.value,
            expect,
        )
