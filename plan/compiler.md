# Native compiler

[Plan](../PLAN.md) · [Ownership](ownership.md) · [Language](language.md)

**Agreed.** Produce native executables and check ownership during compilation. Enforce [error handling](errors.md) and provide [detailed Pashto diagnostics](diagnostics.md) by default.

## Proposed pipeline

1. Read UTF-8 source. Track original source spans so diagnostics can highlight the exact spelling the author sees.
2. Parse expressions and statements. Resolve names, check types and identify unhandled outcomes.
3. Represent control flow explicitly. Track moves and live borrows across branches, loops and returns.
4. Reject invalid accesses. Insert cleanup where owned values leave scope, including early exits.
5. Generate machine code and link a native executable.

Keep keyboard suggestions outside the compiler. The same saved file should have the same meaning in every editor.

## Architecture approved for exploration

| Component | Candidate design | How to evaluate it |
| --- | --- | --- |
| Compiler implementation | Rust initially | Trace a Pashto name through parsing, type checking and a diagnostic. |
| Intermediate representation | Jaba's own typed IR with control flow, moves, borrows, cleanup and source locations | Inspect an early return from a protected scope. Ensure the lock releases once. |
| Release builds | LLVM for optimized ahead-of-time native code | Measure build time, binary size, peak memory and runtime. |
| Development builds | Evaluate Cranelift for fast compilation | Compare edit-to-run time and output against the release backend using the same checked IR. |
| Incremental compilation | Cache reusable results by input, target, options and dependencies | Compare a clean build, a private edit and a public signature change. Verify that a clean rebuild gives equivalent behavior. |
| External libraries | Explicit [foreign call interface](interop.md) | Check that the same imported function behaves consistently across backends. |

Apply ownership inference, error checking and cleanup before code generation. Keep the same language semantics across build modes. Evaluate the maintenance cost of two backends before committing to both. Retain C emission as a possible comparison baseline.

## Targets and longer-term goals

Evaluate Linux, Windows and macOS as initial desktop targets. Select one first for the prototype, then verify file handling, linking, mixed-script diagnostics and foreign calls independently on each platform. Investigate WebAssembly, Android and embedded targets later, including which runtime and library features each can support.

Self-hosting is a long-term goal. Once Jaba can express its own compiler, try compiling a Jaba-written compiler with the bootstrap toolchain, then use the resulting compiler to rebuild itself and run the same conformance suite.

## First comparison

Use one program that reads Pashto text, calls a helper and returns early on a missing value. Pair it with an invalid use after an ownership transfer. Compare output, resource cleanup, diagnostic source locations and build timings. Record hardware, compiler versions, target and optimization settings. No benchmark results or backend selections exist yet.
