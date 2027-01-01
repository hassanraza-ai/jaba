"""Exercise only a disposable copy of a kit built with the new health command."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import kit
import tool_inventory

source = Path(sys.argv[1]).resolve(strict=True)
with tempfile.TemporaryDirectory(prefix="Jaba حالت ") as tmp:
    home = Path(tmp).resolve()
    root = shutil.copytree(source, home / "زما بنډل")
    binary = root / kit.CLI
    runtime = root / kit.RUNTIME
    manifest = kit.verify(root)
    path = str(root / "bin") + os.pathsep + os.environ["PATH"]
    # A project in the working directory must have no influence on the probe.
    (home / "jaba.toml").write_text("malformed")
    before = set(home.iterdir())

    def check(*flags, code=0, command="halat", search=path):
        proc = subprocess.run([binary, command, "--json", *flags], cwd=home,
                              env=dict(os.environ, PATH=search), capture_output=True, timeout=60)
        assert proc.returncode == code, proc
        data = json.loads(proc.stdout)
        assert data["schema"] == 1 and data["ok"] == (code == 0)
        if "--show-paths" not in flags:
            assert "paths" not in data and home.name.encode() not in proc.stdout
        return data

    plain = check()
    assert plain["revision"] == manifest["revision"] and plain["path"] == "current"
    assert plain["native_build"] is None and plain == check(command="حالت")
    full = check("--native", "--show-paths")
    assert full["native_build"] and Path(full["paths"]["compiler"]).samefile(binary)
    assert set(home.iterdir()) == before
    assert full["toolchain"] == "host"
    driver = full["paths"]["driver"]
    tool_inventory.report(driver)
    # Exercise a deliberate path on Windows too, without relying on shell lookup.
    def explicit(*args, override=driver):
        return subprocess.run([binary, *args], cwd=home,
                              env=dict(os.environ, PATH=path, JABA_CC=override),
                              capture_output=True, timeout=90)
    chosen = json.loads(explicit("halat", "--native", "--show-paths", "--json").stdout)
    assert chosen["toolchain"] == "explicit" and chosen["native_build"]
    assert Path(chosen["paths"]["driver"]).samefile(driver)
    editor = json.loads(explicit("editor", "--json").stdout)
    for key in ("toolchain", "driver", "driver_found", "runtime", "revision"):
        assert editor[key] == chosen[key], key
    invalid = explicit("halat", "--native", "--json", override="./clang")
    assert invalid.returncode == 1 and not json.loads(invalid.stdout)["driver_found"]
    # Even an absolute project PATH entry can't supply the implicit driver.
    fake = home / Path(driver).name
    fake.write_bytes(b"must never run")
    fake.chmod(0o755)
    assert not check(code=1, search=str(home))["driver_found"]
    fake.unlink()
    # Use Clang's own test override in this disposable process only.
    # Exercise the real driver with SDK headers or the linker unavailable.
    for disabled in ("+-nostdinc", "+-fuse-ld=missing-jaba-linker"):
        failed = subprocess.run([binary, "halat", "--native", "--json"], cwd=home,
                                env=dict(os.environ, PATH=path, CCC_OVERRIDE_OPTIONS=disabled),
                                capture_output=True, timeout=60)
        report = json.loads(failed.stdout)
        assert failed.returncode == 1 and report["driver_found"] and report["native_build"] is False, failed
        assert report["issues"] and check("--native")["native_build"]
    missing = check("--native", code=1, search=str(root / "bin"))
    assert not missing["driver_found"] and missing["native_build"] is None
    other = home / binary.name
    other.write_bytes(b"never run")
    other.chmod(0o755)
    assert check(search=str(home) + os.pathsep + path)["path"] == "different"
    assert check(search="." + os.pathsep + path)["path"] == "current"
    alternate = home / "other/bin"
    alternate.mkdir(parents=True)
    shadow = alternate / binary.name
    shadow.write_bytes(b"never run")
    shadow.chmod(0o755)
    metadata = alternate.parent / kit.MANIFEST
    metadata.write_text(json.dumps({"compiler":"0.12.0-beta.1"}))
    search = str(alternate) + os.pathsep + path
    candidates = check(search=search)["candidates"]
    assert candidates[0] == {"status":"other-kit", "declared_version":"0.12.0-beta.1"}
    assert candidates[1]["status"] == "current"
    assert "path" in check("--show-paths", search=search)["candidates"][0]
    metadata.write_text(json.dumps({"compiler":"bogus\ntext"}))
    assert check(search=search)["candidates"][0]["declared_version"] is None
    if os.name != "nt":
        shadow.unlink()
        shadow.symlink_to(home / "removed")
        stale = check(search=search)
        assert stale["path"] == "current" and stale["candidates"][0]["status"] == "stale"
    runtime.rename(home / "original")
    assert not check("--native", code=1)["runtime"]
    runtime.write_bytes(b"unexpected runtime")
    assert check("--native", code=1)["native_build"] is None
    sample = home / "hello.jaba"
    sample.write_text('وليکه("سلام")\n', encoding="utf-8")
    output = home / ("hello.exe" if os.name == "nt" else "hello")
    failed = explicit("jor", "kra", sample, "-o", output)
    assert failed.returncode != 0 and b"matching compiler" in failed.stderr and not output.exists(), failed
    print("Installation health, private native probe, path precedence, missing and changed inputs passed")
