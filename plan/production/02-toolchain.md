# P2 · Self-contained compilation

[Roadmap](README.md) · [Install evidence](../install/README.md) · [Backend experiments](../evaluations.md)

**In progress for v0.13.** Use the P1 baseline and keep the Rust front end and checked C17 output as the reference. A bundled backend still needs a linker, target libraries and compatible SDK inputs.

| Edition | Promise | Failure case to test |
| --- | --- | --- |
| Lite | Existing small download using host tools | Missing headers or linker give precise Pashto repair instructions |
| Complete | Compile immediately with approved bundled or automatically provisioned tools | A missing component fails before changing an existing installation |
| Portable | Run offline from a movable folder with personal state elsewhere | Read-only media, a changed mount point and a second account |

- [ ] Inventory the driver, linker, headers, libraries, target, sizes, updates and redistribution terms separately on Ubuntu x64, Windows x64 and both Mac architectures. Identify SDKs requiring vendor installation. Label constrained editions accurately.
- [ ] Implement explicit tool selection with a paired runtime. Make the CLI, GUI, doctor and editor report the same inputs. Reject mixed versions and never select a project-local executable implicitly.
- [ ] Compare a bundled C17 toolchain against direct LLVM and Cranelift on the same validated IR. Include aggregates, faults, tasks, ABI calls, compile latency, peak RAM, binary size and P1 checks. Record a retain or adopt decision per target.
- [ ] For each proposed Complete host, start with no developer tools. Measure downloads, disk growth and elapsed time through a greeting, school project and failing repair. Disconnect and repeat. Exercise repair, removal and restoration of the original PATH.
- [ ] Publish an internal support table with exact host, license review, prerequisites and recovery procedure. Keep Lite available if an edition fails. Return any backend change to P1 before expanding support.
