"""Reproducible channel and task schedules under an external deadline.

Use a second channel to acknowledge task entry before the parent acts.
A yield or a sleep alone cannot establish that the producer started.
"""
from random import Random
from catalog_cases import Cases
from interop import memory

seed = 80703
rng = Random(seed)
helpers = """کار_وکړه writer(q: چينل, ready: چينل, n: پوره شمېره) -> پوره شمېره
    وګوره ولېږه(ready, n, 5000)
        کامياب(_ok)
            وګوره ولېږه(q, n, 30000)
                کامياب(_sent)
                    واپس ورکړه n
                غلطي(e)
                    که e == "چينل بند دے" نو
                        واپس ورکړه -1
                    واپس ورکړه -2
        غلطي(e)
            واپس ورکړه -3

کار_وکړه reader(q: چينل, ready: چينل, n: پوره شمېره) -> پوره شمېره
    وګوره ولېږه(ready, n, 5000)
        کامياب(_ok)
            وګوره واخله(q, 30000)
                کامياب(v)
                    واپس ورکړه v
                غلطي(e)
                    که e == "چينل بند دے" نو
                        واپس ورکړه -1
                    واپس ورکړه -2
        غلطي(e)
            واپس ورکړه -3

کار_وکړه parent(q: چينل, ready: چينل, n: پوره شمېره) -> پوره شمېره
    child = بې_انتظاره(reader(q, ready, n))
    وګوره انتظار(child)
        کامياب(v)
            واپس ورکړه v
        غلطي(e)
            واپس ورکړه -4
"""
t = Cases("")
t.program += [helpers, "ready = چينل(1)"]
cases = [(action, direction) for direction in ("reader", "writer", "parent")
         for action in ("release", "close", "cancel", "timeout")]
rng.shuffle(cases)
for i, (action, direction) in enumerate(cases):
    q, task = f"q{i}", f"task{i}"
    n = rng.randrange(1000, 9000)
    t.program.append(f"{q} = چينل(1)")
    sending = direction == "writer"
    if sending:
        t.add(f"ولېږه({q}, 42, 0)", "سم")
    t.program.append(f"{task} = بې_انتظاره({direction}({q}, ready, {n}))")
    t.add("واخله(ready, 5000)", n)
    if action == "release":
        # Delayed consumer or producer. The queue must retain its prior state.
        t.program.append("تم_شه(5)")
        if sending:
            t.add(f"واخله({q}, 5000)", 42)
        else:
            t.add(f"ولېږه({q}, {n}, 5000)", "سم")
        t.add(f"انتظار({task})", n)
    elif action == "close":
        t.plain(f"بند_کړه({q})", "سم")
        t.add(f"انتظار({task})", -1)
    elif action == "cancel":
        t.plain(f"لغوه_کړه({task})", "سم")
        t.add(f"انتظار({task})", "کار لغوه شو")
    else:
        t.add(f"انتظار({task}, 2)", "مهلت ختم شو")
    if sending:
        t.add(f"واخله({q}, 0)", n if action == "release" else 42)
    t.add(f"واخله({q}, 0)", "چينل بند دے" if action == "close" else "مهلت ختم شو")
    t.plain(f"بند_کړه({q})", "ناسم" if action == "close" else "سم")

for flags in ([], ["--release"]):
    t.build(*flags)
    for workers in ("1", "2", "4"):
        for trial in range(5):
            t.check(t.run("./app", env={"JABA_WORKERS": workers}, timeout=12))
    t.check(t.run(*memory, "--fair-sched=yes", "./app", env={"JABA_WORKERS": "1"}, timeout=80))
    print("seed", seed, len(cases), "schedules", len(t.expected), "results x 16", flags, flush=True)
t.close()
