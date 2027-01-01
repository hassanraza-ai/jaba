# P2 · Self-contained compilation

[Roadmap](README.md) · [Install evidence](../install/README.md) · [Backend experiments](../evaluations.md)

**Developed internally for v0.13.** Ubuntu 24.04 x86-64 is the only Complete and Portable candidate. The other three targets retain Lite with their vendor tools. The [support table](p2-hosts.md) records platform inputs, commands, recovery, licensing limits and measurements. [Backend results](p2-backends.md) explain why Jaba retains checked C17. No public package, release or Pages change is included.

| Edition | Promise | Failure case to test |
| --- | --- | --- |
| Lite | Existing small download using host tools | Missing headers or linker give precise Pashto repair instructions |
| Complete | Compile immediately with approved bundled or automatically provisioned tools | A missing component fails before changing an existing installation |
| Portable | Run offline from a movable folder with personal state elsewhere | Read-only media, a changed mount point and a second account |

- [x] P2.1 · Inventory the driver, linker, headers, libraries, target, sizes, updates and redistribution terms separately on Ubuntu x64, Windows x64 and both Mac architectures. Identify SDKs requiring vendor installation. Label constrained editions accurately.
- [x] P2.2 · Implement explicit tool selection with a paired runtime. Make the CLI, GUI, doctor and editor report the same inputs. Reject mixed versions and never select a project-local executable implicitly.
- [x] P2.3 · Compare a bundled C17 toolchain against direct LLVM and Cranelift on the same validated IR. Include aggregates, faults, tasks, ABI calls, compile latency, peak RAM, binary size and P1 checks. Record a retain or adopt decision per target.
- [x] P2.4 · For each proposed Complete host, start with no developer tools. Measure downloads, disk growth and elapsed time through a greeting, school project and failing repair. Disconnect and repeat. Exercise repair, removal and restoration of the original PATH.
- [x] P2.5 · Publish an internal support table with exact host, license review, prerequisites and recovery procedure. Keep Lite available if an edition fails. Return any backend change to P1 before expanding support.

## Development checkpoint

The [native selector](../../crates/codegen/src/tools.rs) supplies the linker, session cache, health report and editor discovery. The GUI and editor doctor consume the health report. Lite accepts an explicit absolute Clang-compatible driver through `JABA_CC`. The default ignores relative lookup directories and project entries. A Complete kit uses its paired Zig driver and pinned target even when host Clang is available. A failed manifest check stops the build.

Ubuntu 24.04 passed formatting, strict Clippy, 69 Rust tests, CLI, editor, session, cleanup, sanitizer, differential, interop, task, kit and [installation health](../../tests/install_health.py) checks. A first network-disabled Ubuntu greeting succeeded with the [local assembler](../../scripts/complete.py). Running school from its project root resolved its import and produced the expected 18 and 20. The [support table and measured clean installation](p2-hosts.md) include the disconnected recovery rehearsal. The [backend measurements](p2-backends.md) cover both drivers and the experimental alternatives. The corrected Complete kit passed the [applicable P1 checks](p2-backends.md#p1-checks-on-the-corrected-driver). All four [SDK inventories](p2-hosts.md#lite-input-measurements) passed. Vendor installer tests are recorded separately. Independent review and participant testing stay pending.

## Shared library correction

The first Complete ABI build failed because Zig 0.14.1 rejects the host linker's `--exclude-libs` flag. The bundled driver now uses a private version script. The [backend comparison](../../evaluation/backends/p2.py) checks the exact four exported symbols of the test library and calls them from C. Both Lite and Complete passed, including 100 rounds of array, text, error and release operations. The small LLVM and Cranelift prototypes still reject these exports, task functions and the aggregate and division fixtures. Keep the production C17 path. The initial package reproduced the failure in the interop suite. The corrected compiler passed the full interop rerun.
