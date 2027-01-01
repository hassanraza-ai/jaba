# I2 · Native tools without manual setup

[Programme](README.md) · [Coordination](../to-1.0.md)

Reuse the actual C17 linker policy and scripts/editor_doctor.py. The consumer of a prebuilt kit should not need Cargo, Python, npm or a cloned repository to diagnose the installation or run a program.

## Acceptance

- [x] Add an offline health command in both scripts with a stable JSON form and actionable Pashto repairs. Make a native compile and link probe explicit. Use a temporary trusted greeting and ignore project files.
- [x] Check Clang 18 and build-essential on Ubuntu, Clang plus x64 MSVC libraries and Windows SDK on Windows, and Command Line Tools on both Macs. Verify from a normal shell, including a missing SDK and missing linker. Avoid shell interpolation.
- [x] Inventory redistribution terms, size, updates and supported targets for bundled components. Install OS dependencies through the approved platform flow with consent, or give exact manual remediation. Recheck after repair.

## Development commands

Run `jaba حالت` or `jaba halat` to check files and see OS-specific guidance. Use `jaba halat --native` to compile and link a fixed greeting in a disposable directory. It never runs the generated program. Use `--json` for tools, `--show-paths` for local diagnosis. Exit 0 means the requested checks passed, 1 means a failed check and 2 means invalid input or an I/O failure.

- [x] Local Ubuntu implementation and tests. `tests/install_health.py` checked a new staged kit from a Unicode path, an invalid project beside it, both spellings, redaction, a shadowed compiler, a missing driver and a missing or replaced runtime. The native build succeeded with Clang 18. The build driver and runtime lookup come from the same code as normal compilation.
- The existing doctor still handles LSP negotiation. SDK provisioning and distribution decisions remain open. I11 records the later Windows test with developer environment variables removed. The public beta predates these commands.

- [x] [Host matrix on 0f4e0ac](https://github.com/hassanraza-ai/jaba/actions/runs/53088217781) ran the native health fixture during Windows and both macOS builds. Private compilation and changed-runtime rejection passed on all three prepared runners.

- [x] Missing linker on f1941b9. In a read-only offline Ubuntu 24.04 container, UID 1001 ran `jaba حالت --json --native` with a temporary Clang 18 wrapper passing `-fuse-ld=/no/such/linker`. The process exited 1 with `driver_found=true`, `native_build=false`, a Pashto failure and the Ubuntu repair command. Removing the wrapper and rerunning the same check returned 0 with a successful build. See the later prepared platform checks for Windows and macOS.

- [x] Ubuntu 24.04 regression with Clang 18. `tests/install_health.py` disables standard includes and selects a nonexistent linker in separate temporary compiler invocations, then restores normal operation and links after each failure. These are controlled SDK failures on a prepared machine. Host installers and cold dependency downloads need separate evidence.

### Native prerequisites and terms

Use the [component report](09-offline.md#auditable-components) for file sizes, per-platform requirements, third-party notices and update boundaries. On Ubuntu 24.04 x86-64 a local Debian package declares clang-18 and build-essential as dependencies. Review the apt transaction before accepting. For a portable installation use `sudo apt update` followed by `sudo apt install clang-18 build-essential`. On Windows x64 use Visual Studio Installer → Modify → Desktop development with C++, including MSVC x64, Windows SDK and Clang tools for Windows. On Intel or Apple Silicon macOS use `xcode-select --install`. Obtain updates from those same vendors. Reopen the terminal and repeat `jaba حالت --native` after repair. No SDK is copied into the kit.

- [x] [Prepared platform checks](https://github.com/hassanraza-ai/jaba/actions/runs/53108890546) passed on Intel and Apple Silicon Macs and Windows x64, including actual compile failure with header access disabled and with an invalid linker, then a normal native build. These controlled failures do not measure vendor SDK installation on a clean Windows or Mac image. See the [Ubuntu cold rehearsal](11-acceptance.md#cold-ubuntu-rehearsal) for that separate test.
