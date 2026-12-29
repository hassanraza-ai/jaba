# Delivery sequence

[Plan](../PLAN.md) · [First release](v0.1.md) · [Release checks](v0.1-tests.md)

**Now.** The [first native preview](https://github.com/hassanraza-ai/jaba/releases/tag/v0.1.0) and [documentation](https://hassanraza-ai.github.io/jaba/) are public. Development continues through the remaining milestones. See the [v0.2 review](v0.2.md), [v0.3 review](v0.3.md) and [v0.4 checklist](v0.4.md).

| Order | Outcome | Evidence to advance |
| --- | --- | --- |
| v0.1.0 · **Published** | Single-file native compiler, standalone input, detailed diagnostics and four built-ins | Pass the [release matrix](v0.1-tests.md) on Linux x86-64. |
| Language expansion · **Developed** | Structs, enums, exhaustive matching, Result and Option, fallible I/O, decimals, explicit transfers, references, traits and generic functions | Type, failure and ownership fixtures pass for every new form. |
| [Projects and tools](v0.3.md) · **Developed** | Modules, packages, lockfiles, CLI tests, formatter, documentation generator, linter and language server | Rebuild a locked project offline. Demonstrate equivalent editor and terminal behavior. |
| [Interoperability and libraries](v0.4.md) · **Developed** | C ABI, Rust and Python adapters, collections, files, data formats, SQL and networking | Verify cross-language ownership, failure translation and the [library walkthroughs](stdlib.md). |
| [Concurrency and portability](v0.5.md) · **Developed** | Tasks, channels, locks, cancellation, Windows and macOS | Reject conflicting writes and run platform suites independently. |
| [Ecosystem](v0.6.md) · **In progress** | REPL, debugger, playground, VS Code integration, migration tools, media and optional libraries | Verify the [full IDE-independent workflow](developer-tools.md) and explicit package prerequisites. |
| [Compiler and target evaluations](evaluations.md) · **In progress** | Direct LLVM, Cranelift, incremental builds, web, Android, embedded and self-hosting | Compare measured behavior with the verified native baseline and record adoption decisions. |

The order defines dependencies and priorities. Later features get their own versioned tests and specifications before implementation. Backend experiments, embedded and web targets and self-hosting follow the [compiler evaluation plan](compiler.md). No calendar dates or performance claims are implied.
