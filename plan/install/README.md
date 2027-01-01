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

**Development builds have passed two rounds of testing. Programme acceptance remains open.** See the [second-pass results](11-acceptance.md#second-pass-results) and [remaining checks](11-acceptance.md#remaining-checks). The [quickstart](../../docs/development.md#first-run-after-installing-a-development-kit) applies to newly built kits. Use the [beta instructions](../../BETA.md) for public downloads.

At 3463c85 the Ubuntu package put the kit in /opt without registering a command. A test added its own PATH entry and hid that gap. Fresh system tests now check registration before using Jaba.

| Module | Tested development work | Before wider use |
| --- | --- | --- |
| [I1](01-layout.md) | Registered commands, paired runtime and compiler, stale PATH and conflicting installations | Repeat with the exact candidate and pre-existing installations |
| [I2](02-native.md) | Offline `jaba حالت` or `jaba halat`, controlled SDK and linker failures, recovery, cold Ubuntu install | Measure clean Windows and Mac SDK setup and review terminology |
| [I3](03-platforms.md) | Ubuntu apt, both Windows scopes and wizard cancellation, both Mac architectures, collision handling and private channel drafts | Validate approved channel metadata, signing and notarization |
| [I4](04-maintenance.md) | Signed offline import on Linux with temporary keys, repair, rollback, interrupted updates and removal | Review production keys and archive handling, repeat recovery on each host before offering a signed service |
| [I5](05-discovery.md) | Ten editor hints, explicit launcher inspection, five reversible profiles and two backup-based merges | Real desktop and edition checks |
| [I6](06-clients.md) | Private VSIX on VS Code and VSCodium, prebuilt Zed component, standalone client tests | JetBrains External Tools only. Verify editions before promising native plugins. Approve each distribution channel separately |
| [I7](07-manager.md) | Standalone launches, installed GUI first projects, cancellation and private repair | Real keyboard, mixed text and screen-reader checks, signing |
| [I8](08-desktop.md) | Opt-in viewer, trust prompts, Linux metadata, Windows registration and Mac alternate viewer | Real desktop upgrade, restricted accounts and default editor preservation |
| [I9](09-offline.md) | Verified notices, two Ubuntu accounts, offline practice and per-process resource limits | Removable media, minimum hardware, direct file navigation and redistribution rights |
| [I10](10-download.md) | [Live bilingual chooser](https://hassanraza-ai.github.io/jaba/install.html) verified against all six beta 2 downloads | Recheck on each release |
| [I11](11-acceptance.md) | Scripted prepared-host timings on four targets and two cold Ubuntu rehearsals | Independent replay of the exact release candidate and physical-device checks. Participant testing remains pending |

### Next checks

1. Collect clean Windows and Mac dependency timings and physical desktop evidence with the [acceptance sequence](11-acceptance.md). Keep installation, downloads and learner time separate.
2. Jaba uses Apache-2.0. Resolve third-party redistribution and publisher decisions per channel. Select a candidate, freeze the exact bytes and have a second reviewer independently repeat installation through recovery and removal.
3. Record a separate decision before any release, registry submission or Pages deployment. Preserve earlier downloads and guides.
