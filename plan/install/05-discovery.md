# I5 · Connect existing editors

[Programme](README.md) · [Coordination](../to-1.0.md)

Follow editors/README.md and the E1 protocol. Use jaba khidmatgar over stdio. Match capability and compiler identity. A missing editor is optional. Never scan project content or launch a discovered editor during detection.

## Acceptance

- [ ] Discover installed clients from trusted OS locations and explicit paths. Explain missing fonts, unavailable protocol features and version conflicts. Test a GUI launched without the terminal environment.
- [ ] Offer separate connect and disconnect actions for detected clients. Preview exact edits, preserve user choices, back up settings and avoid duplicates. No silent installs or automatic workspace commands.
- [ ] Verify J1001 after an emoji, walika completion, a repair, format, navigation, run and debug where supported. Record the exact client version and compiler path for local testing. Redact shared diagnostics.

## I5.1 · Editor finds installed Jaba

- [x] Private VS Code and VSCodium adapter 0.6.4 now has a fallback when a GUI does not inherit PATH. See [lookup order](../../editors/vscode/README.md#find-the-compiler-after-installation). `node tests/editor-paths.js` passed simulated missing PATH, wrong host, explicit override, path precedence, an ambiguous pair and Unicode folders. `node tests/editor-trust.js` confirmed a restricted workspace stays inactive.
- Local VSIX packaging passed. A real host run and the reverse direction, detecting available editors from Jaba, are tracked separately. This adapter is not published.
