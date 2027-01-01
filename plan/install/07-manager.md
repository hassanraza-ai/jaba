# I7 · Jaba Manager

[Programme](README.md) · [Coordination](../to-1.0.md)

Build a thin graphical client of the same local services used by the terminal. The GUI is optional. A headless machine must still support setup and maintenance.

## Acceptance

- [x] Show installed release, active channel, runtime and native status, editors and a plain-language repair. Include Pashto and English strings and keyboard navigation.
- [ ] Verify logical focus order, accessible labels and mixed-script readability with real keyboards, displays and screen readers.
- [x] Support selecting a kit, repair, rollback, editor connection, opening the guide and creating a first project. Preview changes and confirm elevation or removal. Keep the user in control of updates.
- [x] Test cancellation, slow or failed work, offline startup, missing dependencies, keyboard-only use and recovery. Never report success solely because an installer process launched.

## I7.1 · Optional graphical preview

In a trusted **development** kit run `python3 scripts/jaba_manager.py` using Python 3.11 or later with Tk. On Windows use `py -3` in place of `python3`. On Ubuntu the optional GUI needs `python3-tk`. There is no GUI prerequisite for the compiler or editor CLI. The published beta predates this preview.

- [x] The local view checks the kit inventory before invoking its own compiler. It shows the kit ID, runtime, build driver, PATH status and available editor commands. **Build check** requests a private compile. **New project** creates a starter in a new directory. **Guide** opens the local index.
- [x] Choose Neovim, Helix or Vim and review the target files before confirming. Private management can import this kit, list, select, repair or roll back an existing copy. It never elevates or downloads. A private selection affects the optional manager's run command. The top panel always checks the kit that launched the GUI.
- [x] `xvfb-run -a python3 tests/manager_ui.py KIT` exercised real Tk widgets in a disposable profile with scripted dialog responses. A canceled edit left the folder unchanged. Project creation, connect, disconnect, private installation, restoration and an unavailable rollback passed. The local UI host had no Clang 18 on PATH. Successful native linking has separate Ubuntu evidence.
- See the standalone manager checks below for later work. No settings changes were made to the user's personal profile.

## Standalone manager

Build on the target OS in a separate virtual environment with Python 3.11–3.13, Tk and PyInstaller 6.16.0. Use an independently verified development kit built from the same source. Replace KIT and DIGEST with the kit path and its manifest SHA-256.

```sh
python -m pip install pyinstaller==6.16.0
python scripts/manager_package.py KIT dist/desktop --sha256 DIGEST
```

Keep the generated kit and JabaManager siblings together. Open JabaManager/JabaManager on Linux, JabaManager/JabaManager.exe on Windows or JabaManager.app on macOS. No separate Python install is needed on the learner computer. Native compilation still uses the host's toolchain. This is a private, unsigned build. Signing, runtime notices and release review are separate.

- [x] On Debian 13, `tests/manager_package.py` froze the GUI and launched it from a Pashto path with only /usr/bin and /bin on PATH. The first build missed Tcl 9 libraries on this Python distribution. The new builder explicitly includes those libraries from the interpreter when present. The standalone launch and inventory recheck passed. The Ubuntu declaration of native requirements still applies to the corresponding kit.
- [x] `tests/manager_ui.py` tested Tab movement, an Escape interruption of a slow subprocess, canceled and accepted dialog responses, private repair and confirmed removal, no-op rejection of unavailable rollback, file trust prompts, and recovery. Stop is available while reading, checking or running. It cannot interrupt a file update already confirmed. During a write the manager finishes the transaction first.
- The title identifies the launching kit. Channel and compiler are visible with native status and repair text. Editor options now include Emacs and Sublime. The personal copy list distinguishes current and previous. Physical screen reader and mixed-script review, and signed binaries remain outside this automation.

- [x] [Windows interactive installation and GUI](https://github.com/hassanraza-ai/jaba/actions/runs/53110756386/job/164463923985), [installed Linux GUI](https://github.com/hassanraza-ai/jaba/actions/runs/53110756432) and [Apple Silicon standalone GUI](https://github.com/hassanraza-ai/jaba/actions/runs/53109403732/job/164459737724) passed. The frozen build is separate from the normal development package. A standalone startup test verifies pairing and loading. A GUI first-run test drives the installed kit through a new project, native link and execution.
