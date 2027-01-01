# I9 · Standard, portable and classroom editions

[Programme](README.md) · [Coordination](../to-1.0.md)

Standard uses the OS installer. Portable keeps a paired kit in a relocatable directory without global changes. Offline Complete adds permitted dependencies, adapters, documentation and practice resources.

## Acceptance

- [x] Inventory component sizes, licenses, digests, CPU and OS requirements. Distinguish optional providers, system SDKs and dependencies that need advance provisioning. Verify a downloaded bundle before use.
- [x] Move the portable edition between two Unicode paths. Run a new project with the network disabled. Verify a read-only kit, writable per-user caches, no cross-user access and persistence of Pashto filenames.
- [x] Rehearse teacher provisioning and two student accounts on a shared machine. Include an offline update, rollback and clean removal. Document USB extraction, font checks, keyboard alternatives and low-memory constraints.

## I9.1 · Read-only portable replay

- [x] Ran `python3 tests/portable_install.py KIT SECOND_KIT` on Ubuntu 24.04 x86-64 with Clang 18 provisioned, a read-only filesystem and kit, a writable temporary directory and networking disabled. Two isolated containers used unprivileged IDs 1000 and 1001 with the same development payload mounted at `/opt/زما ژبه` and `/media/د ژبې ټولګی`. Each created and ran a new project, installed a private copy, restored the missing guide, switched to the published Ubuntu beta, rolled back and removed the private copies. Both checked original source bytes and the kit inventory.
- First replay exposed a restrictive extraction mask on the older beta fixture. The second account could not read the manifest. For a trusted, verified classroom distribution, check that the intended users can traverse parent directories, read the kit and execute the compiler. Restore packaged modes in a fresh location and keep the kit read-only. Never open up a student's private directory. A fresh replay passed both accounts.
- This rehearsal used development CLI bd6ad9b plus the new management script. It does not certify portable SDK redistribution, device performance, Windows removable media, a school network or classroom observations.

## I9.2 · Private classroom folder

Use a clean trusted checkout, a staged native kit and its **manifest** digest. Build the [private editor bundle](../../editors/vscode/README.md) at the same revision, build the guide, run `sh scripts/playground.sh` and stage the site with `python3 scripts/pages.py`. Run the following from the repository root, replacing both digests with their own trusted values.

```sh
python3 scripts/classroom_bundle.py stage dist/kit dist/editor-kit dist/pages/playground dist/classroom --sha256 KIT_DIGEST
python3 scripts/classroom_bundle.py verify dist/classroom --sha256 CLASSROOM_DIGEST
python3 tests/classroom_bundle.py dist/classroom CLASSROOM_DIGEST
```

Keep the printed classroom digest separately. Check the transferred folder before opening START.html. It includes local instructions, a paired compiler and runtime, guide, examples, the private VSIX, source adapters, dependency notices, browser practice, catalog and workbook. The practice server binds only to this computer. Keep student work outside the distributed folder and stop the server after use.

- [x] A private Linux rehearsal used revision 93e1aca, an explicit kit digest, extension 0.6.4 and practice version `25cf9dd5ad05`. The folder contained 464 inventoried files, about 90 MiB on disk. A fresh manifest verified after relocation. Removing or modifying editor, WebAssembly and guide inputs failed verification. Chromium ran the score and loaded 13 lessons on a loopback server at 360 pixels. The browser policy blocked a direct file URL, so direct file navigation remains unverified here.
- The adapter must match the native revision. The script verifies the practice asset hashes against the supplied worker. Record the practice build separately since these hashes alone do not prove a source revision. The host SDK, Python, Tk, fonts, editors and marketplace credentials are excluded. No packaging decision here authorizes redistribution.

## I9.3 · Shared computer rehearsal

- [x] Two unprivileged Linux accounts shared one offline Ubuntu 24.04 container and the same read-only kits. Each account ran a project under `زما درس` and a separate `زما تمرين.jaba`, then switched versions, rolled back, ran the original again and uninstalled both copies. Neither could open the other account’s source, selection or private cache marker for reading or writing. Separate mode 0700 homes, cleared supplementary groups and private temporary storage are **host requirements**. Jaba does not create or secure the school accounts.
- [x] On f1941b9 the test used Clang 18, a development kit and v0.12.0-beta.1. A first attempt failed before running Jaba because the test script was owner-only. The test harness itself must be readable to both accounts. The successful run used a read-only container, disabled networking and a 550 MiB executable temporary filesystem. That size is a test allocation, not a measured minimum.

To reproduce from a trusted checkout, use a prepared local Ubuntu 24.04 image with Python 3.12, Clang 18 and build-essential. Independently verify both extracted kits and their manifest digests before mounting them. Set DEV and BETA to absolute paths and IMAGE to the local image name. Use a disposable container only. The harness creates scratch homes and drops privileges **before** running either compiler or manager.

```sh
docker run --rm --pull never --network none --read-only \
  --tmpfs /tmp:exec,size=550m,mode=1777 \
  -v "$DEV:/opt/زما ژبه:ro" -v "$BETA:/beta:ro" \
  -v "$PWD/tests/classroom_accounts.py:/test.py:ro" \
  "$IMAGE" python3 -I /test.py '/opt/زما ژبه' /beta
```

### Teacher checklist

1. Match the host architecture. Provision the native build tools and run `jaba halat --native` before disconnecting. For students using only browser practice, prepare a compatible browser and the local Python server. Tk is optional.
2. Copy the verified folder from USB into a fresh location. For an archive, preserve executable modes and directories on extraction. If removable media disallows execution, copy to an approved local filesystem. Verify again against the independently retained classroom digest. Protect the original as read-only.
3. Prepare private login homes and writable space for projects, caches and temporary output. Budget space for both versions and a staged copy during an update. The f1941b9 Ubuntu folder used about 90 MiB on disk, including 84 MiB for the kit, 792 KiB for adapters and 5.2 MiB for practice. The native kit includes 173 dependency notice entries. The adapter contains eight dependency notices. Review those texts and Jaba's own rights before sharing outside the authorized group.
4. In each profile check that `ژبه`, `وليکه` and `سلام دنيا` render with joined letters. If glyphs are missing, have the administrator install a permitted Pashto-capable font. Try the Latin keyboard path with `jaba walika salam.jaba`, type `walika` and press Tab. Use one editor or browser tab at a time on constrained machines. Physical keyboard, font and low-memory performance still need device checks.
5. Take the computer offline and run a greeting. Upgrade one profile, rehearse rollback and check the other profile before changing the shared copy. Save student work separately and stop the practice server after class. Do not serve a directory containing student work.

These are scripted rehearsals. Classroom observations, Windows media, macOS removable volumes, offline SDK redistribution and minimum hardware measurements remain open.

### Auditable components

- [x] New classroom builds include COMPONENTS.json. The original 464-file f1941b9 folder still verified. Restaging those inputs produced 465 inventoried files, manifest SHA-256 `7fe28849516c2791aa9190d8b6b4b91ede0c968b252ee32c2c4c8faca1670ee8`. The relocation test checked per-component file counts and sizes, rejected changes to the inventory and passed the local WebAssembly exercise.
- Each component lists its total file bytes, SHA-256 of its sorted relative-path and hash mapping, and the location and digest of its license index or notice text. Individual file hashes remain in classroom.json. The report records host, architecture, prerequisites and update policy. No redistribution rights are inferred from a dependency license or local digest.

| Component in the test | Bytes | Notice file | Update path |
| --- | ---: | --- | --- |
| Native tools, runtime, examples and guide | 85,353,297 | kit/notices/DEPENDENCIES.txt | Verified host-matched kit |
| Private adapters | 594,214 | adapters/bundle.json and adapters/notices | Rebuild at the same revision |
| Browser practice | 5,260,413 | practice/notices.txt | Replace the full worker and its matching assets |

The school administrator must obtain OS build tools from each platform vendor. No LLVM, Microsoft or Apple SDK redistribution is proposed. Keep optional Python, Tk, fonts, browsers, editors and device providers on their normal update channels. The separate frozen manager needs its own Python, Tcl/Tk, freezer and platform dependency notice review before distribution.

### Classroom resource checks

On Ubuntu 24.04 with Clang 18, the 2391d39 classroom CLI passed a native health build, new project, offline check and greeting with 1024, 512 and 256 MiB **per-process virtual address limits**. Applied `prlimit --as` to the test shell and child processes. At 256 MiB, GNU time reported a peak resident set of 182,840 KiB. Container cgroup counters did not confirm the requested whole-machine cap, so these measurements cannot establish the minimum RAM for a computer or browser. Test the entire lesson on the intended school hardware before deployment.
