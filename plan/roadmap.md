# Delivery sequence

[Plan](../PLAN.md) · [First release](v0.1.md) · [Release checks](v0.1-tests.md)

**Development and evaluations complete for this sequence.** The [first native preview](https://github.com/hassanraza-ai/jaba/releases/tag/v0.1.0) and [published guide](https://hassanraza-ai.github.io/jaba/) remain at v0.1.0. The [v0.6 development build](v0.6.md) includes the subsequent milestones. Publishing a new version requires separate approval.

| Order | Outcome | Evidence to advance |
| --- | --- | --- |
| v0.1.0 · **Published** | Single-file native compiler, standalone input, detailed diagnostics and four built-ins | Pass the [release matrix](v0.1-tests.md) on Linux x86-64. |
| [Language expansion](v0.2.md) · **Developed** | Structs, enums, exhaustive matching, Result and Option, fallible I/O, decimals, explicit transfers, references, traits and generic functions | Type, failure and ownership fixtures pass for every new form. |
| [Projects and tools](v0.3.md) · **Developed** | Modules, packages, lockfiles, CLI tests, formatter, documentation generator, linter and language server | Rebuild a locked project offline. Demonstrate equivalent editor and terminal behavior. |
| [Interoperability and libraries](v0.4.md) · **Developed** | C ABI, Rust and Python adapters, collections, files, data formats, SQL and networking | Verify cross-language ownership, failure translation and the [library walkthroughs](stdlib.md). |
| [Concurrency and portability](v0.5.md) · **Developed** | Tasks, channels, locks, cancellation, Windows and macOS | Reject conflicting writes and run platform suites independently. |
| [Ecosystem](v0.6.md) · **Developed** | REPL, debugger, playground, VS Code integration, migration tools, media and optional libraries | Verify the [full IDE-independent workflow](developer-tools.md) and explicit package prerequisites. |
| [Compiler and target evaluations](evaluations.md) · **Evaluated** | Direct LLVM, Cranelift, incremental builds, web, Android, embedded and self-hosting | Compare measured behavior with the verified native baseline and record adoption decisions. |

The [evaluation results](evaluations.md) retain the Rust compiler and C17 backend. The browser runs a subset for classroom lessons. Android, bare-metal execution and self-hosting were evaluated with limited prototypes. They remain outside the supported host matrix.
