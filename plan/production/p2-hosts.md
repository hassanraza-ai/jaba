# P2 · Choosing a native toolchain

[Plan](02-toolchain.md) · [Backend evidence](p2-backends.md) · [Kit manager](../install/README.md) · [Licensing](../../LICENSING.md)

**Internal development builds only.** The beta 2 downloads remain unchanged. Lite is the default. Complete is an Ubuntu experiment for people who cannot install a C compiler. Portable uses that same folder from another mount. No installer edits, external publication or additional redistribution rights follow from these tests.

## What a learner needs

| Host | Edition and dependency | Repair and updates |
| --- | --- | --- |
| Ubuntu 24.04 x86-64 | Lite uses Clang 18, GNU ld, libc headers, startup files and system libraries. Complete and Portable use the supplied Zig 0.14.1 C driver, LLD, glibc target headers and unwind library. The OS still provides the x86-64 loader, glibc and libgcc_s for Jaba. | For Lite run `sudo apt install clang-18 build-essential` on a managed machine with permission. For Complete replace a damaged folder from a trusted archive or use verified offline repair. |
| Windows x64 | Lite requires Clang, MSVC x64, link.exe, UCRT headers, the Windows SDK, CRT and system import libraries. | Use Visual Studio Installer to repair Desktop development with C++, Clang, MSVC and the Windows SDK. Open a fresh x64 developer shell. Keep these vendor tools installed separately. |
| macOS Intel | Lite uses Apple Clang, ld, SDK headers, libSystem, iconv, Security, CoreFoundation and SystemConfiguration for x86-64. | Use `xcode-select --install` or select a valid Xcode developer directory. Update through Apple. |
| macOS Apple Silicon | Same vendor tools and frameworks for arm64. Use a matching native Jaba kit. | Check `xcrun --show-sdk-path`, update the selected tools and check the architecture before retrying. |

For a folder provided by a trusted builder, add only its bin directory to the current shell. Keep personal projects, temporary files and caches on writable storage. This does not require Python, an editor, root access or a network on the Ubuntu Complete learner machine.

```sh
kit="$HOME/Jaba"
old_path=$PATH
export PATH="$kit/bin:$PATH"
jaba حالت --native
jaba wachalawa "$kit/examples/salam.jaba"
cp -R "$kit/examples/school" ./my-school
(cd my-school && jaba wachalawa)
export PATH="$old_path"
```

The expected output is `سلام دنيا`, then 18 and 20. Run school from its project root. Its imported scoring module caps marks at 20. Running the entry file by itself bypasses project import resolution. Keep user projects when removing a kit. A private shell PATH change disappears on exit.

## How Jaba chooses tools

* [Lite](../../crates/codegen/src/tools.rs) accepts a trusted absolute Clang-compatible executable in `JABA_CC`. For example, run `JABA_CC=/usr/bin/clang-18 jaba halat --native`. No shell arguments are parsed. An invalid override stops the build. Unset it to return to host selection. Implicit discovery skips relative PATH entries, the current working tree and directories in a Jaba project. A project manifest cannot set the driver.
* Complete selects the verified driver relative to its own executable with target `x86_64-linux-gnu.2.39`. A host override cannot silently replace it. The kit binds the compiler and runtime by digest and verifies the tool files before linking. Install from a trusted source and check the external manifest digest first. A local inventory alone cannot authenticate a replaced kit.
* Use `jaba halat --native --json --show-paths` for local paths. Omit `--show-paths` for sharing. `jaba editor --json`, the desktop manager's native check and `python3 scripts/editor_doctor.py --native` report the selected tools. Restart an editor after changing its environment. Scripting, Python providers, C or Rust callers and optional editors still need their own prerequisites.
* A damaged Complete kit must be restored before linking. Verify a fresh archive externally. Install it alongside the original, run the native check, then select it. The [offline manager](../../scripts/kit_manager.py) can restore missing files using the exact recorded digest. Preserve edited files separately. A failed repair must leave the current selection and existing programs intact.

## Build and verify an internal kit

Use a trusted checkout, a clean Ubuntu builder with Rust 1.88, Clang 18, build-essential and Python 3.12. Prepare the locked dependencies and offline guide as in [the recovery workflow](../../.github/workflows/recovery.yml). Use new destination names. These steps are for the builder.

```sh
set -eu
cargo build --release --workspace --locked --offline
python3 scripts/notices.py dist/p2-notices
lite="$PWD/dist/p2-lite"
complete="$PWD/dist/p2-complete"
python3 scripts/kit.py stage "$lite" --revision "$(git rev-parse HEAD)" --build target/release --notices dist/p2-notices
lite_sha=$(sha256sum "$lite/jaba-kit.json" | cut -d' ' -f1)
python3 -B scripts/complete.py "$lite" "$complete" --sha256 "$lite_sha" --download
```

The [assembler](../../scripts/complete.py) verifies the Lite manifest, checks an 83,184,072-byte Zig wheel against SHA-256 `6eb9d4d759b292c83810dbee2e9e8e3fbfbf01d864e6e9811bae711fd74e1c2f`, and stages a new folder. It probes a real link before making the folder visible. For offline assembly replace `--download` with `--wheel /path/to/verified.whl`. The last output line gives the new manifest digest. Store it independently. Never use the original Lite digest for Complete. The two editions have distinct IDs for the same revision.

Run the [disconnected rehearsal](../../tests/complete.py) on a host with Docker, GNU tar and a local Ubuntu 24.04 image. Supply the digest printed by assembly as `complete_sha`. Run the native checks on an Ubuntu builder with Valgrind, Clang 18 and Rust for external callers.

```sh
python3 -B tests/complete.py "$complete" --sha256 "$complete_sha"
cli="$complete/bin/jaba"
python3 -B tests/native.py "$cli" --memory
python3 -B tests/differential.py "$cli" --portable
python3 -B tests/audit_cleanup.py "$cli" --portable
for suite in catalog_cases interop python_bridge tasks channels locks schedules
do
    python3 -B "tests/$suite.py" "$cli"
done
```

The portable switches exercise behavior without replacing the pinned compiler with the Linux linker test double. Run the injected wrong-tag, live-counter and sanitizer tests separately on Lite. The [P1 review](01-audit.md) remains open.

## Redistribution and maintenance

Jaba's original material stays under Apache-2.0. The Ubuntu Lite driver, system linker, libc and headers are managed by Ubuntu and are outside the Jaba payload. Keep Apple SDKs, Microsoft SDKs, MSVC and their libraries under their respective vendor installers and terms. Do not copy a local SDK into a portable kit.

The Zig wheel is a separate upstream input. Keep its MIT notice, bundled LLVM and unwind notices under Apache-2.0 with LLVM exceptions, glibc notices and component-specific licenses intact. The full upstream tree includes files for other targets. The top-level MIT notice alone does not cover every component. Before public redistribution, review the exact wheel, source availability and applicable license obligations, include required notices and obtain a release decision. An update must pin the new bytes and target, review the notices, rerun the offline and P1 checks and create a fresh kit. Never update an active toolchain in place.

## Ubuntu rehearsal at 1004769

I staged the same compiler and runtime under the Lite and Complete identities for [1004769](https://github.com/hassanraza-ai/jaba/commit/10047699a84df0a4ba21835afd17ceb3004317bf). These are internal snapshots with staged documentation and notices. Hashes identify this run only. The download path and the separately assembled offline inputs produced the same Complete inventory.

| Input | Bytes | SHA-256 |
| --- | ---: | --- |
| Compiler | 5,090,624 | `aef6f4e18a7307e7403606c786aff3787130325e2116d8dbbd8943e92098616c` |
| Static runtime | 77,645,142 | `12e7dc555673f383ba172b80457a2435ec365a3f87038813303570464d315808` |
| Zig executable including the linker | 164,675,136 | `9df4f1d2eaa7c6ee7649d0e13853ad40deed5d94e643e9ff2a2bab52ffd9feee` |
| Complete archive used for the rehearsal | 99,541,167 | `8c8ffd68613f048ecb3aae603a82838a113777c70f325c151745f6d2276957ae` |

The Lite manifest SHA-256 was `576228299a635791f6f5507b5d3ddaff731d12af50b9c6cdc0db5683bf8a061b`. Complete was `8f3018c74a432f6cb142befe1a254a42b4adc1e2933b58ecd2d75ae35617e732`.

The builder rejected a wrong wheel before creating the destination. Download plus assembly, verification and a private link took 34.04 seconds. The learner machines had no development tools or Python. Three network-disabled, read-only-root Ubuntu 24.04 containers ran as unprivileged users on AMD EPYC 9V74. Image ID `6226d003cc97b3276d3822186efd8a17356b0c186e7210dd1fd8fc71d2ec1969`. The following are single observations using temporary memory-backed storage. Network transfer of the archive is excluded.

| Check | Observed |
| --- | --- |
| SHA-256 verification and extraction | 3.11 s from start |
| First greeting and first school project | 17.84 s and 19.17 s from start |
| Repeat greeting and release-mode school project | Both finished by 25.34 s |
| Missing standard header | Refused to overwrite a working executable. The previous greeting still ran |
| Restore the header and probe native linking | 4.80 s after rejection |
| Read-only mount | Both runs passed for UID 1000 at `/opt/jaba` and UID 1001 at `/media/ژبه kit` with separate writable homes |
| Removal | Shell PATH restored. Offline manager rejected a wrong repair digest, restored a missing file from the verified source and removed its installation. The source remained intact |

The extracted Complete folder used 397,502,702 apparent bytes and the first user's home grew to 46,916,232 bytes. On the builder's filesystem Complete occupied 444,235,776 allocated bytes versus 87,179,264 for Lite. Allocation depends on block size. The editor doctor reported the same driver as the CLI despite an invalid host override. No physical USB or classroom acceptance is claimed.

## Lite input measurements

The [inventory helper](../../tests/tool_inventory.py) records selected file lengths, in bytes, on prepared developer hosts. These are examples of inputs and exclude the rest of the SDK. For example, the small Linux `libc.so` input is a linker script. Driver sizes alone cannot estimate install sizes.

| Builder and target | Driver and SDK | Linker | Header and library inputs |
| --- | --- | --- | --- |
| [Ubuntu 24.04](https://github.com/hassanraza-ai/jaba/actions/runs/53145134139/job/164571521766), `x86_64-pc-linux-gnu` | Clang 18.1.3, 140,592. libc6-dev 2.39-0ubuntu8.12 on CI and 2.39-0ubuntu8.14 locally | ld 2.42, 1,359,128 | stdio.h 34,649. libc.so 283 |
| [Windows Server 2025](https://github.com/hassanraza-ai/jaba/actions/runs/53145134139/job/164571521740), `x86_64-pc-windows-msvc` | Clang 20.1.8, 101,879,296. SDK 10.0.26100.0 | MSVC 14.52.37025 link.exe 3,592,544 | stdio.h 81,489. ucrt.lib 285,588. msvcrt.lib 8,163,522 |
| [Intel macOS 15.8.3](https://github.com/hassanraza-ai/jaba/actions/runs/53145134139/job/164571521754), `x86_64-apple-darwin24.6.0` | Apple Clang 17.0.0, 118,864. SDK 15.5 | ld 4,344,144 | stdio.h 3,069. libSystem.tbd 327,843 |
| [Apple Silicon macOS 26.7.3](https://github.com/hassanraza-ai/jaba/actions/runs/53145134139/job/164571521476), `arm64-apple-darwin25.6.0` | Apple Clang 21.0.0, 118,640. SDK 26.5 | ld 4,953,232 | stdio.h 3,069. libSystem.tbd 334,178 |

On macOS the measured driver can be a system dispatch executable. The separate SDK stub supplies library declarations. Both depend on the active developer directory. The measurements cover only the selected files.

The original Windows measurement resolved Git Bash's unrelated `link.exe`. The corrected helper uses the selected MSVC x64 tools directory. The change affects the inventory only. [Windows package checks](https://github.com/hassanraza-ai/jaba/actions/runs/53143929101/job/164567709080), [desktop conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53143929123) and [offline recovery](https://github.com/hassanraza-ai/jaba/actions/runs/53143929117) passed at 3f80d58.

The corrected compiler at 1004769 passed [desktop conformance on Windows x64 and Intel Mac](https://github.com/hassanraza-ai/jaba/actions/runs/53144576548) and [Ubuntu preview conformance](https://github.com/hassanraza-ai/jaba/actions/runs/53144576521). The Apple Silicon inventory measured SDK inputs on macOS 26. The separate [Intel Mac](https://github.com/hassanraza-ai/jaba/actions/runs/53143929101/job/164567710204) and [Apple Silicon](https://github.com/hassanraza-ai/jaba/actions/runs/53143929101/job/164567708802) macOS 15 package jobs passed at 3f80d58 with Apple Clang 17 and SDK 15.5. The Apple Silicon runner initially lacked Tk. Its existing fallback provisioned Tk for the GUI checks. The native health, editor, GUI and register rollback checks then passed. Only Ubuntu x86-64 was exercised without developer tools.

All four hosted checks at the corrected compiler revision passed, including [browser sandbox](https://github.com/hassanraza-ai/jaba/actions/runs/53144576478) and [compiler evaluation](https://github.com/hassanraza-ai/jaba/actions/runs/53144576648). The Linux kit changes do not update any public download. Repeat the relevant platform checks on the actual release candidate at [P11](11-candidate.md).
