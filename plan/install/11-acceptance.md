# I11 · Acceptance and release evidence

[Programme](README.md) · [Coordination](../to-1.0.md)

Keep a matrix per exact source, compiler, runtime, installer digest, OS, architecture, privilege scope and editor version. Separate developer builds from tested downloads. Record failing rows and fixed revisions.

## Acceptance

- [ ] For every supported installer start with no Jaba, install, open a fresh shell without prepending the kit, run jaba --version, create a greeting, check, build and run. Repeat from a GUI started outside the shell and a path with Pashto characters.
- [ ] Measure prepared-host first program under five minutes. Track download and cold prerequisites separately. Verify offline use, missing tools, editor conflict, interrupted update, rollback, reinstall, uninstall and unchanged user work.
- [ ] Require platform CI for all four targets and independent replay of exact candidate bytes before promotion. Attach real evidence for screen readers, keyboards and devices separately. Keep the consented study pending.

## First development checks

| Host and channel | Evidence | Remaining scope |
| --- | --- | --- |
| Ubuntu 24.04 x86-64 | Private dpkg root, Clang 18, CLI project, native run, LSP and purge. See [I3](03-platforms.md). | Cold prerequisites and independent replay |
| Windows x64 | [Hosted setup](https://github.com/hassanraza-ai/jaba/actions/runs/53087948705) and per-user registration | Clean SDK provisioning and physical-device checks |
| Both Mac architectures | Same run, installed package, fresh zsh lookup and removal | Hardware and independent replay |
| Linux development checkout | Workspace formatting, strict Clippy and 69 Rust tests passed. [Client evidence](06-clients.md). | Physical keyboards and human study remain pending |

### System installation checks

- [x] [Hosted recovery at 23b3410](https://github.com/hassanraza-ai/jaba/actions/runs/53089512166) passed with the Tk manager and portable kit. The [native compiler and CLI workflow](https://github.com/hassanraza-ai/jaba/actions/runs/53088217784) passed on 0f4e0ac.
- [x] Run `tests/system_install.py` only on a fresh GitHub-hosted Ubuntu machine. Pre-provision the C toolchain, install via apt without downloads, verify the manifest, native health, language server, greeting and cleanup. Record the time from install to first output and keep the project.
- [x] Rehearse the all-users Windows installation in Program Files on the disposable runner with a registry-derived PATH and without the preloaded Visual Studio developer environment. Check removal and retained user settings independently of the per-user setup.

- [First APT attempt](https://github.com/hassanraza-ai/jaba/actions/runs/53089851442) stopped before installation. With `--no-download`, Ubuntu APT reported an internal non-absolute pathname for the local Debian file despite receiving an absolute path. Keep the normal local package invocation and use `unshare --net` to isolate the process instead.
- [Windows machine check](https://github.com/hassanraza-ai/jaba/actions/runs/53089851452/job/164398629802) passed the Program Files installation, registry-derived PATH, build with the developer variables removed and restoration. Visual Studio C++ tools, the SDK and Clang were already installed on the runner.

- [x] [Corrected hosted APT transaction](https://github.com/hassanraza-ai/jaba/actions/runs/53090587589/job/164400961242) at 9a678a1 completed in **6.17 seconds** from apt invocation to the greeting. This includes a private link check, project creation and offline check. Required tools were already installed. The package checksum was `086b199ca15503ed492a5b18575d66921db5af785c22401cd83493746488fc85`. The language server responded, purge removed the registration and source bytes survived. Separately an offline local Ubuntu 24.04 container prepared with Clang 18 delivered the greeting in **4.893 seconds** with the 040d105 development kit. Neither timing includes downloads, cold SDK installation or learner time.
- [x] [Both Mac architectures and Windows setup](https://github.com/hassanraza-ai/jaba/actions/runs/53089851452) passed on 93e1aca. [Preview conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53090587498) passed on 9a678a1. The integrated local build at 040d105 passed private adapter packaging, classroom relocation, both offline accounts, manager, editor CLI, native health and six download comparisons. The classroom manifest SHA-256 was `78e10ce65a52b866b504c0ec03ddcf5c2375c3c7e0301f9298db95510a4b5896`.

### Integrated development build f1941b9

All rows below use [f1941b953dc9efe4fc8211e69a1a5a7d2bb122d6](https://github.com/hassanraza-ai/jaba/commit/f1941b953dc9efe4fc8211e69a1a5a7d2bb122d6) and the development compiler with its native runtime. The manifest pins those two binaries. These are evidence for the workflow runs only. Local packaging and hosted packaging can produce different bytes. Do not use these hashes for the public beta or to authorize an install.

| Hosted job | Installer scope | Installer SHA-256 | Kit manifest SHA-256 |
| --- | --- | --- | --- |
| [Ubuntu 24.04 x64](https://github.com/hassanraza-ai/jaba/actions/runs/53106443117/job/164450589594) | apt, system | `979c09236fd573024c822aff85a81d36678bae56f14856cb96368d013a185ab6` | `d119565df7a021aa0b8ad1613b4575adb1224c24784a4d6b4c963ceb11b097ba` |
| [Windows Server 2025 x64](https://github.com/hassanraza-ai/jaba/actions/runs/53106443131/job/164450589993) | Setup, current user and all users | `f96783d58e9847f95b00e03c2b36bf47e36a51ad2a355b9a60fc782728025fd5` | `6050da70394cc5a04597d75063d36476ff7364a44c36ab52e30b12061de75db4` |
| [macOS 15 Apple Silicon](https://github.com/hassanraza-ai/jaba/actions/runs/53106443131/job/164450589781) | Installer, system | `710b1bcbd374d8f5b65954107ce8b061fe7defc642906f6bc8f5740318069e21` | `6b779e8ed211aaa5c73234d1a8e3fe68a8782b825ba33e93447fdbd425302834` |
| [macOS 15 Intel](https://github.com/hassanraza-ai/jaba/actions/runs/53106443131/job/164450589955) | Installer, system | `64380e9a06e1d95c7e89b15645914d7e2b894a2116b7744b3a0464c0e5b4e5c9` | `31811e0faf9bc3232af6a956d2fb29ecb90a771384922c4eb08badb638b12a2b` |

- [x] Prepared Ubuntu took **4.98 seconds** from apt invocation through the first greeting, including a private compile, project creation and offline check. Language server, purge and source retention passed. Windows and both Mac architectures passed discovery, repeated connection, collision and removal tests, installer registration, native greeting and removal. The setup tests use disposable environments. No cold SDK installation time or human usability result has been measured.
- [x] Local f1941b9 rehearsal. The Ubuntu classroom inventory covered 464 files with SHA-256 `5716f06ee021526eb78269dc715aa55a99ed1f72705c0fe2797542e6ecc91492` for the classroom manifest. It included adapter 0.6.4 and practice build `25cf9dd5ad05`. Rechecked transfer errors, workbook, native probe, Tk manager, editor setup, separate read-only mount points and six original beta package checksums. [Shared-account and desktop fixtures](https://github.com/hassanraza-ai/jaba/commit/95001b188c8095c6de896a1c9a10b937ef60293d) replayed these Linux kits locally. The GIO fixture used the local Debian package SHA-256 `f19e969b5ef450a9fc016b477f445d0b768a20b246bf4b02e7331ce000ab3023`.

- [x] Seven hosted workflows passed on the implementation revision. [Offline documentation](https://github.com/hassanraza-ai/jaba/actions/runs/53106443126), [editor hosts](https://github.com/hassanraza-ai/jaba/actions/runs/53106443172), [offline kit recovery](https://github.com/hassanraza-ai/jaba/actions/runs/53106443117), [browser sandbox](https://github.com/hassanraza-ai/jaba/actions/runs/53106443070), [desktop packages](https://github.com/hassanraza-ai/jaba/actions/runs/53106443131), [Linux conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53106443221) and [desktop conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53106443051). The subsequent local fixtures and plan updates did not change the product code.

### Handoff

The first development pass covers I1–I11. Keep full programme acceptance open. Remaining engineering includes existing installation conflicts, clean SDK provisioning, additional client integrations, standalone GUI and platform file handling. These can be taken in separate board claims.

- **Device evidence** requires clean Windows and Mac images without developer tools, real desktop sessions and accessibility hardware. Hosted SDKs and scripted fixtures cannot establish first-time learner performance. Chromium policy here blocked opening `START.html` directly with a file URL. The isolated loopback rehearsal passed.
- **Independent evidence** requires a reviewer to repeat installation against the exact candidate bytes after candidate selection. The separate S1.0.3 ownership review remains available on the board. Participant testing stays pending by owner direction.
- **Distribution** requires a license and redistribution decisions, signing identities, channel or marketplace authority as applicable and explicit release or Pages approval. No beta files, public packages or hosted site were replaced.

### Cold Ubuntu rehearsal

- [x] Started a fresh Ubuntu 24.04 amd64 container (local image 6226d003cc97) with no Jaba or Clang 18. Used the private development .deb SHA-256 `38c577131fe7b61747e4f15c5d6ee98120b374b38809a87f144dcd458a22db2d`, built with the df318d1 compiler and local manager changes subsequently committed in f9a8c58. The archive was already on disk. This is a separate test from the CI matrix.
- The first run spent 14 seconds on indexes. APT fetched 150 MB of packages in 56 seconds. Dependencies and Jaba finished installing 80 seconds after starting. A non-root account with only /usr/bin and /bin on PATH ran native health, created a greeting in a Unicode path, checked offline, built, ran the executable and used the CLI to run it again. Both printed **سلام دنيا** by 82 seconds. Purge left the source in place. This excludes downloading the base image and Jaba package, and is not a measured learner session.

- [x] Repeated with `bash tests/cold_ubuntu.sh PACKAGE.deb SHA256` using the same file. The clean run took 13 seconds for indexes, 58 seconds for the dependency downloads and 84 seconds in total through the first exercise. Removed the kit, installed it again from the local package with the SDK retained, ran the original project and purged again. The command was removed and SHA-256 of src/main.jaba still matched.

### Second-pass results

- [x] [Windows x64](https://github.com/hassanraza-ai/jaba/actions/runs/53108890546/job/164458146556) on df318d1. Installer SHA-256 `9e0e5a30c548a97a5d7029723b5cb2dd11825239d3aa9e458d58d97f08098223`. Prepared install through explicit build and greeting took 3.98 seconds for one user and 3.45 seconds for the machine. Missing guide repair, conflict refusal and a later personal PATH addition passed. A rejected folder is a different check from canceling the interactive wizard.
- [x] [Apple Silicon](https://github.com/hassanraza-ai/jaba/actions/runs/53108890546/job/164458146896) on df318d1. Installer SHA-256 `4b7493519d85c8750f30db022b567beb143aebdaf272c64280f49141503db06f`. Existing entry preservation, login discovery, native build and removal passed. Prepared install through greeting took 3.09 seconds. The [standalone Apple Silicon GUI](https://github.com/hassanraza-ai/jaba/actions/runs/53109403732/job/164459737724) also passed on f9a8c58.
- [x] Integrated Linux development kit 2391d39. Manifest SHA-256 `159e53be251d1756c5dc60f732fbb6f72c088f87b7a95b30129aacc3f33a7d88`. Local Ubuntu package SHA-256 `6bce06fb9250b93e6f14ccba2454ff91b871338895761230697672e39a1c20e7`. The 467-file classroom folder had manifest SHA-256 `5ef0df4f3c1b86fc1a71d3b5d002bd658055d8dcffefaa4d1eac356d64c21415`. Replayed native health, client profiles, signed and manual import, recovery, Tk, standalone launch, Linux desktop metadata, WebAssembly workbook, classroom verification and chooser. These are development test hashes only.

- [x] Separate Ubuntu 24.04 GUI replay. Installed the 2391d39 Debian package with apt, Xvfb and Tk. Disconnected the container from its network. UID 1000 with a fresh home and standard PATH opened the installed GUI, checked the native linker, created a project under a Pashto path and used the viewer's actual Check and Run handlers. `tests/gui_install.py` measured 2.37 seconds from Tk startup through the greeting and verified unchanged source. The two prompts were automated. Purge removed the command.
