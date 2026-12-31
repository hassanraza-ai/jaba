# One class report on three databases

Work in a **disposable copy** of this project with the matching development compiler. The provider is local and optional. Its `چلوه` call (chalawa) takes the engine, action and a text argument. It returns checked text. A worker exception reaches the Jaba failure arm and exits with status 1. No server connection is made by default.

## Try SQLite offline

Use Ubuntu, the native build prerequisites and CPython 3.12 with SQLite. From this directory, after copying the [fictional S6 report](../roster/storage/expected.json) to `class.json`, run

```sh
jaba jor kra --offline -o school
./school sqlite migrate
./school sqlite insert class.json
./school sqlite find حسن
./school sqlite report
```

Expect 1 for migration and 4 for import. Both pupils named حسن appear in ID order. A second migration prints 0. A repeated insert demonstrates a duplicate ID failure. Reopen with `report` to confirm all four original rows remain. Delete the disposable copy, including `fixture.db`, when done.

The driver uses one connection per call. Values use SQL parameters. A write batch commits once. One failure rolls back the entire batch. Only fixed statements are available. The provider accepts an array of 1–1,000 records up to 1 MiB per batch. The report rejects more than 1,000 matching records. Use one migration writer and an empty dedicated schema. MySQL DDL can commit before the version row, so version 1 uses repeatable creation steps. Do not reuse an unrelated table or production credentials. After a worker timeout, reopen and inspect the records before retrying.

## Compare disposable servers

From the repository root, with the release workspace already built, Docker available to the current user, Python venv and libpq installed, run

```sh
python3 -m venv /tmp/jaba-db-env
. /tmp/jaba-db-env/bin/activate
python3 -m pip install -r examples/databases/requirements.txt
python3 tests/databases.py target/release/jaba --containers
```

The [fixture](../../tests/databases.py) runs SQLite first, then PostgreSQL 16 and MySQL 8.4 sequentially. It pulls official images, records their IDs, chooses fresh credentials and publishes random loopback ports. It removes its containers and anonymous volumes on ordinary success or failure. A killed test host may require manual Docker cleanup. Use `python3 tests/databases.py target/release/jaba` for SQLite alone, with neither Docker nor driver downloads. The optional [workflow](../../.github/workflows/databases.yml) performs both runs.

## Dependency and host notes

- Native Linux project using the existing isolated Python worker. Browser practice has no foreign worker, database or host socket access. Other desktop hosts are unverified.
- SQLite uses Python's standard library. The separate [S6 project](../roster/storage) uses Jaba's bundled SQLite directly.
- PostgreSQL uses Psycopg 3 (LGPL-3.0 family) and the system libpq. MySQL uses PyMySQL (MIT) with its RSA extra for driver authentication. Review installed licenses, locked versions and server image notices before redistribution. No provider, wheel or image is shipped in Jaba.
- The test process supplies a private password and local port through the environment. The ten-second worker budget includes connection and query time. This example has no pool, automatic retry, remote host setting or public deployment.
