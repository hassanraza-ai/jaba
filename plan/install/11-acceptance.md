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
| Ubuntu 24.04 x86-64 | Private dpkg root, Clang 18, CLI project, native run, LSP and purge. See [I3](03-platforms.md). | Whole-machine apt and cold prerequisites |
| Windows x64 | [Hosted setup](https://github.com/hassanraza-ai/jaba/actions/runs/53087948705) and per-user registration | Ordinary non-developer shell, administrator scope |
| Both Mac architectures | Same run, installed package, fresh zsh lookup and removal | Hardware and independent replay |
| Linux development checkout | Workspace formatting, strict Clippy and 69 Rust tests passed. [Client evidence](06-clients.md). | Physical keyboards and human study remain pending |

### System tests in progress

- [x] [Hosted recovery at 23b3410](https://github.com/hassanraza-ai/jaba/actions/runs/53089512166) passed with the Tk manager and portable kit. The [native compiler and CLI workflow](https://github.com/hassanraza-ai/jaba/actions/runs/53088217784) passed on 0f4e0ac.
- [ ] Run `tests/system_install.py` only on a fresh GitHub-hosted Ubuntu machine. Pre-provision the C toolchain, install via apt without downloads, verify the manifest, native health, language server, greeting and cleanup. Record the time from install to first output and keep the project.
- [ ] Rehearse the all-users Windows installation in Program Files on the disposable runner with a registry-derived PATH and without the preloaded Visual Studio developer environment. Check removal and retained user settings independently of the per-user setup.
