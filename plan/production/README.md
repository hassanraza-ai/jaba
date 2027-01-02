# Jaba production roadmap · P1–P12

[Design](../../PLAN.md) · [Coordination board](../to-1.0.md) · [Beta 2](../public-beta.md#second-public-beta) · [Existing 1.0 criteria](../v1.0.md)

**P7 development checkpoint.** [Private packages](p7-results.md) passed the Ubuntu source and Lite rehearsals. Six clients produced identical locks and two programs rebuilt with sockets blocked. P6 applications are deferred to the community. Public registration is closed.

[Browser and native compatibility](p5-results.md) passed across three engines with 45 exercise exports replayed natively and verified offline rollback. The [standard library matrix](p4-results.md) covers 173 calls, including 114 that run in practice and 59 that require installed Jaba. The [two lessons](../../docs/library.md#try-two-projects) run on all four native targets and three browser engines. [Array append measurements](03-performance.md) show lower array latency with a small Complete memory cost. [Complete and Portable](p2-hosts.md) passed on Ubuntu 24.04 x86-64. Windows and both Mac architectures retain Lite with vendor tools. The [maintainer audit](p1-results.md) covers the published beta 2 baseline and a project fixture fix. Independent review remains open on the board. Participant testing stays pending. The proposed versions below are planning targets. They do not change the stable download, promise a date or authorize a release.

## Delivery sequence

| Module | Proposed milestone | Inputs | State | Demonstration needed to advance |
| --- | --- | --- | --- | --- |
| [P1 · Compiler safety and correctness](01-audit.md) | v0.13 | Beta 2 | In progress | Four published kits passed the maintainer checks. Independent review is open |
| [P2 · Self-contained toolchain](02-toolchain.md) | v0.13 | P1 baseline | Developed internally | Ubuntu Complete and Portable passed. Review redistribution before publication |
| [P3 · Performance and memory](03-performance.md) | v0.14 | P1, P2 | Developed internally | [Paired results](p3-results.md) and [P1 retests](p3-method.md) recorded for both Ubuntu kits |
| [P4 · Standard library](04-library.md) | v0.14 | P1, P3 measurements | Developed internally | [Catalog, example and provider evidence](p4-results.md) covers all 173 calls |
| [P5 · Browser compatibility](05-browser.md) | v0.16 | P1, P4 | Developed internally | [15 exercises, 13 workbook lessons and recovery](p5-results.md) passed. Live deployment needs separate authorization |
| [P6 · Real applications](06-applications.md) | v0.15 | P1, P2, P4 | ✓ Deferred to community | Six application journeys remain on the community backlog |
| [P7 · Package ecosystem](07-packages.md) | v0.15 | P2, P4, existing fixtures | Developed internally | [Private lifecycle, offline builds and failed update recovery](p7-results.md) passed on Ubuntu |
| [P8 · Editor support](08-editors.md) | v0.16 | P2, P5, P7 | In progress | One compiler and matching diagnostics across supported editors |
| [P9 · Trusted updates](09-updates.md) | v0.16 | P2, P7 | Planned | Verify a signed update, reject invalid inputs and recover offline |
| [P10 · Language contract](10-compatibility.md) | v1.0-rc.1 | P1–P9 evidence | Planned | Trace normative rules to executable tests and explain every change to old code |
| [P11 · Candidate rehearsal](11-candidate.md) | v1.0-rc.1 | P10 | Planned | Review the exact proposed bytes on clean machines and exercise rollback |
| [P12 · Stable release](12-release.md) | v1.0 | P11, owner decision | On hold | Authorize a named revision, publish and verify recovery |

P numbers identify scope. Follow the input column for order. Collect application fixtures and compatibility cases as soon as a change needs them. P2 can later use a frozen P1 baseline while a separate reviewer examines it. A later backend or runtime change reopens the affected P1 cases.

## How to use these modules

1. Take a [board claim](../../AGENTS.md) before implementation. Pin source, package and affected interfaces. Keep experiments outside the published release.
2. Use one small passing example, a rejected or failed operation, and a recovery case for every new behavior. Preserve Pakistani Pashto and Roman entry, useful errors, keyboard operation, offline use and an editor-independent CLI.
3. Record the exact command, OS, CPU, tool versions, compiler and runtime identities, input seed, observed result and exclusions. Separate source, installed package and live service evidence. Attach reproducible failures with no private data.
4. Mark an individual check after its stated evidence exists. Keep the parent open while any required item is missing. Record who can resolve an external dependency and how to resume. Repeat affected tests after a fix.
5. Stop promotion on a wrong result, unexpected acceptance, crash, memory safety failure, loss of user work, broken rollback or unverified artifact. Preserve the last working version. A successful automated run cannot supply independent human review or participant evidence.

[Installation](../install/README.md), [quality](../quality/README.md) and [release criteria](../v1.0.md) remain the detailed records for prior work. This roadmap carries their unresolved items forward. Original Jaba work uses [Apache-2.0](../../LICENSING.md). Redistribution of toolchains, registries, signing identities, marketplaces and future publication need their own decisions.
