"""Optional frame operations and a local model shipped with the provider wheel."""
import json
from pathlib import Path


def summary(payload):
    import pandas as pd

    if len(payload.encode()) > 1024 * 1024:
        raise ValueError("د معلوماتو حد")
    rows = json.loads(payload)
    if type(rows) is not list or len(rows) > 10000:
        raise ValueError("د قطار حد")
    ids = set()
    keys = ["id", "name", "state", "mark"]
    for i, row in enumerate(rows, start=1):
        if type(row) is not dict or set(row) != set(keys):
            raise ValueError(f"ستنې — قطار {i}")
        ident = row["id"]
        if type(ident) is not int or not 0 < ident <= 2**63 - 1 or ident in ids:
            raise ValueError(f"نمبر — قطار {i}")
        ids.add(ident)
        if type(row["name"]) is not str or not row["name"].strip():
            raise ValueError(f"نوم — قطار {i}")
        mark, state = row["mark"], row["state"]
        if state == "حاضر":
            if type(mark) is not int or not 0 <= mark <= 100:
                raise ValueError(f"نمرې — قطار {i}")
        elif state not in ("غيرحاضر", "بې_نمرې") or mark is not None:
            raise ValueError(f"حالت — قطار {i}")

    frame = pd.DataFrame.from_records(rows, columns=keys)
    frame["mark"] = pd.array([r["mark"] for r in rows], dtype="Int64")
    graded = frame["mark"].dropna()
    counts = frame["state"].value_counts()
    result = dict(pupils=len(frame), graded=len(graded), total=int(graded.sum()),
                  absent=int(counts.get("غيرحاضر", 0)), pending=int(counts.get("بې_نمرې", 0)),
                  mean=float(graded.mean()) if len(graded) else None,
                  median=float(graded.median()) if len(graded) else None)
    return json.dumps(result, allow_nan=False, sort_keys=True)


def scale_marks(values):
    import numpy as np
    import onnxruntime as ort
    from onnxruntime.datasets import get_example

    if len(values) != 6 or any(not 0 <= v <= 100 for v in values):
        raise ValueError("اندازه [3, 2] — شپږ نمرې وليکه")
    source = Path(get_example("mul_1.onnx"))
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = opts.inter_op_num_threads = 1
    session = ort.InferenceSession(source.read_bytes(), opts, providers=["CPUExecutionProvider"])
    feature, = session.get_inputs()
    if list(feature.shape) != [3, 2]:
        raise ValueError("د ماډل اندازه [3, 2] وګوره")
    matrix = np.array(values, dtype=np.float32).reshape(3, 2)
    result, = session.run(None, {feature.name: matrix})
    weights = np.arange(1, 7, dtype=np.float32).reshape(3, 2)
    if result.shape != matrix.shape or not np.array_equal(result, matrix * weights):
        raise ValueError("د ماډل ځواب وګوره")
    return [int(x) for x in result.flatten()]
