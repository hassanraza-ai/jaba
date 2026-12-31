# S1.0.2 · Compatibility and recovery

[Candidate checklist](v1.0.md) · [Archive baseline](v0.6.md) · [Migration commands](../docs/development.md#trying-v07-development-code-with-a-v06-project)

This is a proposed v1 contract and a tested migration from the published Linux v0.6.0 kit. The current development compiler also reports 0.6.0. Identify each build by revision, platform, manifest and runtime digest. A matching version string alone cannot select a compatible executable.

## Proposed stability policy

For stable interfaces after 1.0, a patch fixes defects without removing supported behavior. A minor may add opt-in features. New keywords must preserve old names through context or wait for a major. Removal or an incompatible change requires a new major, warnings for at least two published minor versions and at least six months, a named replacement, a read-only migration preview and a tested rollback. Start both clocks at the first public warning. If a safety defect requires earlier rejection, document the affected versions, smallest reproducer, safe repair and old-data recovery with the fix. Never silently reinterpret valid old source or rewrite projects to bypass a check. Experimental surfaces must be labelled and separately versioned before distribution.

| Surface | Compatibility check | Recovery |
| --- | --- | --- |
| UTF-8 source, spelling, evaluation and output | Preserve supported programs' observable results, errors and cleanup. Explicit Roman conversion is an input tool. Compare exact stdout on common inputs with [archive replay](../tests/upgrade07.py) and [the four original browser lessons](../tests/lesson_upgrade.mjs). | Keep the old source when adopting new syntax. Rebuild with the matching runtime. |
| Terminal and scripts | Retain documented Pashto and Roman commands, options, exit statuses and stream separation. For diagnostics consume schema 1 JSON lines on stderr with UTF-8 byte ranges using [the CLI fixture](../tests/cli.py). Permit additional fields, clearer prose and new suggestions. | Pin the toolchain for exact help text. Reject unfamiliar machine schemas, retain the original input and show the diagnostic. |
| Editors | Negotiate LSP capabilities and position encoding. Default to UTF-16, test UTF-8 and UTF-32 separately and preserve document versions. Use [the protocol tests](../tests/lsp.py). Optional debugger and editor UI features require a compatible adapter. | Restore the matched server, dictionary and adapter. Use the CLI if unavailable. Never treat CLI byte offsets as UTF-16 indexes. |
| Projects | Preserve supported manifest keys, package identity, selected versions, sources, lock checksums and offline builds. A newer format needs explicit selection, version detection and an older-reader refusal test. [Resolver checks](../tests/packages.py) exercise incompatible and withdrawn versions. | Restore manifest, lock, vendor sources and cache as a unit. Preview [selective edits](../tests/migrate.py) on a working copy. Do not refresh pins to hide drift. |
| Foreign calls | Preserve the documented [v1 boundary](../docs/interop.md), value tags, lengths, decimal scale, status, buffer ownership and producer release. Incompatible signatures need a new boundary. Test [C and Rust](../tests/interop.py) and [Python](../tests/python_bridge.py). | Rebuild paired headers, library and adapters on the target platform. Retain the previous set. Internal C output, Rust layout and generated symbol order across changed exports are private. |
| Data | Version schemas per application. Test backups, counts, exact names, IDs, absent versus zero, and old-reader restoration. Keep local drafts and ZIP exports recoverable separately under W11.2 and W11.5. | Use a separate destination database. Retain a closed snapshot, working copies and an independent export. Never downgrade a live database in place. |

## Known differences and repairs

* The four old browser lessons still run unmodified. New collections, tuples, callback annotations and guards require the development compiler. Keep a v0.6-compatible branch if an old compiler is required. The extra Roman suggestion `kar` produces `کار` only when selected. Keep `kar_oka` for `کار_وکړه`.
* A v0.6 school manifest can still pin an older compiler. `jaba badlawal` previews a compiler edit. Apply `jaba badlawal --apply compiler` only in a copy. The lock's manifest digest follows the changed manifest. An already current project may give an empty preview. The optional `bool` rule standardizes literals while retaining the other spellings as valid input.
* A build receipt such as `.classroom.jaba-build` left behind without its matching executable blocks reuse of the output name. Use a fresh name with `-o` or copy neither generated file into the clean project. Preserve files of unknown origin.
* The older classroom keyed pupils by name and served a filtered HTTP result. The new storage example uses numeric IDs, explicit attendance and a complete JSON report in ID order. The two unrelated databases both use SQLite schema version 1. They must have separate paths. A name overwritten before backup cannot be reconstructed. Reconcile these cases with the original register before proceeding.
* No intentional output change was required for the replayed programs. The test scope below cannot establish equivalence for every program, provider, browser profile or host. Record additional differences and rerun against the chosen candidate before a stability decision.

## School upgrade rehearsal

Use synthetic records only. Stop writers and take a consistent SQLite backup, including any outstanding WAL transactions through SQLite's backup API. Keep a verified original and make a separate closed working copy. Preserve source, input CSV, matching compiler/runtime, manifest, lock and dependencies. Never point a native example at a live school database.

1. Run the older application in an isolated directory. Review its rows and reconcile duplicate names before assigning permanent numbers. Prepare a UTF-8 `ids.csv` with exact names and unique positive ASCII IDs, no header. The original example uses `حسن,93`, `عمر,7` and `بشير,10`, one pair per line in this rehearsal. These IDs are operator choices. Quote commas and double embedded quotes.
2. From the repository root run the following on a closed copy named `scores.db` with the mapping beside it. Review the preview privately. The [converter](../scripts/classroom_upgrade.py) accepts 1–1,000 rows. Each old integer mark from 0 to 100 maps to `حاضر`. Unknown marks require manual resolution. The tool never guesses identity or absence.
3. Create the destination in a fresh private directory. If export or comparison fails, retain the original, inspect the rejected row and retry in another fresh directory.

```sh
set -eu
tool="$PWD/scripts/classroom_upgrade.py"
python3 "$tool" scores.db ids.csv
work=$(mktemp -d)
cp -R examples/roster/storage "$work/roster"
test ! -e "$work/roster/class.db"
python3 "$tool" scores.db ids.csv --write-new "$work/roster/upgrade.csv"
(
  cd "$work/roster"
  jaba jor kra --offline --release -o roster
  ./roster import upgrade.csv
  ./roster export
)
python3 "$tool" scores.db ids.csv --check-report "$work/roster/report.json"
```

4. Reopen and export again. Compare every record before accepting the new copy. Store the ID mapping with the new data. To roll back, stop writers and save any later edits for explicit reconciliation. Restore the backup into a fresh directory, use the archived compiler and runtime with the original lock and check the old report. An older reader cannot represent duplicate names or ungraded states. Preserve those records in the newer export.

## Reproduce the recorded checks

Use Python 3.12 on Ubuntu 24.04 x86-64, a native release build with its matching runtime, the original [archive and digest](v0.6.md), Node and a locally built playground. No GitHub services are required by the tests. The school test briefly opens a one-request loopback listener in a disposable directory.

```sh
archive=dist/jaba-0.6.0-linux-x86_64.tar.gz
cli=target/release/jaba
python3 tests/upgrade07.py "$cli" "$archive"
python3 tests/classroom_upgrade.py "$cli" "$archive"
node tests/lesson_upgrade.mjs "$archive"
for suite in cli projects migrate lsp packages interop python_bridge
do
  python3 "tests/$suite.py" "$cli" || exit 1
done
```

The [S8 test](../tests/classroom_upgrade.py) also adds a fictional quoted name with a zero mark, exercises six rejected mappings, a missing mark, an unexpected table, existing-output protection and a changed report. It omits Hassan from the restored input so the old endpoint must read his mark from the restored database. The original project and saved backup are checked byte for byte.
