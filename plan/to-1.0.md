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
| [v0.10](v0.10.md) | B10.1–4 and B10.6–8 developed, B10.5 physical checks pending | Deliver tested libraries and optional packages used by complete applications |
| [v0.11](v0.11.md) | W11.1–3 verified, W11.6 developed, W11.7 assessed, W11.4–5 in progress | Take a learner from a blank browser file to a portable native project |
| [v1.0](v1.0.md) | S1.0.1 draft and S1.0.2 developed, S1.0.3–4 in progress, S1.0.5 review prepared, S1.0.6 repeatable on Ubuntu, independent verification pending, owner decisions pending | Freeze documented behavior after compatibility, reliability and release review |

## Live claims and handoffs

Check [the coordination rules](../AGENTS.md) before editing. Use one row per independent scope. Ready means available, Active means claimed, Paused means interrupted and Blocked means waiting on a dependency. Check the remote branch for newer work even when no claim is listed.

| Item and scope | State | Session and next check-in (UTC) | Last evidence | Next action |
| --- | --- | --- | --- | --- |
| [B10.4–6](v0.10.md) · independent optional source kit installation, scripts/provider_kit.py, tests/provider_kit.py and frames, ledger, gtk-editor workflows only | Active | local-kit-audit · 2026-12-31 18:35 | Base 2129976. Installed native kit passed all three independent builds and rejection checks with site packages disabled for the installer. | Verify standalone frames, editor and ledger in provider CI. No physical testing or distribution. |
| [S1.0.6](v1.0.md) · second Ubuntu builder, compare recorded components using GitHub CI | Active | jaba-kit · 2026-12-31 18:35 | Source digest verified. Local comparison tests detected a changed compiler and rejected an altered source tree. Clean Ubuntu rebuilds pinned to 1bb25f6. | Record host differences, package checks and outstanding operator review. |
| [S1.0.8](v1.0.md) · plan/release-review.md and board decision | Active | jaba-kit · 2026-12-31 18:35 | v0.6.0 published. Current checks use development revisions only. | Consolidate passed, failed, pending, deferred and external gates. No publication. |
| [S1.0.4](v1.0.md) · installed guide links, register replay, tests/first_session.py, host and guide checks | Active | jaba-kit · 2026-12-31 18:35 | 2129976 guide passed 93 local references, four fragments and offline browser checks. Register and package verification running. | Verify fresh Ubuntu, Windows, macOS and offline browser jobs. |
| [S1.0.3](v1.0.md) · private Linux review on packaged binary, reliability and benchmark CI, plan/reliability-review.md | Active | jaba-kit · 2026-12-31 18:30 | Shell and workflow syntax passed. Added scripts/reliability.sh and read-only packaged checks. | Inspect Ubuntu build, release-mode results and external review gaps. |
| [W11.5](v0.11.md) · practice offline cache, controls, build manifest, tests and browser CI | Active | jaba-kit · 2026-12-31 18:25 | 737cd8a passed 15 lessons then hit a CodeMirror field error in privacy before cache tests. Kept completion state on data tabs, added regression and error stacks. | Rerun privacy, interrupted upgrade, clear and export. |
| [W11.4](v0.11.md) · practice language switch, keyboard and touch, navigation, browser access tests | Active | jaba-kit · 2026-12-31 18:25 | b912f48 passed Chromium, Pixel profile, Firefox and desktop WebKit. The iPhone profile had no layout box before the suggestion became visible. | Rerun after waiting for layout and scrolling to the cursor. |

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
