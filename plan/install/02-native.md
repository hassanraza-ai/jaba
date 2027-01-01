# I2 · Native tools without manual setup

[Programme](README.md) · [Coordination](../to-1.0.md)

Reuse the actual C17 linker policy and scripts/editor_doctor.py. The consumer of a prebuilt kit should not need Cargo, Python, npm or a cloned repository to diagnose the installation or run a program.

## Acceptance

- [ ] Add an offline health command in both scripts with a stable JSON form and actionable Pashto repairs. Make a native compile and link probe explicit. Use a temporary trusted greeting and ignore project files.
- [ ] Check Clang 18 and build-essential on Ubuntu, Clang plus x64 MSVC libraries and Windows SDK on Windows, and Command Line Tools on both Macs. Verify from a normal shell, including a missing SDK and missing linker. Avoid shell interpolation.
- [ ] Inventory redistribution terms, size, updates and supported targets for bundled components. Install OS dependencies through the approved platform flow with consent, or give exact manual remediation. Recheck after repair.

## Development commands

Run `jaba حالت` or `jaba halat` to check files and see OS-specific guidance. Use `jaba halat --native` to compile and link a fixed greeting in a disposable directory. It never runs the generated program. Use `--json` for tools, `--show-paths` for local diagnosis. Exit 0 means the requested checks passed, 1 means a failed check and 2 means invalid input or an I/O failure.

- [x] Local Ubuntu implementation and tests. `tests/install_health.py` checked a new staged kit from a Unicode path, an invalid project beside it, both spellings, redaction, a shadowed compiler, a missing driver and a missing or replaced runtime. The native build succeeded with Clang 18. The build driver and runtime lookup come from the same code as normal compilation.
- The existing doctor still handles LSP negotiation. SDK provisioning, distribution decisions and ordinary-shell Windows setup remain open. The public beta predates these commands.

- [x] [Host matrix on 0f4e0ac](https://github.com/hassanraza-ai/jaba/actions/runs/53088217781) ran the native health fixture during Windows and both macOS builds. Private compilation and changed-runtime rejection passed on all three prepared runners.
