# Engineering and release contract · v0.1.0

[Plan](../PLAN.md) · [Milestones](v0.1.md) · [Compiler](compiler.md) · [Tests](v0.1-tests.md)

This document describes work to begin after approval. The paths are planned. No workflow, executable or publication is part of the planning commit.

## Repository boundaries

Use a Cargo workspace with one-way dependencies. Keep the scanner and checker independent of the CLI, backend, network and editor.

| Planned path | Owns | Allowed project dependencies |
| --- | --- | --- |
| `crates/source` | Immutable files, spans, Unicode policy and diagnostics | None |
| `crates/syntax` | Scanner, layout, parser and syntax trees | source |
| `crates/check` | Names, type constraints, data flow and cleanup | syntax, source, ir |
| `crates/ir` | Typed blocks, IDs, verifier and stable test dumps | source |
| `crates/codegen` | C17 output and Clang driver | ir, source |
| `crates/runtime` | UTF-8 values, owned handles, arrays, checked helpers and terminal output | None |
| `crates/input` | Offline Roman suggestions and preview | source, syntax |
| `crates/jaba` | CLI, diagnostics rendering, tool discovery and orchestration | All compiler components. Link the runtime into generated programs. |
| `tests/`, `examples/`, `docs/` | Fixtures, runnable lessons and reference | Public CLI and documented behavior |

Keep the existing `plan/` directory as the design record. Use Rust naming conventions and English internal identifiers with a single Pashto vocabulary mapping and translation catalog. Require formatting, lint checks, tests and an example for public language changes. Avoid unchecked indexing or panic on user input. Limit unsafe Rust to reviewed runtime boundary code with documented invariants and targeted tests. Keep Git author and committer restricted to `hassanraza-ai` for this project. No automated commits from CI.

## Target and build

Use Ubuntu 24.04 x86-64 as the reference host, Rust edition 2024 and Clang 18 with the host linker and C system development files. At M0 record exact compiler, linker and runtime package versions from a successful smoke build. Pin the Rust toolchain, Unicode 16.0 data, CI runner image and dependency lockfile. Match dependency licenses to the distribution policy before bundling. Leave license grants and public release to the repository owner.

Use the same verified IR in debug and optimized builds. Test Clang at O0 and O2. Emit a portable x86-64 baseline without host-specific CPU tuning. Ship a CLI, runtime archive, headers, input dictionary, offline lessons, version metadata and third-party notices in a relocatable archive. Record actual dynamic system library requirements from the candidate and verify execution on a clean reference image without a compiler installed. Keep a previous working installation for rollback.

## Trust boundaries

- Treat source and project data as untrusted. Validate encoding, token ranges and lengths before indexing. Default preview limits are 4 MiB per source file, 256 nested constructs including unary and exponent chains and 20 primary diagnostics. Fail with a located explanation rather than overflowing the parser stack.
- Do not execute source, project hooks, downloads or user-provided compiler flags during check or build. Invoke the configured Clang executable with an argument vector in a private build directory. Keep raw identifiers, comments and text out of generated C syntax.
- Create temporary files exclusively, reject output collisions with sources and symlinks, and replace compiler-owned results atomically after successful linking. Track output ownership by a build metadata record and content checksum. If it is missing or differs, require a fresh output path. Clean temporary files on failure.
- Running a program executes native code with the user's privileges. Make execution explicit. Use isolated disposable test runners for untrusted samples. Keep secrets, privileged credentials and publishing permissions out of pull-request checks.
- Use checked allocation sizes and arithmetic, explicit runtime status codes and one release per owned handle. Test invalid input, resource failures, cleanup on exceptional paths and source control characters. Keep optional foreign runtimes and the package registry outside the preview.

## Continuous integration and releases

| Trigger | Required checks |
| --- | --- |
| Pull request or main change | Locked build, formatting, Clippy with warnings denied, unit tests, grammar and diagnostic fixtures, link checks and supported examples |
| Native compiler available | Add end-to-end O0/O2 comparisons, negative programs, no stale executable, runtime memory checks and offline input walkthrough |
| Scheduled or candidate | Bounded randomized scanner/parser inputs, ownership regressions, dependency review, performance baseline and clean install |
| Candidate review | Record all [release gates](v0.1-tests.md), tool versions, limitations, archive checksum and rollback instructions |

Enable each job as its milestone delivers the corresponding component. Do not label unimplemented checks as passing. Pin third-party CI actions by immutable revision. Grant read-only repository access to normal checks. Tagging, distributing artifacts and enabling Pages are separate release actions requiring authorization.

## Compatibility

Use semantic versions. During 0.x, introduce deliberate source breaks only in a minor release with a migration note, examples and a deprecation warning in the preceding minor when feasible. A patch preserves accepted syntax except documented safety or correctness fixes. Version machine diagnostics independently. Never repurpose a diagnostic code. Treat internal IR, temporary C, binary layout and runtime ABI as private to the exact compiler build. Recompile on toolchain change.

Any change to this baseline must cite the affected rule, user-visible impact, tests and migration path. Update the specification and examples in the same change. No date-driven exception overrides the release checks.
