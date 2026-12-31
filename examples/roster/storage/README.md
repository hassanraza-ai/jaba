# د ټولګي راپور · Persistent class report

Use fictional data in a fresh writable copy of this directory. The commands below use the development compiler on Ubuntu. The application manages **class.db** and replaces **report.json** in its working directory. Keep unrelated databases, links and reports elsewhere.

```sh
jaba jor kra --offline -o roster
./roster import register.csv
./roster export
cat report.json
```

The importer prints the number of accepted records. Export prints the size in bytes. Compare the parsed array with [expected.json](expected.json). Both pupils named حسن survive. One earned zero and the other is ungraded. The mean of the two recorded marks is 40. Running import again updates the same four IDs. Omitted IDs stay in the register.

## CSV fields

Use 1 to 1,000 records per import, four fields and no header. Quote names containing commas and double any embedded quotes.

1. Positive student ID. The same number can occur only once per input, even across digit families.
2. Nonblank name. Keep the original spelling.
3. State, one of `حاضر`, `غيرحاضر`, `بې_نمرې`.
4. For `حاضر`, give an integer from 0 through 100. Otherwise leave the field empty. The stored value is SQL NULL.

Use a single digit family per number. The [storage module](src/register.jaba) validates all rows before opening SQLite. Schema version 1 is a separate migration. The parameterized batch commits once. A failed batch rolls back every row, though the empty schema can remain. The report opens SQLite read-only in a fresh process and orders by numeric ID. It accepts up to 65,536 rows within the runtime's 16 MiB limits. Failure exits with status 1. Use `export` to retry a failed export independently.

## Optional one-request preview

For disposable data only. Running the commands above opens no network service. To allow one local client to see a snapshot, explicitly run

```sh
./roster serve 127.0.0.1:8080
```

Within ten seconds, use another terminal to run `curl http://127.0.0.1:8080/report`. The process prints the HTTP status and exits after one request. The endpoint is unauthenticated. Other processes on the same machine could read it. The [route module](src/routes.jaba) also exposes `/health`, which returns the JSON value `true` after the snapshot loads. Other paths return 404. A bodyless POST returns 405. No query parameters are interpreted.

The [native fixture](../../../tests/roster_storage.py) uses temporary copies and ephemeral loopback ports. It injects a database error on the second row after changing the first, then verifies the old report. Uses the toolchain's bundled SQLite and existing CSV, JSON, file and HTTP operations. No external database or new package is required. Browser practice uses the [in-memory register](..) and cannot open this database, write host files or serve HTTP.
