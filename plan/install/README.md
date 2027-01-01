# Install Jaba and write a first program

[Delivery board](../to-1.0.md) · [Existing kits](../v0.9.md) · [Editor evidence](../editor-experience.md) · [Public beta](../public-beta.md)

A learner should be able to install Jaba, open a familiar editor, type `walika`, turn it into `وليکه`, fix a typo and run the program without editing PATH or building developer tools. On a prepared machine aim for under five minutes from starting setup to a correct greeting. Report download, dependency installation, restarts and total time separately. Do not substitute scripted timings for learner observations.

## Delivery order

| Track | Module | Depends on | First proof |
| --- | --- | --- | --- |
| I1 | [Installation layout](01-layout.md) | D9.1–3 | A normal command finds its own compiler and runtime |
| I2 | [Native prerequisites](02-native.md) | I1 | A missing linker has a specific repair |
| I3 | [Native installers](03-platforms.md) | I1, I2 | Fresh terminals on four targets run a new project |
| I4 | [Maintenance](04-maintenance.md) | I1 | Failed upgrade keeps a working kit |
| I5 | [Editor discovery](05-discovery.md) | I1, I2 | GUI and terminal agree on the compiler |
| I6 | [Editor packages](06-clients.md) | I5 | Install and remove each verified adapter offline |
| I7 | [Jaba Manager](07-manager.md) | I2, I4, I5 | Same health and version information in CLI and GUI |
| I8 | [Desktop integration](08-desktop.md) | I3, I5 | Open source safely and restore defaults |
| I9 | [Portable and classroom](09-offline.md) | I2–6 | A second learner works offline with separate settings |
| I10 | [Download journey](10-download.md) | I3, I6, I9 | Correct target and fallback lead to an actual download |
| I11 | [Acceptance matrix](11-acceptance.md) | Runs throughout | Rehearse clean install through recovery and removal |

Deliver I1–5 first. Parallel work can use the contracts below. Check each module for actual progress. Keep [production review](../v1.0.md) and the independent compiler review separate. Each contributor takes a scoped [claim](../../AGENTS.md) and leaves a revision, host, test and open risk at handoff.

## Shared decisions

- The ordinary terminal, editor and manager consume one installation. No editor owns the compiler. New user-facing commands use Pakistani Pashto and Roman spellings. Keep `taza_ka` for project dependencies and `tamreen` for the REPL. Do not silently reuse them for toolchain updates or the website.
- Distinguish compiler release label, source revision, manifest compatibility, editor protocol, OS and architecture. The beta's project field still reads `0.6.0`. Keep stable and prerelease channels separate. The current [beta instructions](../../BETA.md) describe shipped binaries.
- Keep install state outside projects. Never overwrite a user's executable, source, unrelated configuration, PATH entries or chosen default editor. Show changes and scope before applying them. Opening a file, discovery and status never execute the project.
- Use the existing packaging tests, editor adapters, manager and doctor. Prefer native dependencies supplied by the OS when redistribution is uncertain. A download checksum checks integrity. Public distribution needs separate rights, signing and channel decisions.
- Keep the current downloads available. A development pass never implies a release, marketplace upload, endorsement or deployment. Keep participant work pending by owner direction.

## Progress

- **In progress** · I1, I2, I3 and I11. At 3463c85 the Linux archive ran by absolute path on Ubuntu 24.04, but no bare `jaba` was discoverable. The Debian installer wrote only to `/opt` and its test inserted the kit into PATH. Reproduce using a private dpkg root with a standard command directory.
- I4 (private selection) and I5 (discovery) are **in progress**. I6–10 start from the existing D9 and E1–5 evidence. Carry forward tested features. Each new checkbox describes an additional installation guarantee.
