# Private Ubuntu candidate rehearsal

[Review checklist](v1.0.md) · [Rehearsal tool](../scripts/candidate.py) · [Recorded checksums and provenance](candidate-linux.json) · [Owner decisions](owner-review.md) · [Compatibility and rollback](compatibility.md)

This exercise builds two private copies of an existing development kit. No new Jaba release, tag, package upload, signature, website change, or license grant is involved. The compiler still reports 0.6.0 and the kit uses a revision-specific 0.9 development ID. The v1 decision remains open.

## Scope and inputs

Use a trusted Ubuntu 24.04 x86-64 host, Python 3.12, Git, Rust 1.88.0, GCC 13, Clang 18, GNU tar and dpkg. The [record](candidate-linux.json) pins the tested source commit, Git tree, tar export, build tools, source inventory, native lock, guide, runtime, notice index and package hashes. [Cargo.lock](https://github.com/hassanraza-ai/jaba/blob/1bb25f6e9efc878b0d3d170ef87fd7bda5ef561e/Cargo.lock) and [docs-requirements.txt](https://github.com/hassanraza-ai/jaba/blob/1bb25f6e9efc878b0d3d170ef87fd7bda5ef561e/docs-requirements.txt) at the selected revision provide dependency versions. Use the recorded source revision when resolving these links. Check the trusted revision independently before running any code.

For this rehearsal a separate host process exported the source with Git and built the strict guide using MkDocs 1.6.1. The Ubuntu container used an offline dependency cache and a separate empty Cargo target per run. The path inside the container was `/src/dist/candidate-rehearsal/source`. The two attempts share a host, toolchain and dependency cache. A second operator and independently provisioned builders remain separate checks. Compiler paths, packaging tools and platform versions can affect reproducibility.

## Rebuild from a clean snapshot

Use a checkout containing the rehearsal tool and the pinned source commit. Provision the locked Rust crates and the pinned documentation environment before going offline. Choose a new, empty destination outside any source you plan to package. The following assumes the repository root as the working directory and MkDocs on PATH.

```sh
set -eu
rev=1bb25f6e9efc878b0d3d170ef87fd7bda5ef561e
work="$PWD/dist/candidate-rehearsal"
python3 scripts/candidate.py prepare "$work" --revision "$rev"
(
  cd "$work/source"
  export CARGO_TARGET_DIR="$PWD/target"
  SOURCE_DATE_EPOCH=1798675200 mkdocs build --strict
  export SOURCE_DATE_EPOCH=0
  cargo build --workspace --release --offline --locked
)
python3 scripts/candidate.py assemble "$work" \
  --sha256 ee7f18fdf3b9796c986924af9df12deaba2ac914f5873be3602f635200509243
```

MkDocs records a timestamp in the compressed sitemap. Both original guide builds took place on the source commit's UTC day. Setting the guide epoch to that day at midnight (1798675200) reproduced every guide byte. Setting it to zero instead changed the gzip header. For a different revision compute its UTC midnight using integer seconds from Git, review the new hashes and retain them for that revision. Use epoch zero for the package step as implemented in the Ubuntu packager.

The preparation step exports the exact Git commit without local edits. Review the source index before accepting its digest on a new revision. Assembly rechecks source files before and after packaging, excluding generated target and guide directories and Python bytecode caches. It consumes trusted local build outputs. It has no means to authenticate an arbitrary compiler supplied by a third party. The notice check reads the pinned lock directly because an exported source tree has no Git index. It checks text presence for indexed dependencies. Separate legal review and a completeness audit are still necessary.

Preserve the first result in an unused location, move the entire first work directory aside and repeat from a new export at the same absolute path. Compare `candidate.json`, `SHA256SUMS`, the tar archive and the Debian package with `cmp` or `diff -qr`. Investigate any mismatching hash before recommending distribution. Rehearse using the exact tagged source and target environments again if a future release is authorized.

## Verify and install privately

Obtain the digest independently of the files being checked. A checksum distributed alongside a modified package cannot establish authorship. The following digest belongs only to the recorded private development build.

```sh
python3 scripts/candidate.py verify "$work/results" \
  --sha256 6369af1feed655f68c3266e00dcf9668f821394844e9283332a3910994ecbc21
(
  cd "$work/results"
  sha256sum --check SHA256SUMS
)
mkdir "$work/installed"
tar -xzf "$work"/results/jaba-*.tar.gz -C "$work/installed"
kit=$(realpath "$work"/installed/jaba-*)
(
  cd "$work/source"
  python3 tests/kit.py "$kit"
  python3 tests/guide.py "$kit/bin/jaba" "$kit/guide"
  PATH="$PATH:/usr/sbin:/sbin" python3 tests/ubuntu_package.py "$kit"
)
```

Verification rejects a changed record, missing or extra artifacts and changed package bytes before extraction. It compares both extracted kits against the pinned manifest and checks component hashes. The installation test repackages the verified kit for a temporary archive and an isolated dpkg root. Its negative cases include mismatched digests. The editor diagnostic checks compiler and server versions, matching runtime, linkability and clean PATH behavior. No system package needs to be installed by this rehearsal.

## Restore the archived site without deploying

The [archived Pages commit](https://github.com/hassanraza-ai/jaba/tree/ca43c257297adba12fc2426eae563f289821268d) must already be present locally. Keep it reachable in an independent backup. Restore it to a new folder. Confirm relative links and both download sidecars, then check the v0.6 archive against the separately pinned digest from [the release record](v0.6.md). Restore source, runtime, guide and earlier project copies together. Never overwrite a learner's data.

```sh
python3 scripts/candidate.py restore dist/recovered-pages
old="$PWD/dist/recovered-pages/downloads/jaba-0.6.0-linux-x86_64.tar.gz"
(
  cd "$work/source"
  python3 tests/kit_manager.py "$kit" "$old"
)
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/recovered-pages
```

Open the recovered index on loopback, search for J1001 on each guide page, follow the errors result and run the first greeting in practice. Stop the local server after the check. This procedure leaves production untouched. Any rollback affecting public downloads or Pages requires owner approval, a verified publisher account, comparison to the archived hashes and a subsequent public verification.

## Signing and independent review before a public candidate

1. Resolve the [owner checklist](owner-review.md), approve the exact revision and distribution scope, and designate a signing identity and a second verifier. Keep signing credentials outside the source tree, build artifacts, output and logs. Use isolated managed signing or a hardware-backed key.
2. Build on independently provisioned hosts. Record source and dependency identities, build commands, tool versions, tests and artifact digests per platform. Compare results. Keep the unsigned hashes separately when platform signing changes the package bytes.
3. After explicit authorization, the designated signer signs the exact final provenance record and checksum manifest with a detached signature. Apply any required native signing or notarization before calculating final distribution checksums. Publish the trust root through a separately verified channel. No signature has been created in this rehearsal.
4. A second operator verifies signer identity, revocation status, signature, subject digests, target and clean installation from the actual download. Record the independent result before recommendation. A failed signature or unexplained mismatch stops distribution. Keep the last verified release available and preserve the failing artifacts privately for investigation.

## Replay from different build paths

The [controlled builds](v1.0.md#s106-additional-builders) isolate path sensitivity. Use [rehearse_paths.py](../scripts/rehearse_paths.py) to compare a private build against either recorded Ubuntu environment. This experiment changes the paths Rust embeds for diagnostic locations. It never changes compiled files, either reference inventory or the normal packaging procedure.

Choose `local` for [the local rehearsal](candidate-linux.json) or `runner` for [the GitHub record](candidate-linux-ci.json). Use the pinned tools, absolute Cargo home, installed documentation dependencies and prepared offline cache described above. Start with a fresh export for each attempt. The guide uses the source day. Cargo uses epoch zero.

```sh
set -eu
work="$PWD/dist/path-replay"
python3 scripts/candidate.py prepare "$work" --revision 1bb25f6e9efc878b0d3d170ef87fd7bda5ef561e
echo "ee7f18fdf3b9796c986924af9df12deaba2ac914f5873be3602f635200509243  $work/source.json" | sha256sum -c -
(cd "$work/source" && SOURCE_DATE_EPOCH=1798675200 mkdocs build --strict)
python3 scripts/rehearse_paths.py build local "$work"
python3 scripts/rehearse_paths.py check local "$work"
```

The build uses a temporary rustc wrapper with two `--remap-path-prefix` arguments, one for the source tree and one for the Cargo registry. The wrapper avoids adding to the Cargo flags that affect object names. Use an empty target because Cargo cannot detect every wrapper change. Keep the private `path-replay.json` next to the results. It identifies the command, actual local paths, wrapper digest and intended reference. The remapped strings in the binary do not identify the builder. Avoid sharing private paths in public records.

The check pins the reference digest, compares source identity, inventory and artifact hashes, then checks both packages and their extracted files. Any artifact difference fails the command. Differences in tool versions, Python or operating system are reported separately. A successful comparison establishes artifact equality only. Signing, independent operator verification and a release decision remain open.

### Path replay results on Ubuntu 24.04.5 x86-64

* Both experiments used the pinned 1bb25f6 export, Rust 1.88.0 and GCC 13.3.0-6ubuntu2~24.04.2. Source and registry paths differed from the original local run and included spaces.
* The first attempt supplied the two remaps through `CARGO_ENCODED_RUSTFLAGS`. The compiler matched. The static runtime had a different digest. Its first archive member began with `jaba_runtime-d5981fad6647bf41` in place of `jaba_runtime-cdbfa499d087c068`. The two archives each had 1,356 members. The concatenated member contents from `ar p` had the same SHA-256, `0a1389c0390f125a4088246d5594a3aa2a9460140674cb547bd46c8292858fb2`. A package comparison correctly rejected that build.
* The wrapper run reproduced [the original local record](candidate-linux.json) with SHA-256 `6369af1feed655f68c3266e00dcf9668f821394844e9283332a3910994ecbc21`. Direct byte comparisons passed for the tarball, Debian package, checksums and record. Extraction verified both 379-file inventories and the notice check found 173 entries. The [installed session](../tests/first_session.py) passed the greeting, repair, school project tests, breakpoint, seven offline pages, 93 references and 54 register inputs with all 61 output lines including rollback.
* For both references, checks rejected changed source identity, compiler digest, checksums and previously used results. Paths containing spaces and shell punctuation survived quoting. Ambiguous prefixes were rejected.

### Comparing the runner record

The wrapper from 3987410 also rebuilt the same source on the local Ubuntu host with the recorded GitHub paths. The compiler contained six source and 136 registry prefixes. The runtime contained zero source and 1,390 registry prefixes. Neither contained the local source root or Cargo home. These counts agree with the [runner measurements](v1.0.md#s106-additional-builders).

**Comparison failed.** The compiler digest began with `c2f9f0c7c9e1` and the runtime with `226b52da959a`. The [runner record](candidate-linux-ci.json) has `d9185dfdbb0d` and `5c33252c86f6`. The package and manifest hashes also differed. Both packages verified against their own local inventory and the example printed `حسن — 18`. The separate local record for this experiment has SHA-256 `0f9fa8d54e3cade0223db010788f540ebdc1510421c309cbcf9896badbf013a3`. Keep it separate from both original records.

The only recorded tool version difference was GCC 13.3.0-6ubuntu2~24.04.2 locally versus 24.04.1 on the runners. The local GCC identifier appeared once in the compiler and 258 times in the runtime archive. That observation does not establish the cause of every difference. The local Ubuntu package index lacked the runner version. Repeat the runner comparison in a separately provisioned matching image with the exact compiler, linker and system libraries recorded. Compare any remaining differences before approval. The [hold decision](release-review.md) and independent operator check remain in effect.

### Relocated clean runner

[Ubuntu replay at dca62d1](https://github.com/hassanraza-ai/jaba/actions/runs/53016290796/job/164158187838) passed using [the runner workflow](../.github/workflows/path-replay.yml). A third clean runner used a source export and separate Cargo home under new directories containing spaces. The wrapper supplied the two recorded path prefixes. The full provenance matched [the two previous runners](candidate-linux-ci.json) byte for byte, SHA-256 `66ea251c3ecdbc4964263bb6cc89977e6b4192c014093722a15f66d8d5520943`. Both extracted inventories, both package checksums, the installed greeting, school tests, breakpoint, 93 guide references and 54 register inputs with all 61 output lines passed.

This runner used image ubuntu24 20261129.29.1, GCC 13.3.0-6ubuntu2~24.04.1, binutils 2.42-4ubuntu2.11 and libc6-dev 2.39-0ubuntu8.12. The log records compiler and linker hashes. This establishes repeatability on the runner with changed directories. The earlier local host reproduced its own record with GCC ending in 24.04.2. The [cross-host mismatch](#comparing-the-runner-record) remains unresolved. Preserve both records and keep independent verification and distribution approval open.
