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
