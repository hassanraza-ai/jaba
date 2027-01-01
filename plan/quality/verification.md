# Q5 · One revision across platforms

[Quality index](README.md) · [Build comparison](../candidate.md) · [Version review](../v1.0.md)

A green compiler run on one commit and a browser pass on another leave the combined build untested. Use a full immutable development SHA to rehearse evidence collection. Only an owner-selected build can enter final review.

- [x] Collect GitHub Actions results by exact SHA and workflow file for Ubuntu native, desktop, installed packages, guide, browser, Safari and packaged reliability. Fail closed on wrong repository, revision, missing jobs, failed, cancelled or unfinished work. Preserve run URLs and attempts. Test mixed and incomplete observations offline.
- [x] Run the core matrix on one development revision and record the result. Check optional provider and editor workflows separately for intended channels. Keep the old pinned 1bb25f6 rebuild distinct from a build of the reviewed revision.
- [ ] For the selected candidate repeat installation, greeting, repair, school, shop, rollback and clean removal across Ubuntu, Windows and both Mac architectures. Confirm CLI, LSP, VSIX, docs and playground identify compatible revisions. Record all unsupported combinations.
- [ ] Rebuild the actual candidate twice on clean hosts. Match compiler, linker, system packages, Rust, Cargo inputs, paths and epochs. Explain every artifact difference. Require independent operator verification and approved provenance before distribution.

A run ID identifies a workflow. It cannot establish artifact identity or manual approval. Keep raw evidence by revision. Link [Q1](identity.md) inventories to their own test logs. Supersede a failure only with an explained repair or recorded infrastructure retry.

## How to check a development revision

Use the [read-only collector](../../scripts/quality_evidence.py) with Python 3.12 and an authenticated GitHub CLI. Run from a trusted checkout. The collector never dispatches, retries or edits a workflow.

```sh
python3 tests/quality_evidence.py
python3 scripts/quality_evidence.py da1f3c1ee228d7e89c18691336b24ffb8438ffea
```

Exit 0 means all eight automated workflows and all eleven expected jobs passed on the same main revision. Exit 2 with JSON means absent, pending, failed or incomplete checks. Any malformed or unavailable response stops collection. A run list or attempt with more than 100 entries needs a separate review. A full rerun must contain every expected job for its attempt. Multiple matching runs must all pass. Review earlier failures even when the latest attempt succeeds. The collector does not authenticate package signatures, prove a test is sufficient or authorize distribution.

[Offline tests](../../tests/quality_evidence.py) passed an eleven-job fixture and rejected 17 cases including wrong repository, mixed SHA, wrong attempt, missing jobs, skipped checks, a second failed run and cancellation. A live check of 6391323 confirmed the three package jobs and recovery but returned 2 for incomplete coverage. Keep observations from other revisions out of this matrix.

### Integrated development run

The [shop revision](https://github.com/hassanraza-ai/jaba/commit/da1f3c1ee228d7e89c18691336b24ffb8438ffea) is a development rehearsal. Push checks cover native, desktop and browser. Manually dispatched test workflows cover kits, offline guide, system Safari, packaged reliability and recovery. No participant, signing or deployment action. All eight workflows and eleven expected jobs passed on the first attempt. See the [recorded observation](matrix-da1f3c1.json).

On local Ubuntu 24.04 x86-64, a locked offline workspace build, strict guide and 173 dependency notices produced a 379-file kit for that source. Its manifest SHA-256 is `cb1052342ae8dab9c7b0880cd6676a370274075dcd0af30bb334d4811b953b41`, compiler `96aeb211e7f5154ebf6c3637c9286b2fe54771bec16a5fdb13a48e4338de3a23` and runtime `12e7dc555673f383ba172b80457a2435ec365a3f87038813303570464d315808`. The installation passed the [identity test](../../tests/kit.py), [shop](../../tests/shop.py), [school session](../../tests/first_session.py), [classroom backup and restore](../../tests/classroom_upgrade.py) and [offline recovery](../../tests/kit_manager.py) with the digest-checked public v0.6.0 archive. Results include 93 guide references, 54 register inputs and 61 expected lines, four migrated IDs, both schema readers, 64 standalone runs on two compilers, interrupted update recovery, rollback, configuration preservation and removal.

The installed compiler additionally passed the [offline terminal](../../tests/terminal.py), [editor contract](../../tests/editor-contract.py), 144 LSP interactions, 14 executable guide lessons and [source installation](../../tests/provider_kit.py) of frames, editor and ledger, with the base greeting before, between and after. These provider tests covered independent builds. Full optional provider execution, actual editor host extensions and physical devices require separate channel checks before distribution.

### Automated results by workflow

The [collector at ce38861](https://github.com/hassanraza-ai/jaba/blob/ce38861565cf354eb3147cea5c6ad7c3ca654303/scripts/quality_evidence.py) read the completed jobs for da1f3c1. This revision includes the new runtime, diagnostic and shop changes. Later collector and review changes are outside that source revision.

| Workflow | Verified jobs |
| --- | --- |
| [ci](https://github.com/hassanraza-ai/jaba/actions/runs/53064161151) | [linux](https://github.com/hassanraza-ai/jaba/actions/runs/53064161151/job/164316036986) |
| [desktop](https://github.com/hassanraza-ai/jaba/actions/runs/53064161049) | [desktop (macos-15-intel)](https://github.com/hassanraza-ai/jaba/actions/runs/53064161049/job/164316036758), [desktop (windows-2025)](https://github.com/hassanraza-ai/jaba/actions/runs/53064161049/job/164316037022) |
| [kits](https://github.com/hassanraza-ai/jaba/actions/runs/53064179732) | [package (macos-15, macos-aarch64)](https://github.com/hassanraza-ai/jaba/actions/runs/53064179732/job/164316103207), [package (windows-2025, windows-x86_64)](https://github.com/hassanraza-ai/jaba/actions/runs/53064179732/job/164316103474), [package (macos-15-intel, macos-x86_64)](https://github.com/hassanraza-ai/jaba/actions/runs/53064179732/job/164316103632) |
| [guide](https://github.com/hassanraza-ai/jaba/actions/runs/53064183220) | [offline](https://github.com/hassanraza-ai/jaba/actions/runs/53064183220/job/164316113426) |
| [playground](https://github.com/hassanraza-ai/jaba/actions/runs/53064161090) | [browser](https://github.com/hassanraza-ai/jaba/actions/runs/53064161090/job/164316036729) |
| [safari](https://github.com/hassanraza-ai/jaba/actions/runs/53064186619) | [safari](https://github.com/hassanraza-ai/jaba/actions/runs/53064186619/job/164316126031) |
| [reliability](https://github.com/hassanraza-ai/jaba/actions/runs/53064176692) | [package](https://github.com/hassanraza-ai/jaba/actions/runs/53064176692/job/164316093156) |
| [recovery](https://github.com/hassanraza-ai/jaba/actions/runs/53064190170) | [recovery](https://github.com/hassanraza-ai/jaba/actions/runs/53064190170/job/164316137305) |

All three desktop package jobs verified the manifest, compiler, runtime, server and native linking. Both Windows formats and the Intel and Apple Silicon packages replayed 54 inputs against 61 register output lines, including rollback. Ubuntu exercised the shop, native tests, debugger and virtual providers. Shop replay on other systems and signed artifact comparisons are still required for the actual candidate. Optional editor host packages, all third-party services and physical equipment are outside this matrix.
