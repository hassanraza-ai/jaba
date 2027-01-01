# I8 · File associations and desktop actions

[Programme](README.md) · [Coordination](../to-1.0.md)

Use platform-native file types, icons and optional actions. Preserve the user's editor preference. Associate .jaba with source editing. Opening a file must never build or run it.

## Acceptance

- [x] Implement opt-in registration for Windows, Linux desktops and macOS. Provide explicit check, run and open terminal where supported. Confirm trust before executing a local program.
- [x] Test filenames containing spaces, quotes, Pashto, shell punctuation and leading hyphens. Pass a path as one argument. No evaluation in a shell or project-controlled launcher.
- [x] Exercise the opt-in viewer registration and removal on hosted platforms. Check repeat registration, edited entries and changed defaults in the Linux and Windows fixtures.
- [ ] Repeat across an upgrade on real desktops with existing and newly selected defaults. Confirm earlier choices survive removal. Check restricted accounts and machines without a graphical desktop.

## I8.1 · Linux source recognition

- [x] The development Debian package declares `text/x-jaba` as a subtype of plain text with English and Pashto names and the system text icon. No executable action, extension takeover or default editor is configured. A user who prefers no registration can use the archive. The normal shared-mime-info trigger processes the system declaration on desktops that have it.
- [x] The Ubuntu 24.04 private dpkg test passed with `update-mime-database` on an isolated database, checked the glob and parent type, then verified removal of the declaration. The fixture additionally queries a non-ASCII path with punctuation when GIO is available. GIO was absent in the local Ubuntu container.
- See the opt-in viewer checks below for Windows, macOS and trusted actions. Independent graphical desktop checks remain open.

### Linux desktop database replay

- [x] On Debian 13 with GIO, run `python3 tests/desktop_mime.py /path/to/trusted.deb`. The test unpacks the Ubuntu package into a private directory without installation and recompiles the local type database twice. The f1941b9 development package identified four literal filenames with Pashto, spaces, quotes, a leading hyphen, command substitution and shell punctuation. All returned to their previous types after removal. Contents and the sample personal default stayed identical. No editor or project launched.
- This validates Linux metadata, including a second registration. Interactive file opening, user-selected actions, Windows and macOS remain separate.

## Opt-in viewer

Open the [standalone manager](07-manager.md#standalone-manager) and choose **Add viewer**. Inspect the target and confirm. Choose **Remove viewer** before moving the folder. You can also preview from a trusted checkout with `python scripts/desktop_actions.py /full/path/to/desktop`. Append `add` or `remove` after reviewing the result. No elevation is requested.

- Windows uses a private ProgID under HKCU and an OpenWithProgids value, leaving the .jaba default untouched. macOS declares an alternate Viewer and explicitly registers or unregisters the app with Launch Services. Linux uses a per-user desktop entry for text/x-jaba, which the Debian kit declares. The desktop may need a session refresh.
- A regular UTF-8 source file up to 2 MiB opens read-only. The viewer offers Check, Run and Terminal. These actions each require a separate trust decision. It re-reads the source after confirmation and refuses changed text. Only open a terminal in a trusted folder. A project can include additional modules.
- [x] Linux ran `tests/desktop_actions.py` and `tests/manager_ui.py` with spaces, a leading hyphen, apostrophes, quotes, shell punctuation and Pashto. The desktop entry passed desktop-file-validate. Repeating registration preserved the entry. Edited entries prevented setup and removal. A changed personal default survived removal. Tk confirmed a single literal file argument and no dispatch on open or rejection. Windows registry and Mac bundle tests run separately.

- [x] [Windows hosted check](https://github.com/hassanraza-ai/jaba/actions/runs/53109403732/job/164459737594) exercised an isolated HKCU registry prefix, repeat registration, conflicting launcher, another editor's changed default and scoped removal. The [Apple Silicon check](https://github.com/hassanraza-ai/jaba/actions/runs/53109403732/job/164459737724) inspected the alternate Viewer role and registered then unregistered the temporary application. Both launched the standalone Tk build. This does not assert a Finder or Explorer preference chosen by a person.
