# Q1 · Build identity

[Quality index](README.md) · [Development kits](../v0.9.md) · [Compatibility](../compatibility.md)

The public compiler and development builds both print `Jaba 0.6.0`. That string cannot identify tested bytes. Keep it stable for clients. Extend the existing offline kit verifier so a user can include a precise, path-free identity in a bug report.

- [x] Require a separately supplied manifest digest and full source revision. Verify every installed file before printing JSON. Report the host, kit ID, tool versions and compiler, runtime and manifest digests. Do not execute the installed binary or collect user paths.
- [x] Test success, wrong revision, changed digest, mismatched runtime and relocation to a Pashto path. Preserve the existing verifier interface.
- [ ] On the selected candidate, compare the identity from each installed channel with its signed inventory. Keep the public v0.6 archive, unsigned development kits and native review archive separate.

Use a trusted external checkout of the verifier. A matching digest alone cannot establish who published a package. If it differs, retain both records, stop use of that kit and restore a previously verified compiler and runtime together.

### Development evidence

On Ubuntu 24.04 x86-64, the [kit test](../../tests/kit.py) relocated the 379-file 1bb25f6 kit, verified identity twice and kept user paths out of JSON. Missing, abbreviated and wrong full revisions, wrong digest and replacement runtime all failed without a report. The first test reused the doctor output variable for identity. Separate assertions now pass. The legacy verify command, LSP and native linking passed.

From a trusted current checkout with Python 3.12, provide the independently recorded values for the exact kit. For the [local rehearsal](../candidate-linux.json) only, run

```sh
python3 scripts/kit.py identity "$kit" \
  --sha256 fbab89c807dd9bf54f8df9513a08982503afd103527c46f1e4916502ae5fe319 \
  --revision 1bb25f6e9efc878b0d3d170ef87fd7bda5ef561e
```

This is a read-only check on a stationary installation. Include the success JSON with a report. Inspect error text for local filenames before sharing. Do not use these example pins for another build.
