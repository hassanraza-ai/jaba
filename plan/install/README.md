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

**Second pass in progress** · I-kit2 is working on the open engineering and validation rows. Keep the human study pending.

**Development in progress.** The [quickstart](../../docs/development.md#first-run-after-installing-a-development-kit) applies to newly built kits. For the published beta follow [its own setup steps](../../BETA.md). At 3463c85 the Ubuntu package put the kit in /opt without registering a command. A test added its own PATH entry and hid that gap. Fresh system tests now check registration before using Jaba.

| Module | Tested development work | Still open |
| --- | --- | --- |
| [I1](01-layout.md) | Registered entry points, paired compiler and runtime, schema 1 and PATH warnings | Broader host replay of conflicting installations |
| [I2](02-native.md) | Offline `jaba حالت` or `jaba halat`, optional native link, missing tools and recovery | Windows and Mac cold SDK setup and terminology review |
| [I3](03-platforms.md) | Ubuntu apt, Windows per-user and all-users, Intel and Apple Silicon packages | Installation conflicts and cancellation, signing, public feeds |
| [I4](04-maintenance.md) | Preview, signed local import, offline update, repair, rollback, lock contention and removal | Signed update service, platform recovery beyond Linux |
| [I5](05-discovery.md) | Ten editor hints, launcher and menu discovery, five reversible profiles, explicit launcher checks and two backup-based merges | Client edition and physical desktop checks |
| [I6](06-clients.md) | Private VSIX, offline VS Code and VSCodium, standalone clients | Remaining adapters, rights and registry approvals |
| [I7](07-manager.md) | Standalone Linux GUI, cancellation, projects and private repair | Hosted builds, signing and physical accessibility checks |
| [I8](08-desktop.md) | Opt-in viewer, Linux registration and trust prompts | Native Windows and Mac validation, physical desktop replay |
| [I9](09-offline.md) | Verified notices, sizes, offline practice, two accounts on a shared Ubuntu machine | Removable devices, resource limits and redistribution decisions |
| [I10](10-download.md) | Staged bilingual chooser with all six public beta downloads verified | Separate Pages approval and live verification |
| [I11](11-acceptance.md) | Platform automation and timed Ubuntu cold and prepared starts | Cold Windows and Mac timing, physical devices, independent candidate replay and deferred participant work |

### Next checks

1. Prioritize clean SDK provisioning and removal on each target. Repeat the exact [I11 acceptance sequence](11-acceptance.md) on the proposed installer bytes and record cold timings separately.
2. Keep installers, editors and the GUI independent. Test interactive cancellation, changed defaults, existing profiles and device accessibility before widening desktop integration.
3. Record redistribution and signing decisions separately for each packaged component and channel. Publication requires a new owner decision. The installer, extension, classroom folder and staged page are development outputs.
