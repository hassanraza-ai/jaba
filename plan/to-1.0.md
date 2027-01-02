# Jaba from v0.7 to v1.0

[Design index](../PLAN.md) · [Published baseline](v0.6.md) · [Vision](vision.md) · [Editor evidence](editor-experience.md)

A Pakistani Pashto speaker should be able to learn, write, debug, package and maintain useful programs using a Latin or Pashto keyboard. Use a school register written in Jaba as the first continuous test. The terminal remains sufficient. Preserve Pashto source, ordinary Latin identifiers, explicit Roman conversion and existing spellings. Prefer safety when an optimization would obscure ownership.

[Quality, maturity and production readiness](quality/README.md) records the [eleven-job development rehearsal](quality/verification.md) on da1f3c1. [Stable 1.0 remains on hold](quality/decision.md).

[Production roadmap P1–P12](production/README.md) starts with the [P1 compiler audit](production/01-audit.md). The [maintainer replay](production/p1-results.md) passed on the four published beta 2 kits. S1.0.3 remains open for a future independent reviewer. [P2 development](production/02-toolchain.md) passed the internal Ubuntu Complete and Portable checks and retained Lite on all four targets. [Measurements and recovery](production/p2-hosts.md) cover the exact scope and outstanding redistribution review. [P3](production/03-performance.md) retained checked append at e93cf11 after [paired Ubuntu measurements](production/p3-results.md) and [P1 retests](production/p3-method.md). [P4](production/04-library.md) verified [173 library operations](production/p4-results.md), including 114 available in practice and 59 native-only calls. [P5](production/05-browser.md) passed the [three-engine workbook, native replay and offline rollback checks](production/p5-results.md). [P6](production/06-applications.md) is checked as deferred to the community. [P7](production/07-packages.md) passed [private publication, resolution, offline recovery and hosted checks](production/p7-results.md) at 2543813. Public registration remains closed.

[Installation and editor setup](install/README.md) supplies the distribution baseline. The [first I1–I11 development pass](install/11-acceptance.md#integrated-development-build-f1941b9) passed seven hosted workflows at f1941b9. The [second pass](install/11-acceptance.md#second-pass-results) verified prepared installation and a GUI first project on Ubuntu, Windows and both Mac architectures. [Device checks, independent review and distribution decisions](install/11-acceptance.md#remaining-checks) remain open.

## Delivery board

These are proposed development milestones. The stable download remains v0.6.0. The [public beta](public-beta.md) packages development features for testing. Each row links to its implementation checklist, prerequisites and exit evidence. Work through the rows in order with application and regression tests alongside each change. A later independent task can proceed while an earlier one needs external access.

| Stage | State | Outcome needed to advance |
| --- | --- | --- |
| [v0.7](v0.7.md) | Developed on main | Use structured collections, functions and clearer errors to build the [register](school-application.md) |
| [v0.8](v0.8.md) | Developed on main | Test ownership, concurrency and runtime boundaries and measure native costs |
| [v0.9](v0.9.md) | D9.1–D9.5 and D9.7 developed, D9.6 registry review pending | Install, update, debug, test, package and roll back on declared platforms |
| [v0.10](v0.10.md) | B10.1–4 and B10.6–8 developed, B10.5 physical checks pending | Deliver tested libraries and optional packages used by complete applications |
| [v0.11](v0.11.md) | Automated checks passed, real-device and human review pending | Take a learner from a blank browser file to a portable native project |
| [v0.12.0-beta.2](public-beta.md) | [Public prerelease](https://github.com/hassanraza-ai/jaba/releases/tag/v0.12.0-beta.2) | Six [native downloads](https://hassanraza-ai.github.io/jaba/install.html) and the [playground](https://hassanraza-ai.github.io/jaba/playground/) verified. Independent review still required for stable promotion |
| [v1.0](v1.0.md) | [Candidate review ready](release-review.md). [Local and CI replays passed separately. Hosts differ](candidate.md#relocated-clean-runner). Publication on hold for independent review and owner decisions | Freeze documented behavior after compatibility, reliability and release review |

## Live claims and handoffs

Check [the coordination rules](../AGENTS.md) before editing. Use one row per independent scope. Ready means available, Active means claimed, Paused means interrupted and Blocked means waiting on a dependency. Check the remote branch for newer work even when no claim is listed.

| Item and scope | State | Session and next check-in (UTC) | Last evidence | Next action |
| --- | --- | --- | --- | --- |
| [P8 editors](production/08-editors.md) · editor clients, debugger, tests, guide and project transport | Active | P8-solo · 2027-01-02 15:30 | Base 91b6586. Apple Silicon failed with Python 3.15 on locked client setup. | Repair reserved path validation and rerun desktop and package suites. |
| [S1.0.3](quality/runtime.md) · independent ownership, worker and foreign review | Ready | Independent reviewer | [Beta 2 handoff](production/01-audit.md#handoff), [packaged baseline](reliability-review.md) and [bae6de2 compiler handoff](quality/optimization.md#independent-review-handoff) | Claim a separate review document and pin the source and package before starting. Leave human sign-off pending. |

## How to execute and record work

1. Start a work item by marking it **In progress**. Reproduce the missing behavior with a small source file. Record design choices and update the relevant specification alongside code. Check [vocabulary](keywords.md) before adding syntax. Prefer existing terms and contextual forms.
2. Trace changes through scanning, parsing, type inference, ownership, IR verification, code generation, runtime, interpreter, browser and editor support as applicable. Exercise a good case, a rejected case and edge cases. Treat unexpected acceptance, lost source bytes, crashes, leaks and silent fallback as defects.
3. Run targeted tests locally. For compiler changes run formatting, strict Clippy and workspace tests. Use [native checks](../scripts/check.sh) and desktop CI for shared paths. For browser changes run [practice](../tests/practice.mjs) and [Chromium](../tests/playground.py). Keep earlier lessons and locked sample projects working. Record which hosts and versions were actually tested.
4. Mark an item [x] only after its stated checks pass. For partial results leave it open and name the missing case. Append evidence in its module with fixture paths, commands or CI links, measured outcomes and limits. Update this board on transitions. Keep source, release and Pages status separate.
5. Verify the authenticated account, commit author and committer are all `hassanraza-ai`. Keep commits scoped and fast-forward only. A milestone ends in a reviewed candidate. Release tags, deployments, marketplace uploads, paid infrastructure and license selection remain separate owner decisions.

## Persistent constraints

- [Participant testing](editor-study.md) is **pending by owner direction**. No recruitment or invented observations. Continue all independent work. Keep E2, spoken terminology and real accessibility acceptance open until evidence arrives.
- Track readability with prediction and correction tasks, productivity with first-run time, safety with rejection and cleanup tests, and speed with equivalent measured programs. State compatibility by host and capability. Never infer general parity from a single example.
- Keep the [Rust front end and C17 backend](evaluations.md) as the baseline. Reconsider a replacement only with reproducible gains, equivalent diagnostics, cleanup and supported platforms. Retain the expression compiler as a bounded Jaba-written experiment.
- For each failure preserve a minimal reproduction and fix forward or revert the affected change. Never overwrite user projects in a migration. Keep public archives, prior guide versions and exact matching runtimes recoverable.
