# P7 · Private packages and offline recovery

[Acceptance](07-packages.md) · [Operator guide](../../docs/development.md#rehearse-a-private-registry-on-main) · [Schema and ownership](../packages.md#private-registry-schema-1)

## Reproduction

Source [2543813](https://github.com/hassanraza-ai/jaba/commit/25438130f2b6e0f1ad0aac75ae7ef9dd1d66ba61) includes the [archive checkpoint](https://github.com/hassanraza-ai/jaba/commit/1ed939bf80145f81c05320e1b06ee9e03ac411c3). Tests used an Ubuntu 24.04.5 x86-64 container on an AMD EPYC 9V74, Rust 1.88.0, Clang 18.1.3 and Python 3.12.3. The source binary reports Jaba 0.6.0. Pair it with its own runtime. These local SHA-256 values identify the tested files.

| File | Digest |
| --- | --- |
| `jaba` | `3b62edbbfdc6d991441660760d21a0f822daef7500589c0c356e40e40bcbc9c0` |
| `libjaba_runtime.a` | `d2eded6e6724cae8ee6e3ccdf18e3bfc403803960b84886351045d478d99b405` |

With the locked dependencies already fetched, run from the source root. The local build used `CARGO_TARGET_DIR=/tmp/target`.

```sh
cargo fmt --all --check
cargo build --workspace --release --locked --offline
cargo clippy --release --workspace --locked --offline --all-targets -- -D warnings
cargo test --workspace --release --offline --locked
cli="${CARGO_TARGET_DIR:-target}/release/jaba"
python3 -B tests/packages.py "$cli"
python3 -B tests/package_archives.py "$cli"
python3 -B tests/package_ecosystem.py "$cli"
```

## What passed

| Exercise | Observation |
| --- | --- |
| [Existing package checks](../../tests/packages.py) | All 66 passed. Local paths, GitHub mirror pins, legacy registry, transitive constraints, conflict paths, cycles, cached tree changes and locked runs remained usable. |
| [Source archives](../../tests/package_archives.py) | 18 inputs with matching SHA-256 failed before activation. Cases include path escapes and aliases, duplicate entries, links, a FIFO, excessive sizes and counts, and truncated gzip. No new lock or cache entry survived. |
| [Private registry](../../tests/package_ecosystem.py) | Two disposable owner labels published marks and summary. Another label, duplicate publication and a busy writer were rejected. Search, manifest consistency, target and compiler filtering, withdrawal, audit and verified restoration passed. Project scripts left no execution marker. |
| Selection and concurrency | The report depends on summary, which imports marks. A direct exact pin forced backtracking. A conflicting major, a cycle and a missing release failed. Six simultaneous copies of the same client populated two shared cache entries and produced byte-identical locks at the same registry path. Two independent publications of the same input produced identical archive bytes. |
| Failed updates | A changed digest at an already pinned version, a half download, modified bytes and withdrawal of all eligible versions left the old lock intact. Rebuilding after a damaged download printed `marks 1.0.0 — ټول 80`. Restoring a damaged release failed until the original bytes returned. |
| Disconnected rebuild | Moved the entire registry away. Copied only the manifest, lock and source for each application to a fresh directory. Checked and compiled both with `--locked --offline` using the seeded cache. The [report client](../../examples/package-client/client/src/main.jaba) printed `marks 1.1.0 — ټول 80`. The direct totals program printed `37`. |
| Operator walkthrough | Ran the guide's shell blocks with the paired CLI. The reader moved from 1.0.0 to 1.1.0. The withdrawal preview selected 1.0.0 without changing the lock. Reinstating the saved lock recovered 1.0.0 offline. |

Inputs are fixed in the fixtures. No random seed is required. Temporary paths and UTC audit times vary. The registry path is part of the lock. The identical-lock comparison keeps it fixed. The archive comparison excludes the external index and audit.

## Integration checks

The source passed formatting, strict release Clippy and all 73 Rust tests. The following additional suites passed with the same CLI.

```sh
for suite in cli projects templates modules incremental tools terminal migrate library_contract
do
    python3 -B "tests/$suite.py" "$cli"
done
```

The run covered 42 CLI calls, 24 project calls, five templates, 28 module checks, 28 session requests compared with clean builds, 33 tooling checks, terminal debugging, migration, 173 signature rejections and 233 portable contract assertions.

The strict MkDocs build passed. `tests/guide.py` checked 11 pages, 15 executable lessons and their links. `tests/guide_browser.py` passed at two viewport widths with offline search, keyboard use, right-to-left layout and copying. [Hosted documentation checks](https://github.com/hassanraza-ai/jaba/actions/runs/53302430982) also passed.

## Ubuntu Lite kit

Staged a clean archive of 2543813 with the rebuilt guide in `dist/site`, the paired release outputs and notices for 173 Rust dependencies. [Kit verification](../../scripts/kit.py) reported 388 files in `0.9.0-dev.25438130f2b6-linux-x86_64`. The manifest SHA-256 was `3de33eacb1c76c97a27f9fe39faf26e4353ace82a45799efefd829a69f53d25d`. This internal ID follows the existing P2 tool. It is independent of the P7 roadmap version.

```sh
revision=25438130f2b6e0f1ad0aac75ae7ef9dd1d66ba61
python3 -B scripts/notices.py ../notices
python3 -B scripts/kit.py stage ../lite --build /tmp/target/release --notices ../notices --revision "$revision"
digest=$(sha256sum ../lite/jaba-kit.json | cut -d ' ' -f1)
python3 -B scripts/kit.py identity ../lite --sha256 "$digest" --revision "$revision"
```

The host disallowed a separate network namespace. For the second run a Linux seccomp filter returned EPERM for `socket` and `connect` in the test process and descendants. A probe confirmed that socket creation failed. With a new temporary home, all three package suites above passed again with `cli=../lite/bin/jaba`. This includes publication, installation, the two fresh builds and their output assertions. Rechecking the manifest after the tests returned the same digest.

## Hosted verification at 2543813

[Ubuntu conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53302430958) passed, including all three package suites. The [browser sandbox](https://github.com/hassanraza-ai/jaba/actions/runs/53302430905) and the [Apple Silicon](https://github.com/hassanraza-ai/jaba/actions/runs/53302431012/job/165071071316) and [Intel Mac](https://github.com/hassanraza-ai/jaba/actions/runs/53302431012/job/165071071482) desktop checks passed. The [first Windows attempt](https://github.com/hassanraza-ai/jaba/actions/runs/53302431012/job/165071070968) timed out after 50 seconds while rustc compiled the Rust caller in `tests/desktop.py`. Native fixtures and Rust tests passed in that attempt. The [Windows rerun](https://github.com/hassanraza-ai/jaba/actions/runs/53302431012/job/165076249966) passed every step at the same revision and timeout. The desktop checks cover platform regressions. The full private registry exercise ran on Ubuntu.

## Scope

The source and locally staged Lite tests used private directories. Both removed the registry before rebuilding. The Lite rerun also denied socket creation. No public service, remote upload, installed release upgrade or external authentication was tested. A local operator label depends on trusted directory permissions. No compiler distribution, marketplace publication, Pages deployment or public registry accompanies P7. Independent review and participant testing remain pending. P6 remains with the community for later.
