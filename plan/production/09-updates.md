# P9 · Trusted installation and updates

[Roadmap](README.md) · [Private update rehearsal](../install/04-maintenance.md) · [Native distribution](../install/03-platforms.md)

**Planned for v0.16.** Extend the signed offline rehearsal to P2 artifacts with the metadata discipline of P7. Keep OS-managed installations under their original package manager.

- [ ] Specify channels, supported hosts, build ordering, offline root provisioning, signer responsibilities, expiry, rotation, revocation, incident response and recovery. Keep production credentials out of source, fixtures and logs.
- [ ] Bind signed metadata to exact archive lengths, hashes, kit manifests, host, edition and version. Use established verification libraries. Test private mirrors and disposable keys before any production enrollment.
- [ ] Refuse expired, modified, withdrawn, mismatched and unintended older releases. Prove explicit rollback restores a known working kit without lowering the persisted trust floor. Never silently move a stable user to beta.
- [ ] Exercise interrupted downloads, disk pressure, permission loss, concurrent starts, a failed native probe and power loss between staging and selection. Compare user projects, defaults and editor settings before and after.
- [ ] Check signing, notarization, installer receipts, update previews and offline recovery on each advertised host. Keep manual installation available. Obtain owner approval for production identities, channel publication and automatic update policy.
