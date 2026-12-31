"""Fixed inputs are validated by the benchmark runner."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys


def loop(x):
    for _ in range(10000):
        x = (x * 17 + 3) % 1000003
    return x


def request(line):
    if "|" in line:
        return len(line.split("|")[1])
    n = int(line)
    if n == 0:
        return 0
    if n < 2000:
        return loop(n)
    if n < 3000:
        items = [(i * 37 + n) % 101 for i in range(1024)]
        items.reverse()
        return sum(i*x for i, x in enumerate(items, 1))
    if n == 3000:
        return sum(map(int, Path("scores.txt").read_text().splitlines()))
    if n < 5000:
        with ThreadPoolExecutor(4) as pool:
            return sum(pool.map(loop, range(n, n+4)))
    pupils = []
    for row in Path("school.txt").read_text().splitlines():
        number, name, mark = row.split(",")
        pupils.append((int(number), name, int(mark)))
    graded = absent = missing = total = 0
    for _, _, mark in pupils:
        if mark == -1:
            absent += 1
        elif mark == -2:
            missing += 1
        else:
            graded += 1
            total += mark
    return f"{graded} {absent} {missing} {total}"


for row in sys.stdin:
    print(request(row.rstrip("\n")), flush=True)
