"""Common Python checks for worker output and native package arguments."""
import sys
from decimal import Decimal


def _version():
    if not (3, 10) <= sys.version_info[:2] < (4, 0):
        raise RuntimeError("Jaba requires Python 3.10+")


def _integer(n):
    if type(n) is not int:
        raise TypeError("expected int")
    if not -(1 << 63) <= n < (1 << 63):
        raise OverflowError("signed 64-bit integer required")
    return n


def _decimal(n):
    sign, digits, _ = Decimal(n).as_tuple()
    return Decimal((sign, digits, -6))


def _value(tag, x):
    if tag == 1:
        return _integer(x)
    if tag == 2 and type(x) is bool:
        return int(x)
    if tag == 8 and type(x) in (int, Decimal):
        d = Decimal(x)
        if not d.is_finite() or (d and not -6 <= d.adjusted() <= 12):
            raise ValueError("expected finite decimal in range")
        a, b = d.as_integer_ratio()
        scaled, remainder = divmod(a * 1000000, b)
        if remainder:
            raise ValueError("decimal has more than six places")
        return _integer(scaled)
    if tag == 4 and type(x) is str:
        data = x.encode("utf-8")
        if len(data) <= 16777216:
            return data
        raise ValueError("text exceeds 16 MiB")
    if tag == 5 and type(x) in (list, tuple, bytes):
        if len(x) > 2097152:
            raise ValueError("integer array exceeds 16 MiB")
        return [_integer(v) for v in x]
    raise TypeError(f"unexpected {type(x).__name__} for Jaba tag {tag}")
