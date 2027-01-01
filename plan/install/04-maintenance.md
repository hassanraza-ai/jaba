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
