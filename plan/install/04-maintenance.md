# I4 · Install, select, repair and recover

[Programme](README.md) · [Coordination](../to-1.0.md)

Retain the private store and atomic selection from scripts/kit_manager.py. Keep system package upgrades with the system package manager. Store version selection outside user projects. Never elevate a private update.

## Acceptance

- [ ] Provide user-facing list, current, select, update, repair, rollback and uninstall with a preview. Reject incompatible hosts, corrupt manifests and unsafe paths. Keep the previous verified kit.
- [ ] Exercise two versions offline, update interruption, disk-full or permission failure, two concurrent operations and stale state. Verify a fresh process launches the selected compiler. Do not remove modified files or the active version unexpectedly.
- [ ] Design authenticated channel metadata with explicit stable, beta and optional nightly selection. Prevent accidental channel switches and automatic downgrades. Keep offline imports usable with an independently trusted digest.

## In progress · beta compatibility

- [x] Reproduced `Invalid kit ID` when reopening a private installation of the public beta. Allowed exactly the current beta and host alongside existing revision-specific IDs. The manager now ships in newly staged kits. `tests/kit_manager.py` passed a beta-to-development switch, rollback and rejection of malformed state. An Ubuntu beta kit also passed actual private installation, re-open, native link, LSP and removal.
- Run the optional private-store script from outside the store. Use a trusted digest for the manifest. The active selection currently returns a binary path. It does not yet replace the OS command.

## I4.1 · Private offline management

- [x] Use `scripts/kit_manager.py` from a trusted distribution outside the store. New `--preview` validates install, update, repair, select, rollback and uninstall without changing the selection or kit files. It may initialize the private directory and lock. The optional management script uses Python 3.11+. Standard compilation and the native health command do not use Python.
- [x] The `run --` action checks the selected kit, then invokes its compiler with the original working directory and separate arguments. `repair` checks the recorded digest and source inventory. Only missing files are restored. It rejects changed or extra files. Each component is staged and linked without replacement. A failed repair can be retried. Use a filesystem with hard-link support for this operation.
- [x] `python3 tests/kit_manager.py` exercised an interrupted repair, changed files, malformed identities and preview. [Two offline account replays](09-offline.md) exercised an actual update and rollback.

Example for a prepared administrator using a private store. Replace KIT and DIGEST with the trusted extracted kit directory and independently verified SHA-256 of its **jaba-kit.json**. The archive checksum is different.

```sh
python3 scripts/kit_manager.py --preview install KIT --sha256 DIGEST
python3 scripts/kit_manager.py install KIT --sha256 DIGEST
python3 scripts/kit_manager.py list
python3 scripts/kit_manager.py run -- --version
python3 scripts/kit_manager.py --preview repair KIT --sha256 DIGEST
```

Keep projects and the manager outside managed copies. Private selection applies to `run`. The normal system command is unchanged. Automatic downloads and public channel metadata remain open.
