# Compiler and target evaluations

[Roadmap](roadmap.md) · [Compiler policy](compiler.md) · [Ecosystem review](v0.6.md)

**Evaluated.** Retain the Rust compiler and C17 backend. Run these experiments separately from the production compiler. Keep new dependencies out of a normal workspace build. An evaluation can recommend deferral. A backend with incomplete semantics cannot replace the current path.

- [x] **Evaluated · F1** — Compare C17, direct LLVM and Cranelift on the same checked arithmetic functions. Verify results and overflow in a common calling convention. Include a rejection for unsupported operations. Measure generation, object size and native execution separately. Compare a real CLI build with the probes and identify unfair comparisons.
- [x] **Evaluated · F2** — Rebuild after editing one function, changing its dependencies and inserting a previously unseen error. Check incremental work against clean compilation. Identify the inputs needed to avoid stale outputs.
- [x] **Evaluated · F3** — Evaluate browser, Android and bare-metal targets after independent desktop testing. Confirm actual execution, the scope of runtime dependencies and the remaining host-specific requirements. Avoid claiming device support from object generation alone.
- [x] **Evaluated · F4** — Assess compiler dependencies and language expressiveness for self-hosting. Exercise a compiler component in Jaba. Identify blockers to a complete bootstrap and state the adoption decision.

Use the native conformance runs as the baseline. Record the specimen, host, tools, limits, commands and measurements for reproducibility. No experimental backend, public release or site deployment is enabled by this review.

## Reproduce the experiments

On Ubuntu 24.04 x86-64 install Clang 18, build-essential, Python 3 with venv and rustup. From the repository root run the following commands. The [study crate](../evaluation/backends/Cargo.toml) has a separate lockfile. Neither the emulator nor Cranelift enters a normal Jaba build.

```sh
python3 -m venv /tmp/jaba-evaluation
. /tmp/jaba-evaluation/bin/activate
pip install unicorn==2.1.4 pyelftools==0.33
scripts/evaluate.sh
```

## F1 · Keep the native C17 backend

The [experiment](../evaluation/backends/src/main.rs) uses Jaba's scanner, parser, checker and verified IR. The [kernel](../evaluation/backends/kernel.jaba) computes `7*x + (y-3)` in signed 64-bit steps. Each path returned the correct value or status 5001 with untouched output for all 1,564 seeded and boundary inputs. All three experimental paths rejected division. They accept just one straight-line two-argument integer function.

| Path | Median build (ms) | Bytes | Median CPU ns/call |
| --- | ---: | ---: | ---: |
| C17 via Clang | 47.806 | 976 | 1.929 |
| LLVM IR via Clang | 44.210 | 624 | 1.726 |
| Cranelift 0.119.1 | 3.814 | 680 | 2.831 |
| Production shared library | 821.213 | 543552 | 197.135 |

The [driver](../evaluation/backends/driver.c) timed seven million-call rounds after one warm-up. The [harness](../evaluation/backends/study.py) took five process-to-object samples with warm tools and three complete CLI library builds. Clang 18.1.3 at `-O2` launches separately. Cranelift uses the host ISA and runs inside the study process. Production includes runtime linking and the public tagged ABI with value release. Its last row measures a different boundary. Timings vary with host load. The study compiler was built on Debian x86-64 with Rust 1.88 and run alongside the Ubuntu compiler in an Ubuntu 24.04 container.

Cranelift warrants further measurements on short builds. None of the prototypes implements the full control flow, diagnostics, foreign calls, ownership or cleanup paths. A switch requires the [native matrix](../tests/native.py), memory checks and real project benchmarks on each host.

## F2 · Defer persistent object caching

The [two-function prototype](../evaluation/backends/incremental.py) checks the whole program before reuse. It compares the exact generated C and compiler flags in one process, then relinks. Five trials gave these median wall times in milliseconds. The clean column rebuilds the same two objects.

| Edit | Recompiled | Cached | Clean |
| --- | ---: | ---: | ---: |
| Initial | 2 | 156.327 | 140.844 |
| Unchanged | 0 | 59.917 | 139.795 |
| Second function body | 1 | 99.809 | 170.257 |
| Constant used by first function | 1 | 101.521 | 145.500 |
| Revert both | 0 | 56.400 | 155.016 |

All outputs matched clean builds and the production CLI. An unknown name produced J1001, no executable and no new cache entry. Persistent reuse needs versioned compiler and runtime identities, full dependency and lockfile tracking, target, SDK, headers, tool versions, flags and atomic publication. Measure storage cost and cross-module invalidation before shipping.

## F3 · Keep the browser sandbox and defer native device support

The [independent desktop tests](v0.5.md) preceded these experiments. The [browser sandbox](v0.6.md#e3-evidence) executes a checked subset inside a bounded WebAssembly worker with no host imports. The [hosted browser run](https://github.com/hassanraza-ai/jaba/actions/runs/52585984859) covers local download and native replay. Keep the sandbox for lessons. Native I/O and system libraries remain outside its scope.

Clang cross-compiled [one checked addition](../evaluation/backends/portable.jaba) via LLVM for Android API 24 AArch64 and Thumb Cortex-M4. The [emulator](../evaluation/backends/targets.py) executed 28 and 36 bytes of text respectively with no text relocations. Both passed 1,006 inputs, including overflow and output preservation. The host supplies registers, stack and memory. These runs establish instruction-level behavior only. Android still needs NDK linking, application lifecycle and OS testing. A board needs startup code, interrupt and memory layouts, allocation and fault policies. Neither target has passed the standard library or hardware suite.

## F4 · Keep Rust for the compiler

The [Jaba compiler component](../evaluation/bootstrap/src/main.jaba) takes one space-separated expression of up to 63 tokens. It recursively splits at the rightmost operator of lowest precedence, validates integer tokens and emits C17 with checked helpers. Only parsed numbers and fixed operations enter generated source. It supports `جمع`, `منفي`, `ضرب`, their symbols and negative integer literals. It has no parentheses, variables or statements. For example, from a checkout with the release compiler on PATH run the following commands.

```sh
cd evaluation/bootstrap
jaba jor kra --release -o /tmp/jaba-expression
/tmp/jaba-expression '2 جمع 3 ضرب 4' > /tmp/expression.c
clang-18 -std=c17 /tmp/expression.c -o /tmp/expression
/tmp/expression
```

Expect 14. The [comparison](../evaluation/bootstrap/compare.py) passed in debug and release. Eight results matched the native compiler, including Pashto digits, subtraction order, minimum integer and a 32-operand expression. Three overflows returned status 3 with no value where the production compiler reports J5001. Twelve malformed, out-of-range or unsupported invocations failed before emitting C.

Recursive functions, borrowed arrays and checked outcomes work for this parser. Representing arbitrary syntax trees and typed blocks would need richer collections or a measured alternative to arrays of records. The [scanner](../crates/source/Cargo.toml) depends on pinned Unicode identifier and normalization data. The [package resolver](../crates/project/Cargo.toml) needs structured manifest edits, semantic versions and lockfile integrity. The [driver](../crates/jaba/Cargo.toml) still depends on Rust code generation, process management and the native runtime. Replacing these pieces also requires equivalent diagnostics, source positions, cleanup and deterministic builds.

Defer a full bootstrap until a compiler built by the Rust stage can compile its own source. Compare the next two stages' normalized output, diagnostics, memory use and complete conformance runs on each supported desktop. Keep a reproducible Rust bootstrap available until that comparison succeeds.

## Independent verification

The [Ubuntu workflow](https://github.com/hassanraza-ai/jaba/actions/runs/52589530085) built both workspaces from their lockfiles and passed F1–F4, including the two modes of the expression compiler. The [installed v0.6 compiler](v0.6.md#e6-installed-review) also built the optimized expression compiler. Valgrind passed a valid expression and an invalid integer. The valid output compiled with Clang and printed 14. The invalid case emitted a diagnostic and left the C stream empty.
