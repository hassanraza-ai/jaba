# Class summaries with nullable marks

This optional native project consumes the [school JSON report](../roster/storage/expected.json). The Python adapter uses pandas nullable integers, then excludes only missing marks. It preserves zero. With the four fictional records, expect two graded pupils, one absence, one pending mark, total 80, mean 40 and median 40. With no recorded marks, total is zero and mean and median are JSON null.

## Run from a development checkout on Ubuntu

Use CPython 3.12 and the matching native compiler on PATH. Package installation may need the network. The commands that run the compiled application use local files only.

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r requirements.txt
jaba jor kra --offline -o frames
./frames summary ../roster/storage/expected.json
./frames model
./frames shape
```

The last command deliberately fails with status 1. The checked call `راپور` (rapor) takes JSON text. It rejects more than 10,000 rows or 1 MiB and checks the four fields, unique positive IDs and state before constructing a frame. The checked call `اټکل` (atkal) takes six integer marks and multiplies them by the [model’s fixed weights](https://github.com/microsoft/onnxruntime/blob/main/onnxruntime/python/datasets/mul_1.onnx) 1 through 6 in row order. The CPU model takes a 3 × 2 matrix. Compare 0, 2, 6, 12, 400 and 600 against ordinary arithmetic. This is a demonstration of local inference. It makes no prediction about pupils.

## Dependencies and cleanup

The provider uses pandas, NumPy and ONNX Runtime in the selected virtual environment. See [requirements](requirements.txt) and the installed distributions for full notices. The [checks](../../tests/frames.py) locate the existing `mul_1.onnx` test graph in the installed ONNX Runtime wheel and require its accompanying license notice. No weights, wheel or dataset are copied into Jaba. The school fixture is synthetic. Browser practice cannot run a Python worker. Other desktop hosts are unverified.

Each call runs in a separate worker with a 15-second deadline. Remove your example copy and virtual environment after use. The integration checks use fresh temporary directories, compare with standard Python statistics, and also run with a clean interpreter lacking all optional libraries.
