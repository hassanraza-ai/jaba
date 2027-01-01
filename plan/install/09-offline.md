# I9 · Standard, portable and classroom editions

[Programme](README.md) · [Coordination](../to-1.0.md)

Standard uses the OS installer. Portable keeps a paired kit in a relocatable directory without global changes. Offline Complete adds permitted dependencies, adapters, documentation and practice resources.

## Acceptance

- [ ] Inventory component sizes, licenses, digests, CPU and OS requirements. Distinguish optional providers, system SDKs and dependencies that need advance provisioning. Verify a downloaded bundle before use.
- [ ] Move the portable edition between two Unicode paths. Run a new project with the network disabled. Verify a read-only kit, writable per-user caches, no cross-user access and persistence of Pashto filenames.
- [ ] Rehearse teacher provisioning and two student accounts on a shared machine. Include an offline update, rollback and clean removal. Document USB extraction, font checks, keyboard alternatives and low-memory constraints.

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
