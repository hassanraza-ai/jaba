"""Assemble an internal Ubuntu Complete kit without changing an installed kit."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

sys.dont_write_bytecode = True
import kit

WHEEL = ("https://files.pythonhosted.org/packages/9d/ef/"
         "494f128ea7ec3345850bbd75d2cb7b987006fb5601c37543e8fa83e5e3d4/"
         "ziglang-0.14.1-py3-none-manylinux_2_12_x86_64.manylinux2010_x86_64.musllinux_1_1_x86_64.whl")
SIZE = 83_184_072
SHA = "6eb9d4d759b292c83810dbee2e9e8e3fbfbf01d864e6e9811bae711fd74e1c2f"


def assemble(source, expected, destination, wheel):
    if kit.HOST != "linux-x86_64":
        raise ValueError("Use an Ubuntu x86-64 build host")
    if destination.exists() or destination.is_symlink() or destination.resolve().is_relative_to(source.resolve()):
        raise ValueError("نوی فولډر غوره کړه. Choose a new folder outside the Lite kit.")
    info = kit.verify(source, expected)
    if "toolchain" in info:
        raise ValueError("Supply a Lite kit")
    with (wheel.open("rb") if wheel else urllib.request.urlopen(WHEEL, timeout=90)) as stream:
        data = stream.read(SIZE + 1)
    if len(data) != SIZE or hashlib.sha256(data).hexdigest() != SHA:
        raise ValueError("د وسيلې فايل سم نه دے. Check the Zig 0.14.1 wheel and SHA-256.")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        out = Path(tmp).resolve() / "kit"
        shutil.copytree(source, out, symlinks=True)
        kit.verify(out, expected)
        tools = out / "toolchain"
        tools.mkdir()
        with zipfile.ZipFile(io.BytesIO(data)) as package:
            # This exact wheel contains the driver, headers, linker, runtime
            # sources and upstream notices. No pip install or Python entry point.
            for item in package.infolist():
                if not item.filename.startswith("ziglang/") or item.is_dir():
                    continue
                relative = Path(item.filename.removeprefix("ziglang/"))
                if relative.is_absolute() or ".." in relative.parts:
                    raise ValueError("Invalid wheel path")
                target = tools / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                with package.open(item) as src, target.open("xb") as dest:
                    shutil.copyfileobj(src, dest)
        (tools / "zig").chmod(0o755)
        for file in (tools, *tools.rglob("*")):
            if file.is_dir():
                file.chmod(0o755)
            elif file != tools / "zig":
                file.chmod(0o644)
        info["toolchain"] = kit.COMPLETE
        info["id"] = kit.kit_id(info["compiler"], info["revision"], kit.HOST, kit.COMPLETE)
        info["files"] = kit.inventory(out)
        manifest = out / kit.MANIFEST
        manifest.write_text(json.dumps(info, ensure_ascii=False, sort_keys=True, indent=2)+"\n",
                            encoding="utf-8")
        digest = kit.digest(manifest)
        env = dict(os.environ, PATH=str(out / "bin"), HOME=tmp, XDG_CACHE_HOME=tmp)
        report = json.loads(subprocess.check_output(
            [out / kit.CLI, "halat", "--native", "--json"], cwd=tmp, env=env, timeout=180))
        if not report["native_build"] or report.get("toolchain") != kit.COMPLETE:
            raise ValueError("بنډل سم نه دے. Rebuild Lite with Complete support.")
        kit.verify(out, digest)
        if destination.exists() or destination.is_symlink():
            raise ValueError("Destination appeared during staging")
        out.rename(destination)
        return digest


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lite", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--sha256", required=True, help="Trusted Lite manifest digest")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--wheel", type=Path, help="Local pinned Zig wheel for offline assembly")
    mode.add_argument("--download", action="store_true", help="Fetch the pinned wheel over HTTPS")
    args = parser.parse_args()
    try:
        print(assemble(args.lite, args.sha256, args.destination, args.wheel))
    except (OSError, ValueError, KeyError, subprocess.SubprocessError, zipfile.BadZipFile) as exc:
        sys.exit(f"غلطي — {exc}")
