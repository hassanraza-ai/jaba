# I8 · File associations and desktop actions

[Programme](README.md) · [Coordination](../to-1.0.md)

Use platform-native file types, icons and optional actions. Preserve the user's editor preference. Associate .jaba with source editing. Opening a file must never build or run it.

## Acceptance

- [ ] Implement opt-in registration for Windows, Linux desktops and macOS. Provide explicit check, run and open terminal where supported. Confirm trust before executing a local program.
- [ ] Test filenames containing spaces, quotes, Pashto, shell punctuation and leading hyphens. Pass a path as one argument. No evaluation in a shell or project-controlled launcher.
- [ ] Verify registration, upgrade, removal and restoration of earlier defaults. Leave choices changed after installation intact. Check restricted accounts and machines without a graphical desktop.
