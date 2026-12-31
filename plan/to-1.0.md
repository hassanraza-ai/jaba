# Jaba from v0.7 to v1.0

[Design index](../PLAN.md) · [Published baseline](v0.6.md) · [Vision](vision.md) · [Editor evidence](editor-experience.md)

A Pakistani Pashto speaker should be able to learn, write, debug, package and maintain useful programs using a Latin or Pashto keyboard. Use a school register written in Jaba as the first continuous test. The terminal remains sufficient. Preserve Pashto source, ordinary Latin identifiers, explicit Roman conversion and existing spellings. Prefer safety when an optimization would obscure ownership.

## Delivery board

These are proposed development milestones. The published version remains v0.6.0. Each row links to its implementation checklist, prerequisites and exit evidence. Work through the rows in order with application and regression tests alongside each change. A later independent task can proceed while an earlier one needs external access.

| Stage | State | Outcome needed to advance |
| --- | --- | --- |
| [v0.7](v0.7.md) | Developed on main | Use structured collections, functions and clearer errors to build the [register](school-application.md) |
| [v0.8](v0.8.md) | Developed on main | Test ownership, concurrency and runtime boundaries and measure native costs |
| [v0.9](v0.9.md) | D9.1–D9.5 and D9.7 developed, D9.6 license pending | Install, update, debug, test, package and roll back on declared platforms |
| [v0.10](v0.10.md) | B10.2, B10.4, B10.6–7 developed, B10.5 physical pending, others in progress | Deliver tested libraries and optional packages used by complete applications |
| [v0.11](v0.11.md) | W11.7 assessed, W11.1–2 in progress | Take a learner from a blank browser file to a portable native project |
| [v1.0](v1.0.md) | S1.0.2 and S1.0.5 in progress | Freeze documented behavior after compatibility, reliability and release review |

## Live claims and handoffs

Check [the coordination rules](../AGENTS.md) before editing. Use one row per independent scope. Ready means available, Active means claimed, Paused means interrupted and Blocked means waiting on a dependency. Check the remote branch for newer work even when no claim is listed.

| Item and scope | State | Session and next check-in (UTC) | Last evidence | Next action |
| --- | --- | --- | --- | --- |
| [S1.0.5](v1.0.md) · plan/owner-review.md, new scripts/owner-inventory.py and S1.0.5 line/evidence only in v1.0.md | Active | owner-88e0 · 2026-12-31 18:05 | Base 1758d2c. Independent of local-kit-audit S1.0.2. | Check dependency notices, providers and decision gaps. |
| [S1.0.2](v1.0.md) · compatibility contract, S8 school upgrade, new scripts and tests only | Active | local-kit-audit · 2026-12-31 18:15 | Base 94e1f70. Published v0.6 archive available. | Replay old classroom data and verify restoration. S1.0.5 available separately. |
| [W11.2](v0.11.md) · playground project UI, draft storage, archive validation and tests | Active | jaba-kit · 2026-12-31 14:10 | Base a4c0623. Existing flat virtual files. | Exercise two tabs, cancellation, hostile archives and source round trips. |
| [W11.1](v0.11.md) · catalog matrix, practice engine, shared fixtures and browser checks | Active | jaba-kit · 2026-12-31 14:10 | Base b791666. Native packages and HTTP tests running separately. | Compare diagnostics and deterministic operations across both engines. |
| [B10.8](v0.10.md) · local index, examples/package-client, packages tests and guide | Active | jaba-kit · 2026-12-31 14:10 | [Client CI](https://github.com/hassanraza-ai/jaba/actions/runs/52972369797) at b791666. | Verify withdrawal, conflict recovery and two dependent libraries offline. |
| [B10.3](v0.10.md) · HTTP routes, web runtime, catalog, reference and loopback tests | Active | jaba-kit · 2026-12-31 14:10 | J3002 in the response list at cf84c0e. Applied an explicit copy. | [Rerun](https://github.com/hassanraza-ai/jaba/actions/runs/52971900680) at 4a559a3. |
| [B10.1](v0.10.md) · catalog, file I/O, dates, text, reference and tests | Active | jaba-kit · 2026-12-31 14:10 | [Bounded reads](https://github.com/hassanraza-ai/jaba/actions/runs/52968102393) passed. [Browser calendar](https://github.com/hassanraza-ai/jaba/actions/runs/52969363639) passed. | [Guide passed](https://github.com/hassanraza-ai/jaba/actions/runs/52970658166). Confirm final link checks after B10.3. |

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
