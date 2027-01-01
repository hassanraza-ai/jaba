# P2 · Backend decision

[Toolchain plan](02-toolchain.md) · [Original experiment](../evaluations.md) · [Measurement code](../../evaluation/backends/p2.py)

**Retain checked C17 on all four native targets.** The Ubuntu Complete experiment changes the C driver and linker. It keeps Jaba's scanner, checker, verified IR, code generation, ownership checks and Rust runtime. Lite continues to use host Clang. Windows and both Mac architectures retain their existing native SDKs. No experimental backend enters production.

## One common arithmetic kernel

I rebuilt the [isolated study](../../evaluation/backends/src/main.rs) with Rust 1.88.0 at [1004769](https://github.com/hassanraza-ai/jaba/commit/10047699a84df0a4ba21835afd17ceb3004317bf). All four paths lower the same [two-argument function](../../evaluation/backends/kernel.jaba) after validation. Each object passed the same [1,564 vectors](../../evaluation/backends/vectors.py) using seed 318. Success returns the expected signed value. On checked overflow the output sentinel must survive and the status must be 5001.

| Experimental path on Ubuntu x86-64 | Median to object, ms | Peak RSS, KiB | Object bytes |
| --- | ---: | ---: | ---: |
| C17 through Ubuntu Clang 18.1.3 | 36.56 | 96,088 | 976 |
| C17 through Zig 0.14.1 cc | 13.97 | 60,616 | 3,448 |
| Direct LLVM IR through Clang 18 | 33.08 | 85,708 | 624 |
| Cranelift 0.119.1 | 2.80 | 5,700 | 680 |

The LLVM and Cranelift paths and the small study C emitter accept one straight-line integer function. Each explicitly rejected the array, division fault, worker and exported API fixtures without creating an object. Those are missing capabilities. Cranelift's fast result here gives no prediction for complete Jaba programs. LLVM still needs an object emitter, linker and platform inputs.

## Production builds

These measurements include the compiler and runtime inventory checks, production lowering and final link. The two kits have byte-identical Jaba executables and Rust archives. The Complete build also checks the driver and its tool tree. Both editions passed every outcome below. Each row uses release builds.

| Fixture | Lite ms | Complete ms | Lite / Complete peak KiB | Lite / Complete binary bytes |
| --- | ---: | ---: | ---: | ---: |
| Index a text array and print مريم | 704.81 | 1,118.70 | 165,284 / 158,180 | 566,880 / 637,936 |
| Divide by zero, J5002 at line 1 and exit 3 | 739.45 | 1,309.27 | 165,348 / 158,024 | 542,928 / 616,216 |
| [Worker task](../../examples/tasks.jaba) prints 54 | 848.77 | 1,303.92 | 165,592 / 158,524 | 687,592 / 723,768 |
| [Shared library](../../examples/bridge/api.jaba) and [C caller](../../examples/bridge/caller.c) | 736.98 | 1,243.38 | 165,944 / 158,024 | 614,936 / 709,696 |

The first Complete library link failed on `--exclude-libs`. A linker version script in the private build directory now restricts exported definitions to Jaba's v1 interface. The comparison checks exactly three API entries plus the provider release symbol, then runs the C caller through 100 rounds including an embedded NUL, empty list failure and output release. Lite keeps the host linker's existing exclusion flag.

## Reproduce

Use an Ubuntu 24.04 x86-64 builder with Rust 1.88, Clang 18, build-essential, binutils, GNU time and Python 3.12. Use the paired folders from the [kit rehearsal](p2-hosts.md). These experiments use trusted local fixtures and load the resulting shared libraries.

```sh
cargo build --release --manifest-path evaluation/backends/Cargo.toml --target-dir evaluation/backends/target --locked
python3 -B evaluation/backends/p2.py "$lite" "$complete"
```

The measurements used an AMD EPYC 9V74 container on a shared host. A warm-up precedes three measured runs per case. Wall time is the median. Peak RSS is the largest GNU time maximum across the measured invocations. It excludes the sum of concurrent memory use. The prototype paths measure object creation only. Production rows measure linked artifacts, excluding validation runs of the generated programs. Filesystem caches, the Zig cache and parallel test load can change timings. No speed claim or extrapolation to another CPU follows. Reconsider a new backend after it passes the rejected cases, P1 and equivalent SDK, debugging and packaging checks on each proposed host.

## P1 checks on the corrected driver

The [Complete inventory](p2-hosts.md#ubuntu-rehearsal-at-1004769) passed these Ubuntu 24.04 x86-64 checks with Clang 18.1.3 for external C callers, Rust 1.88, Valgrind 3.22.0 and Python 3.12.3. Each application was compiled by the new kit. This is maintainer evidence.

| Area | Result |
| --- | --- |
| Projects and ownership | Minimum-version acceptance, J6005 rejection and recovery. Eight ownership rejections. 100 native programs in each build mode and 110 Valgrind checks. |
| Correctness | Seed 80402 passed 240 checked arithmetic pairs, nine faults and six baseline versus optimized comparisons per mode. All 16 portable cleanup checks passed. |
| Shared libraries | C and Rust in both directions in both build modes. Ten foreign memory checks, including eight malformed provider results. Python worker errors, exact values and 200 import rounds. |
| Workers | Seed 80703 passed 12 acknowledged schedules and 65 results repeated 16 times per mode. Task snapshots, early join, fault, timeout and cancellation passed. Four task and ten lock diagnostics, lock stress, 18 channel results repeated three times per mode, UDP cancellation and port reuse passed. |

On Lite the compiler passed formatting and strict Clippy. All 69 workspace tests passed. The default and release modes passed the 16 live-count checks, eight sanitizer pairs, partial initialization, cancellation and C adapter, injected wrong-tag release and seed 80402 comparisons. The Complete kit pins its driver, so the wrapper-based instrumentation applies to Lite only. These checks neither replace independent review nor authorize broader platform claims.

[Hosted compiler evaluations](https://github.com/hassanraza-ai/jaba/actions/runs/53144576648) also passed the original experiment at 1004769. The paired Complete measurements above were run separately.
