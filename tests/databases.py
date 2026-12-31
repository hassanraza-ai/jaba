"""Compare fresh-process Jaba database calls. Network services are opt-in."""
from contextlib import contextmanager, closing
import importlib.util
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess as sp
import sys
import tempfile
import time

repo = Path(__file__).resolve().parents[1]
example = repo / "examples/databases"
fixture = repo / "examples/roster/storage/expected.json"
records = json.loads(fixture.read_text())
cli = Path(sys.argv[1]).resolve()


def docker(*args, env=None):
    return sp.check_output(["docker", *args], env=env, text=True, timeout=150).strip()


@contextmanager
def disposable(engine):
    if engine == "sqlite":
        yield {}
        return
    if engine == "postgres":
        image, port = "postgres:16", "5432"
        database, user, password = "POSTGRES_DB", "POSTGRES_USER", "POSTGRES_PASSWORD"
    else:
        assert engine == "mysql"
        image, port = "mysql:8.4", "3306"
        database, user, password = "MYSQL_DATABASE", "MYSQL_USER", "MYSQL_PASSWORD"
    secret = secrets.token_hex(24)
    config = {database: "school", user: "school", password: secret}
    if engine == "mysql":
        config["MYSQL_ROOT_PASSWORD"] = secrets.token_hex(24)
    options = [arg for key in config for arg in ("-e", key)]
    name = "jaba-fixture-" + secrets.token_hex(8)
    docker("pull", image)
    print(image, docker("image", "inspect", "-f", "{{.Id}}", image), flush=True)
    try:
        docker("run", "--name", name, "--detach", "-p", "127.0.0.1::" + port,
               *options, image, env={**os.environ, **config})
        addr = docker("port", name, port + "/tcp")
        assert addr.startswith("127.0.0.1:")
        yield {"JABA_FIXTURE_PORT": addr.split(":")[1], "JABA_FIXTURE_PASSWORD": secret}
    finally:
        docker("rm", "-fv", name)


def check(engine, env):
    def run(*args, status=0):
        p = sp.run(["./school", engine, *args], cwd=root, text=True,
                   capture_output=True, env={**os.environ, **env}, timeout=14)
        if env:
            assert env["JABA_FIXTURE_PASSWORD"] not in p.stdout + p.stderr
        assert p.returncode == status and not p.stderr, (engine, args, p)
        if status:
            assert "د ډېټابېس کار پاتې شو" in p.stdout, p
        return p.stdout.strip()

    if env:
        # Wait for the final database process, not just the container.
        spec = importlib.util.spec_from_file_location("provider", root / "provider.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        from unittest.mock import patch
        with patch.dict(os.environ, env):
            deadline = time.monotonic() + 90
            while True:
                try:
                    with closing(module.connect(engine)) as db, closing(db.cursor()) as cur:
                        cur.execute("SELECT 1")
                        assert cur.fetchone()[0] == 1
                    break
                except (ImportError, AssertionError):
                    raise
                except Exception as error:
                    if time.monotonic() > deadline:
                        raise RuntimeError(engine + " unavailable " + type(error).__name__) from None
                    time.sleep(1)
    assert run("migrate") == "1"
    assert run("migrate") == "0"
    assert run("report") == "[]"
    assert run("insert", str(fixture)) == "4"
    assert json.loads(run("report")) == records
    assert json.loads(run("find", "حسن")) == [records[0], records[3]]
    assert json.loads(run("find", 'عمر "Ali"')) == [records[2]]
    assert run("find", "O'Brien") == "[]"
    batch = root / "batch.json"
    for bad in [[dict(records[0], id=7), records[1]], [dict(records[0], id=8, mark=True)],
                [dict(records[1], mark=0)], [dict(records[0], mark=101)], []]:
        batch.write_text(json.dumps(bad, ensure_ascii=False))
        run("insert", batch.name, status=1)
        assert json.loads(run("report")) == records
    assert run("migrate") == "0"
    assert json.loads(run("report")) == records
    print(engine, "migration, parameters, rollback and reconnect passed", flush=True)


with tempfile.TemporaryDirectory(prefix="ټولګی ") as tmp:
    root = Path(tmp) / "database example"
    shutil.copytree(example, root)
    sp.run([cli, "jor", "kra", "--offline", "-o", "school"], cwd=root,
           check=True, timeout=60)
    engines = ["sqlite"]
    if sys.argv[2:] == ["--containers"]:
        engines.extend(["postgres", "mysql"])
    else:
        assert len(sys.argv) == 2
    for engine in engines:
        with disposable(engine) as env:
            check(engine, env)
