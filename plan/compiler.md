# Native compiler

[Plan](../PLAN.md) · [Ownership](ownership.md) · [Language](language.md)

**Agreed.** Produce native executables and check ownership during compilation. Enforce [error handling](errors.md) and provide [detailed Pashto diagnostics](diagnostics.md) by default.

## v0.1.0 pipeline

1. Read UTF-8 source. Track original source spans so diagnostics can highlight the exact spelling the author sees.
2. Parse expressions and statements. Resolve names, check types and identify unhandled outcomes.
3. Represent control flow explicitly. Track moves and live borrows across branches, loops and returns.
4. Reject invalid accesses. Insert cleanup where owned values leave scope, including early exits.
5. Generate machine code and link a native executable.

Keep keyboard suggestions outside the compiler. The same saved file should have the same meaning in every editor.

## One native path for the preview

Implement the compiler in stable Rust, edition 2024. Start with a single-file, ahead-of-time pipeline for Linux x86-64. Parse statements with recursive descent and expressions with precedence-aware parsing. Resolve names to stable local IDs. Lower to typed basic blocks with explicit control flow, source spans, moves and cleanup. Verify the blocks before generation.

Emit a private C17 translation unit and link with Clang and the bundled runtime. This uses one external compiler driver and makes the generated control flow inspectable. The installation must document that building requires Clang. A compiled program requires the documented system libraries alone. No C knowledge, interpreter, Jaba installation or editor integration is needed to run it.

- Use generated identifiers and byte arrays for source strings. Emit operands into ordered temporaries. Use explicit branches for short-circuit logic and checked helpers for arithmetic, indexing, allocation and lengths.
- At each merge, verify matching types and definite initialization. Emit cleanup on every normal edge leaving a scope. Runtime faults unwind through explicit status returns, preserving the original source location. Do not allow a failing build to launch stale output.
- Keep the UTF-8 runtime small. Implement it in Rust as a static library with a narrow internal C interface. Define fixed-width scalars and opaque owned handles. The runtime that creates a handle also frees it. Validate C/Rust layouts and prevent unwinding across the boundary.
- Test debug and optimized builds against identical output, error and cleanup fixtures. Record compile time, executable size, peak memory and runtime. No benchmark claims precede measurement.

## Evaluation policy

The [completed experiments](evaluations.md) retain Rust and C17. New backends and a full bootstrap remain deferred.

Compare direct LLVM, Cranelift and incremental builds against this baseline only after the conformance suite passes. Adopt a second backend only with demonstrated benefit and equal semantics. Extend desktop testing to Windows and macOS before WebAssembly, Android and embedded targets. Evaluate self-hosting once the compiler's own dependencies and syntax are expressible in Jaba.

See [engineering](engineering.md) for repository boundaries and [milestones](v0.1.md) for completion criteria.
