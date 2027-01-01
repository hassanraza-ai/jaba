# I2 · Native tools without manual setup

[Programme](README.md) · [Coordination](../to-1.0.md)

Reuse the actual C17 linker policy and scripts/editor_doctor.py. The consumer of a prebuilt kit should not need Cargo, Python, npm or a cloned repository to diagnose the installation or run a program.

## Acceptance

- [ ] Add an offline health command in both scripts with a stable JSON form and actionable Pashto repairs. Make a native compile and link probe explicit. Use a temporary trusted greeting and ignore project files.
- [ ] Check Clang 18 and build-essential on Ubuntu, Clang plus x64 MSVC libraries and Windows SDK on Windows, and Command Line Tools on both Macs. Verify from a normal shell, including a missing SDK and missing linker. Avoid shell interpolation.
- [ ] Inventory redistribution terms, size, updates and supported targets for bundled components. Install OS dependencies through the approved platform flow with consent, or give exact manual remediation. Recheck after repair.
