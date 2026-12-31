# Local package client

This development example builds a private mirror with a client, a report library and two versions of its marks dependency. Use a clean copy and Python 3.11 or newer. From this directory with the matching native compiler on PATH, run

```sh
python3 mirror.py registry
export JABA_REGISTRY="$PWD/registry"
export JABA_CACHE="$PWD/cache"
cd client
jaba taza_ka
jaba jor kra --locked --offline -o reader
./reader
./reader "$JABA_REGISTRY/marks/index.json" 1.1.0
```

The first reader command prints `marks 1.1.0 — ټول 80`. The second prints the archive digest stored at that version. A missing entry returns a checked error and exits with status 1. The compiler verifies archive integrity while resolving. The Jaba reader displays the selected metadata. No service or credentials are required. Browser practice cannot inspect this host directory.

## Reproduce a withdrawal

Save a copy of `jaba.lock` beside the client. In this disposable registry only, remove the 1.1.0 key from `marks/index.json`, keeping the 1.0.0 entry. Run `jaba wachalawa --locked --offline`. The existing lock and cache still give 1.1.0. Explicitly run `jaba taza_ka` to select the remaining compatible version. The next locked run prints 1.0.0. Restore the saved lock to recover 1.1.0 from this same cache. Restoration needs the matching manifest and intact cache.

The [automated fixture](../../tests/packages.py) also takes every version out of the disposable index and confirms the failed refresh preserves the previous graph. It checks conflict diagnostics, reproducible mirror bytes, a disconnected mirror and source-only publication previews. Delete the disposable directory to clean up.

## Author a package

The package name must agree with the exported module. Use the [summary manifest](summary/jaba.toml) for a direct dependency and its [source](summary/src/lib.jaba) to see the import. Consumers of summary cannot import marks unless they also declare marks. Keep project-only adapters and data files separate from the pure Jaba library archive. The mirror builder accepts only the included fixture layout. It creates a new directory and never writes to an existing mirror. It uses the Python standard library only.
