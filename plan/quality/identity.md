# Q1 · Build identity

[Quality index](README.md) · [Development kits](../v0.9.md) · [Compatibility](../compatibility.md)

The public compiler and development builds both print `Jaba 0.6.0`. That string cannot identify tested bytes. Keep it stable for clients. Extend the existing offline kit verifier so a user can include a precise, path-free identity in a bug report.

- [ ] In progress. Require a separately supplied manifest digest and full source revision. Verify every installed file before printing JSON. Report the host, kit ID, tool versions and compiler, runtime and manifest digests. Do not execute the installed binary or collect user paths.
- [ ] Test success, wrong revision, changed digest, mismatched runtime and relocation to a Pashto path. Preserve the existing verifier interface.
- [ ] On the selected candidate, compare the identity from each installed channel with its signed inventory. Keep the public v0.6 archive, unsigned development kits and native review archive separate.

Use a trusted external checkout of the verifier. A matching digest alone cannot establish who published a package. If it differs, retain both records, stop use of that kit and restore a previously verified compiler and runtime together.
