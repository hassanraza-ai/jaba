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

## Open decisions

Rust and LLVM are candidates. Compare direct LLVM integration with emitting C and invoking a native compiler. Both approaches need Jaba's own ownership checks. Compare build time, debugging quality, installation effort and runtime performance on equivalent examples before committing to a backend.

Choose the first supported platform, integer overflow rules and text representation. Define a small benchmark set that records compiler settings, hardware, build time, executable size, peak memory and runtime.
