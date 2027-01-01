# Jaba 1.0 candidate decision

[Public beta v0.12.0-beta.2](public-beta.md) is available for testing. v0.6.0 remains the stable download. The 1.0 release decision stays open.

**Hold stable 1.0 publication.** The repository is ready for a development review. No public 1.0 build, release tag, marketplace listing or deployment has been approved. [v0.6.0](v0.6.md) remains the published baseline. Both the development compiler and the older archive can print 0.6.0. Use the source revision, target, manifest and runtime digest to identify a build.

[Delivery board](to-1.0.md) · [Acceptance checklist](v1.0.md) · [Owner decisions](owner-review.md) · [Recovery procedures](compatibility.md)

## Evidence by decision

The [clean installer run](https://github.com/hassanraza-ai/jaba/commit/21299761beb211a70e1370991ea469beb3902419), [packaged reliability run](https://github.com/hassanraza-ai/jaba/actions/runs/53010632264/job/164139287674), [complete browser run](https://github.com/hassanraza-ai/jaba/actions/runs/53014236280/job/164151319549) and [rebuilds](https://github.com/hassanraza-ai/jaba/actions/runs/53011371913) cover distinct development revisions. The full matrix still needs to run on a single selected candidate. Repeat the matrix for an owner-selected, frozen source revision before authorizing distribution.

| Area | Disposition | Evidence and limits |
| --- | --- | --- |
| Language and migration | Passed the development rehearsal | [Draft reference](spec-v1/README.md) covers 32 numbered rules. [S8](school-application.md) and [compatibility checks](compatibility.md) covered 16 old programs in both build modes on both Linux compilers, four browser lessons, locks, diagnostics and classroom backup and restore. Freeze is pending. |
| Native runtime | Automated checks passed | [Packaged review](reliability-review.md) lists the tested release-mode paths and exclusions. Independent memory, scheduling and foreign boundary review remains required. |
| Installations and guides | Passed on designated clean hosts | [Host evidence](v1.0.md) records each package format and source separately. Ubuntu x86-64, Windows x64 and macOS on Intel and Apple Silicon passed their installed checks. Other combinations remain experimental. |
| Browser | Automated checks passed | [Practice](v0.11.md) has 15 original lessons, a separate 13-lesson Pashto workbook and the S7 data round trip. Of 173 catalog operations, 105 run directly, nine use virtual behavior and 59 require native tools. The optional [remote service](native-sessions.md) is deferred. |
| Editors and devices | Partial | [Private VSIX 0.6.3](v0.9.md) passed offline VS Code and VSCodium workflows. D9.6 has [licensed local packages](install/06-clients.md) and needs registry review. [GTK and SDL](v0.10.md) checks used virtual equipment. Separate source kits for the editor, ledger and dataframes passed independent installation. B10.5 physical checks and real input devices remain open. |
| Build and recovery | Three runner builds agree, local build differs | [Rehearsal](candidate.md) uses the unsigned 1bb25f6 Ubuntu development kit. Recovery was local. [Three path comparisons](v1.0.md#why-the-build-root-matters) show that checkout and registry paths affect the binaries. The archived site and public downloads remain unchanged. Independent operator verification and an approved signing identity are outstanding. |
| Human acceptance | Pending by owner direction | [Study](editor-study.md) is on hold. No recruitment. Require consent and real observations before accepting Pashto wording, keyboard comfort, screen reader behavior, greeting and typo-repair targets. |
| Rights and support | Prepared for owner review | [Inventory and decision list](owner-review.md) includes licensing, contributions, maintainers, security intake, channel rights, third-party notices and provider permissions. The owner approved Apache-2.0 for original Jaba work and distribution of beta 2 on GitHub and Pages. Support windows, stable distribution and additional registries remain open. |

## Failures and open risks

* The first browser rehearsal offered an update before the first worker activated. A later run failed to reopen a project offline. Practice now waits for activation and ignores local project fragments when selecting a static asset. The [offline test](../tests/practice_offline.py) covers interruption, recovery, a second open tab, export and clear.
* The iPhone profile lost its floating completion list. A button now opens a list with explicit tap targets. The next test inserted the chosen word next to an existing program because a desktop shortcut left it in place. The [access test](../tests/practice_access.py) now verifies the initial text before checking the replacement. [Safari on macOS](https://github.com/hassanraza-ai/jaba/actions/runs/53014423828/job/164151966685) passed separately. Real Android and iOS devices and assistive technology remain unverified.
* Two clean workers and a [third build from different directories](candidate.md#relocated-clean-runner) matched the [runner record](candidate-linux-ci.json). The local environment reproduced its own record. The [cross-host comparison](candidate.md#comparing-the-runner-record) still differed with paths remapped. Compare matching system packages before recommending release. Retain the original and CI records and compare host details before treating any archive as interchangeable. The native review archive and the installer kit have different layouts. Both are unsigned.
* The performance comparison found a slower school request than the C reference on the measured machine. See [recorded samples](reliability-review.md) for medians, tails and tooling. The checks do not justify general speed parity.
* The issue tracker was empty at the initial review on 2026-12-31. Recheck it before making a decision. The review covers unsigned local builds. Remote service operation, public rollout and participant observations are outside the rehearsal.

## Upgrade and support limits

1. Keep an untouched copy of the old toolchain, project, manifest, lock, vendor files and data. Preserve editor settings and export each browser project separately. Keep a second copy outside the browser.
2. Test a private copy using matched compiler and runtime files. Check with the original toolchain first. Run `jaba badlawal` for a preview. Apply only reviewed changes in the copy and check offline locked builds, output, diagnostics and dependency hashes. Use a fresh output path if a previous build receipt remains.
3. Follow [the school migration](compatibility.md#school-upgrade-rehearsal) for classroom data. Never reuse the old SQLite path for the numeric-ID register. Both schemas say version 1. Reconcile duplicate names, missing marks, absence and zero before switching. A prior overwrite cannot be reconstructed from a later backup.
4. Roll back the complete installation, project and data snapshot together. Recheck the old program with its original reader. Keep failed artifacts and input copies for investigation. A public rollback needs separate approval.

## Conditions for reconsideration

Record the exact revision and supported host list. Resolve any failing checks, investigate any mismatched hashes and rerun from clean machines. Obtain independent code and package verification. Complete or explicitly defer the owner-controlled gates with support limits recorded. Review dependency notices and distribution rights for the actual artifacts. Get explicit approval for each release, signing, publication or deployment action. This document grants none of those permissions.
