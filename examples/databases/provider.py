"""Optional school database adapters. No connection is opened on import."""
from contextlib import closing
import json
import os
import sqlite3


def connect(engine):
    if engine == "sqlite":
        return sqlite3.connect("fixture.db", timeout=3)
    if engine not in ("postgres", "mysql"):
        raise ValueError("د ډېټابېس ډول وګوره")
    port = int(os.environ["JABA_FIXTURE_PORT"])
    config = dict(host="127.0.0.1", port=port, user="school",
                  password=os.environ["JABA_FIXTURE_PASSWORD"], connect_timeout=3)
    if engine == "postgres":
        import psycopg
        return psycopg.connect(dbname="school", options="-c statement_timeout=4000", **config)
    import pymysql
    return pymysql.connect(database="school", charset="utf8mb4", autocommit=False,
                           read_timeout=4, write_timeout=4, **config)


def migrate(cur, engine):
    # MySQL DDL can commit independently. Every step is safe to repeat.
    cur.execute("CREATE TABLE IF NOT EXISTS schema_history(version INTEGER PRIMARY KEY)")
    cur.execute("SELECT MAX(version) FROM schema_history")
    version = cur.fetchone()[0]
    if version == 1:
        return "0"
    if version is not None:
        raise ValueError("د نسخې شمېره وګوره")
    suffix = " ENGINE=InnoDB DEFAULT CHARSET=utf8mb4" if engine == "mysql" else ""
    cur.execute("CREATE TABLE IF NOT EXISTS marks("
                "id BIGINT PRIMARY KEY CHECK(id>0), name VARCHAR(200) NOT NULL, "
                "state VARCHAR(24) NOT NULL, mark INTEGER, "
                "CHECK ((state='حاضر' AND mark IS NOT NULL AND mark BETWEEN 0 AND 100) "
                "OR (state IN ('غيرحاضر','بې_نمرې') AND mark IS NULL)))" + suffix)
    cur.execute("INSERT INTO schema_history(version) VALUES (1)")
    return "1"


def validate(payload):
    if len(payload.encode()) > 1024 * 1024:
        raise ValueError("د معلوماتو حد")
    rows = json.loads(payload)
    if type(rows) is not list or not 1 <= len(rows) <= 1000:
        raise ValueError("د قطار حد")
    for row in rows:
        if type(row) is not dict or set(row) != {"id", "name", "state", "mark"}:
            raise ValueError("ناسم قطار")
        if type(row["id"]) is not int or not 0 < row["id"] <= 2**63 - 1:
            raise ValueError("ناسم نمبر")
        name = row["name"]
        if type(name) is not str or not name.strip() or len(name) > 200 or "\0" in name:
            raise ValueError("ناسم نوم")
        value, state = row["mark"], row["state"]
        if state == "حاضر":
            if type(value) is not int or not 0 <= value <= 100:
                raise ValueError("ناسمې نمرې")
        elif state not in ("غيرحاضر", "بې_نمرې") or value is not None:
            raise ValueError("ناسم حالت")
    return rows


def execute(cur, engine, action, payload):
    param = "?" if engine == "sqlite" else "%s"
    fields = "id,name,state,mark"
    if action == "migrate":
        return migrate(cur, engine)
    if action == "insert":
        rows = validate(payload)
        sql = "INSERT INTO marks(" + fields + ") VALUES(" + ",".join([param] * 4) + ")"
        for row in rows:
            cur.execute(sql, (row["id"], row["name"], row["state"], row["mark"]))
        return str(len(rows))
    if action == "report":
        cur.execute("SELECT id,name,state,mark FROM marks ORDER BY id LIMIT 1001")
    elif action == "find":
        cur.execute("SELECT id,name,state,mark FROM marks WHERE name=" + param
                    + " ORDER BY id LIMIT 1001", (payload,))
    else:
        raise ValueError("ناسم کار")
    rows = cur.fetchall()
    if len(rows) > 1000:
        raise ValueError("د قطار حد")
    keys = fields.split(",")
    return json.dumps([dict(zip(keys, row, strict=True)) for row in rows], ensure_ascii=False)


def school(engine, action, payload):
    try:
        with closing(connect(engine)) as db:
            try:
                with closing(db.cursor()) as cur:
                    result = execute(cur, engine, action, payload)
                db.commit()
                return result
            except Exception:
                db.rollback()
                raise
    except Exception as error:
        # Do not put connection details, parameters or driver messages in diagnostics.
        raise RuntimeError("د ډېټابېس کار پاتې شو — " + type(error).__name__) from None
