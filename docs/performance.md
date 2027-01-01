# څومره چټکه ده؟ · How fast is Jaba?

A loop can run quickly while a whole school report still takes time. The report has to open a file, read 256 pupils, build records, distinguish absences from missing marks and calculate the result. Choose the row closest to what your program does.

[What can I build?](status.md#pick-a-project) · [Build from source](development.md) · [Classroom lesson](learn.md)

## Five languages, six requests

Each cell gives the **median / 95th percentile** in microseconds (µs). Lower is faster. The median describes a typical reply. The second number helps you see slower replies. A millisecond is 1,000 µs.

| Request | Jaba | C | Rust | Go | Python |
| --- | ---: | ---: | ---: | ---: | ---: |
| Integer loop | **63.53 / 96.67** | 66.86 / 81.29 | 67.32 / 73.53 | 69.04 / 74.26 | 509.58 / 528.75 |
| Unicode text | **21.53 / 44.66** | 27.13 / 68.58 | 35.59 / 57.28 | 39.81 / 50.96 | 48.49 / 61.06 |
| Array | **88.01 / 115.37** | 8.21 / 32.39 | 32.44 / 40.20 | 32.04 / 37.78 | 113.19 / 129.33 |
| Parse file | **377.68 / 403.05** | 98.86 / 117.52 | 43.74 / 53.06 | 75.07 / 88.77 | 172.76 / 187.36 |
| Four tasks | **501.79 / 527.74** | 156.73 / 170.99 | 142.65 / 158.93 | 89.87 / 113.75 | 2062.55 / 2165.17 |
| School report | **320.32 / 370.67** | 57.21 / 68.35 | 44.45 / 56.84 | 56.98 / 75.77 | 146.46 / 162.25 |

On a narrow screen, scroll across the table to compare the other languages.

**Read the first row twice.** Jaba's median was slightly lower than C's, but C had the lower 95th percentile. For arrays the Jaba median was about 10.7 times C's. For the school report it was about 5.6 times C's. A single loop cannot predict performance across applications.

### What each request does

- **Integer loop** runs 10,000 multiply, add and remainder updates. The runner checks the answer against a separate formula.
- **Unicode text** counts Unicode scalar values in repeated text with Pashto, combining marks, emoji and several digit families. A visible character can span multiple scalars.
- **Array** fills 1,024 elements, reverses them and computes a weighted sum.
- **Parse file** reads and totals 2,048 integer scores from a text file.
- **Four tasks** starts four independent calculations and waits for their sum. Scheduling differs by language.
- **School report** must return `198 34 24 10234`. That is 198 graded pupils, 34 absent, 24 ungraded and 10,234 total marks.

## Where the numbers came from

The extracted Ubuntu development package at revision `bae6de2f466f269c833ed7ed1cb1166db99a2857` ran on an Intel Xeon 6975P-C with four logical CPUs. This measures native development code. The public v0.6.0 download and the browser interpreter have different implementations or revisions.

Each language served requests in a long-lived process. The runner used three warmups, checked every answer and collected 30 samples per case. Timings include pipe transfers, parsing and output. Building and starting the process were timed separately. Jaba used a release build and four workers. The harness kept inputs within the supported arithmetic range.

## Did the compiler changes help?

A separate experiment compared two Jaba compilers with the same runtime archive. The newer compiler skips unnecessary memory management for plain values. When copying a number it can reuse the verified type and load only the value. Overflow, bounds and cancellation checks still run.

In four runs with CPU placement restricted, elapsed time at the median fell by **51.6–61.0% for integer loops**, **30.7–49.9% for four tasks**, **11.9–15.8% for arrays**, **13.1–15.7% for file parsing** and **6.4–10.1% for the school report**. Unicode text took **0.7–6.7% longer**. The directions describe changes from the old compiler, independently of the five-language comparison.

One unrestricted run in reverse compiler order saw array and parsing medians rise by 75.1% and 61.0%. Those increases did not recur in the restricted runs. Their cause is unresolved. Peak memory varied in both directions. The two builds allocated equal total bytes in the mixed memory test. Repeat these checks on a quiet machine before making performance guarantees.

## Reproduce the table

From a checkout containing the measurement record, run this with Python 3.

```sh
python3 benchmarks/table.py plan/quality/payload-host.json
```

To collect a new sample, follow `benchmarks/README.md` in the repository. It lists the Ubuntu dependencies, compiler flags, inputs and timing procedure. Keep the output in a new file. The eight paired runs and memory profiles are linked from `plan/quality/optimization.md`. The next questions are how much time goes into indexing collections, building records and handling Unicode text.
