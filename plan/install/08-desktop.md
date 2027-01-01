# I8 · File associations and desktop actions

[Programme](README.md) · [Coordination](../to-1.0.md)

Use platform-native file types, icons and optional actions. Preserve the user's editor preference. Associate .jaba with source editing. Opening a file must never build or run it.

## Acceptance

- [ ] Implement opt-in registration for Windows, Linux desktops and macOS. Provide explicit check, run and open terminal where supported. Confirm trust before executing a local program.
- [ ] Test filenames containing spaces, quotes, Pashto, shell punctuation and leading hyphens. Pass a path as one argument. No evaluation in a shell or project-controlled launcher.
- [ ] Verify registration, upgrade, removal and restoration of earlier defaults. Leave choices changed after installation intact. Check restricted accounts and machines without a graphical desktop.

## I8.1 · Linux source recognition

- [x] The development Debian package declares `text/x-jaba` as a subtype of plain text with English and Pashto names and the system text icon. No executable action, extension takeover or default editor is configured. A user who prefers no registration can use the archive. The normal shared-mime-info trigger processes the system declaration on desktops that have it.
- [x] The Ubuntu 24.04 private dpkg test passed with `update-mime-database` on an isolated database, checked the glob and parent type, then verified removal of the declaration. The fixture additionally queries a non-ASCII path with punctuation when GIO is available. GIO was absent in the local Ubuntu container.
- Windows, macOS, optional explicit trusted actions and independent graphical desktop checks remain open.

### Linux desktop database replay

- [x] On Debian 13 with GIO, run `python3 tests/desktop_mime.py /path/to/trusted.deb`. The test unpacks the Ubuntu package into a private directory without installation and recompiles the local type database twice. The f1941b9 development package identified four literal filenames with Pashto, spaces, quotes, a leading hyphen, command substitution and shell punctuation. All returned to their previous types after removal. Contents and the sample personal default stayed identical. No editor or project launched.
- This validates Linux metadata, including a second registration. Interactive file opening, user-selected actions, Windows and macOS remain separate.
