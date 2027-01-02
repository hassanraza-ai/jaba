# Native comparison for Jaba v0.8 development

[Milestone](../plan/v0.8.md) · [Runner](run.py) · [Raw samples](linux.json) · [Full S4 command workload](../tests/slot_metrics.py)

## Reproduce

Use an Ubuntu 24.04 x86-64 development host with Clang 18, Rust 1.88, Go 1.22, Python 3.12, GNU time and the [compiler prerequisites](../docs/development.md). Run from the repository root. The scripts create disposable workspaces, require no Go packages or network service, and leave the source tree unchanged. The second run needs a new output filename.

```sh
cargo build --release --workspace --offline --locked
python3 benchmarks/run.py target/release/jaba
python3 benchmarks/run.py target/release/jaba --samples /tmp/jaba-results.json
python3 benchmarks/table.py /tmp/jaba-results.json
```

Each implementation reads a line, answers once, and flushes. Every measured request is checked against a separately calculated result. A wrong answer stops the run. Inputs are deliberately bounded and valid. The C reader trusts these generated records. Keep arbitrary data out of this benchmark.

| Request | Work per sample |
| --- | --- |
| integer | 10,000 updates of `(17*x+3) % 1000003` with a varying initial value. Check against a closed form. |
| text | Count Unicode scalars after the separator in 240–272 copies of a string with Pashto, a combining mark, a joined emoji and mixed digits. UTF-8 is valid throughout. |
| array | Fill 1,024 elements from the seed, reverse them and compute a position-weighted sum. |
| parse | Open and sum 2,048 LF-delimited ASCII decimal scores, including zeros. |
| tasks | Start four independent 10,000-step calculations, wait for all four and sum their answers. Each runtime uses its own scheduling and startup. |
| school | Read the 256 synthetic S4 rows, construct the class, then report graded, absent, ungraded and total marks. The required answer is `198 34 24 10234`. Jaba uses the actual [record definitions and report calculation](../examples/roster/src/main.jaba). The other implementations encode absence and missing marks as −1 and −2. |

[Clang](work.c) uses C17, -O2, -ftrapv and pthreads. [Rust](work.rs) uses edition 2024, opt-level 2 and overflow checks. [Go](work.go) uses normal optimized builds and GOMAXPROCS=4. [Python](work.py) uses CPython bytecode and four worker threads for concurrent calculation. [Jaba](work.jaba) uses --release and JABA_WORKERS=4. No result or intermediate exceeds the signed 32-bit range. For example, the loop multiply-add stays below 17,000,055 and the weighted sum is at most 52,480,000. Go wraparound and Python arbitrary precision never affect the answers. No unchecked arithmetic flag is passed to Jaba.

## What the measurements mean

The first build starts in an empty output folder. Go gets a private empty build cache, so its first build includes standard library compilation. Host filesystem caches are not flushed. Rebuilds are 30 identical invocations with outputs available. Jaba uses normal one-shot builds. Python's build and size refer to a .pyc file, excluding the interpreter. Native file sizes exclude system libraries. Startup includes launching a fresh process, a zero request and exit, repeated 30 times.

Request times include pipe transfer, parsing, formatting and the reply. A single long-lived process per language handles three warmups followed by 30 timed samples per case. The harness measures a complete request with a monotonic clock. Small differences around pipe latency are hard to interpret. Peak RSS comes from GNU time for this process across all six cases. Tasks include thread or pool setup, and CPU-bound Python threads share the interpreter lock. School measures report generation. Use the separate S4 test for interactive changes and cancellation.

## Observations

Pairs show median / p95. The first build and peak RSS are single observations. These are local measurements on a shared machine. They do not predict other hardware, cold system caches, or performance of unrelated programs.

| Language | First build ms | Rebuild ms | Startup ms | Peak KiB | Artifact bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| C | 120.25 | 115.06 / 279.92 | 0.66 / 1.12 | 2,088 | 16,656 |
| Rust | 373.84 | 325.66 / 638.99 | 0.86 / 2.91 | 2,228 | 3,743,424 |
| Go | 4377.65 | 65.48 / 92.14 | 1.58 / 2.43 | 4,572 | 2,077,251 |
| Python | 29.33 | 26.51 / 89.87 | 35.02 / 49.81 | 13,080 | 2,711 |
| Jaba | 1680.31 | 1583.00 / 1915.57 | 1.52 / 2.21 | 5,484 | 5,718,800 |

| Request (µs) | C | Rust | Go | Python | Jaba |
| --- | ---: | ---: | ---: | ---: | ---: |
| integer | 48.25 / 91.85 | 48.62 / 129.69 | 72.91 / 150.74 | 682.90 / 2523.04 | 262.84 / 356.55 |
| text | 29.23 / 58.55 | 13.70 / 27.66 | 33.45 / 67.62 | 51.33 / 116.83 | 52.78 / 98.82 |
| array | 6.70 / 12.71 | 7.93 / 12.82 | 17.26 / 85.82 | 140.22 / 231.40 | 170.07 / 240.74 |
| parse | 90.00 / 218.03 | 25.84 / 30.09 | 72.52 / 134.63 | 226.42 / 382.27 | 593.61 / 694.19 |
| tasks | 376.79 / 697.72 | 226.93 / 491.81 | 157.77 / 270.36 | 3148.34 / 5885.89 | 1226.40 / 2253.31 |
| school | 46.55 / 149.91 | 29.33 / 107.52 | 71.49 / 123.73 | 210.02 / 840.19 | 477.40 / 711.49 |

The machine exposed five AMD EPYC 9V74 logical CPUs. The [development compiler](https://github.com/hassanraza-ai/jaba/commit/e54b62d7d4c0ea616dc9a8a379682b7fcdd2e8d7) and matching Linux runtime still use the 0.6.0 compatibility identifier. The raw data records version strings, flags, affinity and every timing sample.

On this run the integer request took 263 µs in Jaba and 48 µs in C. Jaba took 477 µs for the school report, compared with 210 µs in Python and 47 µs in C. Parsing, temporary records and repeated native linking deserve separate profiling. The present evidence does not establish C-like speed. Keep checking error output, cancellation and ownership alongside future improvements.

## Isolate a native compiler change

Use two trusted Ubuntu compiler builds with byte-identical adjacent `libjaba_runtime.a` files. Install Valgrind and GNU time. Keep the machine otherwise idle. From a single checkout containing the same workload definitions for both builds, run

```sh
python3 benchmarks/native_profile.py /path/to/old/jaba /path/to/new/jaba --samples /tmp/profile.json
python3 benchmarks/paired.py /path/to/old/jaba /path/to/new/jaba --rounds 300 --samples /tmp/paired.json
```

The [profiler](native_profile.py) captures C size on one untimed build per compiler, then times six fresh output builds apiece in alternating order. Each Callgrind process answers ten identical requests for one workload. Memcheck exercises all six together ten times. Both include process setup and shutdown and verify every result. Shared-host scheduling can affect instruction counts in worker code. Use the [paired runner](paired.py) for wall time per request, including pipe overhead. Repeat with new output paths and reverse argument order to check for bias. Keep build cost, response time, peak process memory and allocation counts separate. See the [native optimization record](../plan/quality/optimization.md).

## P3 paired measurements

Run [p3.py](p3.py) on Ubuntu 24.04 x86-64 with four CPUs, Clang 18, Valgrind, GNU time, Rust, Python 3.12 and four **trusted internal kit directories**. Check the manifest digests against independent build records first. The runner checks file inventories and matches Lite and Complete binaries within each revision. The P2 kits are the baseline. For the candidate, keep the same non-compiler files and replace the compiler and runtime together from a locked workspace release build. Update their hashes, source revision and development kit ID in fresh manifests. Never edit an installed or published kit.

```sh
taskset -c 0-3 python3 -B benchmarks/p3.py \
  --lite dist/p2/candidate-lite dist/p3/after-lite \
  --complete dist/p2/candidate dist/p3/after \
  --output dist/p3/measurements
```

Use a fresh output path. The runner checks the expected two optimized sites in the captured C. It times two campaigns in opposite kit order, with each pair alternating which side runs first. A build starts with empty output paths, ordinary warm filesystem and tool caches, and a new CLI process. The split C object and link steps use the same compiler-generated C for the matching edition pair. They are diagnostic probes. A normal release build invokes its driver in a single step. Zig may reuse an object from its own cache.

The six [original cases](run.py) gain a library request converting 1,000 digits to Pashto and a separate [interactive register](../tests/slot_metrics.py) run covering edits, rollback and reporting. Check every response and the full transcript. Timings exclude profiling. Use two warmups and 30 measured pairs for each build phase, startup, register and per-case peak RSS. Use six warmups and 300 measured pairs per persistent request. RSS, Callgrind and Memcheck use ten repetitions of input zero from the request set or one complete interactive register session. The profile records a single diagnostic count per side and case. See the [P3 plan](../plan/production/03-performance.md) for results and limits.

### Check slot counts and render the tables

Use a separate copy of the release archive with counters enabled. Restore the normal build before running timing tests. The counting link uses Clang and the same archive on both generated programs. This isolates the compiler's choice of operation. Neither timed kit uses counters.

```sh
cargo build --release --locked --offline --workspace --features jaba-runtime/slot-metrics
cp "${CARGO_TARGET_DIR:-target}/release/libjaba_runtime.a" dist/p3/metrics.a
cargo build --release --locked --offline --workspace
taskset -c 0-3 python3 -B benchmarks/p3_slots.py dist/p3/metrics.a \
  --lite dist/p2/candidate-lite dist/p3/after-lite \
  --complete dist/p2/candidate dist/p3/after \
  --output dist/p3/measurements/slots.json
for probe in replay affinity residency; do
  taskset -c 0-3 python3 -B "benchmarks/p3_${probe}.py" \
    --lite dist/p2/candidate-lite dist/p3/after-lite \
    --complete dist/p2/candidate dist/p3/after \
    --samples dist/p3/measurements
done
python3 -B benchmarks/p3_report.py dist/p3/measurements
```

To read the recorded data without building anything, run `python3 -B benchmarks/p3_report.py plan/production/p3`. It validates matching input and C hashes, machine identity, sample counts, kit stability and Memcheck summaries before printing each comparison.
