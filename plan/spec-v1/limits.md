# Implementation limits and experiments · v1 draft 1

[Rules](README.md) · [Compiler reference](../../docs/reference.md) · [Browser decision](../native-sessions.md)

These are implementation budgets and current availability. They are separate from the numbered language rules. Verify limits again for the release candidate. Hitting a budget can fail a valid computation.

| Area | Current boundary | Example or evidence |
| --- | --- | --- |
| Native front end | 4 MiB per source file, expression and nesting depth up to 256 | [Native checking](../../scripts/check.sh) |
| Data layouts | 112 named types per compilation, 32 active generic record applications, four consecutive list levels | [Development examples](../v0.7.md) |
| Functions | Native call depth 512 including entry. Generic methods inside generic records and generic enums are unsupported. Use standalone generic functions. | [Parser](../../crates/syntax/src/data.rs) |
| Numbers | Signed 64-bit integers and signed 64-bit millionths for decimals. Decimal range −9223372036854.775808 to 9223372036854.775807 | [Precision oracle](../../tests/precision.py) |
| Reads and foreign buffers | 16 MiB for the original file and line readers and for each v1 foreign buffer. Bounded file operations support smaller windows. | [Readers](../../tests/outcomes.py) · [Foreign contract](../../docs/interop.md) |
| Packages | Up to 128 dependencies and 512 edges per resolution. An explicit remote operation needs its configured provider and transport. | [Package rules](../packages.md) |
| Native tasks | 1–16 workers, up to 1,024 active tasks per pool. Integer channel capacities 1–65,536. Channel waits 0–60,000 ms. A blocking foreign call can delay cancellation. | [Schedules](../../tests/schedules.py) · [Channels](../../tests/channels.py) |
| Practice | 64 KiB project text, 64 KiB each of input and output, 64 MiB WebAssembly memory, 200,000 steps, 96 call frames, three seconds. Virtual files are distinct from native paths. | [Browser evidence](../v0.11.md) |

## Outside a stable interface

* Generated C, internal Rust and runtime layouts, optimizer choices, object files, internal IR, generated helper names and slot counters are implementation details. Rebuild from source with matched compiler and runtime revisions.
* Experimental work includes the Jaba-written expression compiler, optional editor-specific UI, development package indexes and development browser storage formats. Back up drafts and project data before switching versions. Machine diagnostics and editor negotiation are described separately in [compatibility](../compatibility.md).
* [Provider packages](../v0.10.md) rely on host libraries, devices and permissions. Web practice does not supply a Python worker, local SQL server, device, or arbitrary native networking. Physical desktop and assistive-device checks remain distinct from simulated input and headless tests.
* The [participant study](../editor-study.md) stays pending. No readability, keyboard fluency or spoken terminology acceptance is inferred from the executable cases.
* [Release review](../v1.0.md) covers candidate rebuilds, platform coverage, licensing, operations and owner approval. The current draft and checks do not establish a supported 1.0 release.
