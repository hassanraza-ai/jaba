# I7 · Jaba Manager

[Programme](README.md) · [Coordination](../to-1.0.md)

Build a thin graphical client of the same local services used by the terminal. The GUI is optional. A headless machine must still support setup and maintenance.

## Acceptance

- [ ] Show installed release, active channel, runtime and native status, editors and a plain-language repair. Add Pashto and English strings, logical keyboard order, accessible labels and readable mixed text.
- [ ] Support selecting a kit, repair, rollback, editor connection, opening the guide and creating a first project. Preview changes and confirm elevation or removal. Keep the user in control of updates.
- [ ] Test cancellation, slow or failed work, offline startup, missing dependencies, keyboard-only use and recovery. Never report success solely because an installer process launched.

## I7.1 · Optional graphical preview

In a trusted **development** kit run `python3 scripts/jaba_manager.py` using Python 3.11 or later with Tk. On Windows use `py -3` in place of `python3`. On Ubuntu the optional GUI needs `python3-tk`. There is no GUI prerequisite for the compiler or editor CLI. The published beta predates this preview.

- [x] The local view checks the kit inventory before invoking its own compiler. It shows the kit ID, runtime, build driver, PATH status and available editor commands. **Build check** requests a private compile. **New project** creates a starter in a new directory. **Guide** opens the local index.
- [x] Choose Neovim, Helix or Vim and review the target files before confirming. Private management can import this kit, list, select, repair or roll back an existing copy. It never elevates or downloads. A private selection affects the optional manager's run command. The top panel always checks the kit that launched the GUI.
- [x] `xvfb-run -a python3 tests/manager_ui.py KIT` exercised real Tk widgets in a disposable profile with scripted dialog responses. A canceled edit left the folder unchanged. Project creation, connect, disconnect, private installation, restoration and an unavailable rollback passed. The local UI host had no Clang 18 on PATH. Successful native linking has separate Ubuntu evidence.
- Open work includes signed self-contained GUI packaging, localized copy review, accessibility, in-flight cancellation, channel metadata and independent testing on Windows and macOS. No settings changes were made to the user's personal profile.
