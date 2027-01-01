"""Package a verified local development kit on Ubuntu 24.04 amd64."""
import argparse
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

import kit


def package(root, expected, output):
    os_info = platform.freedesktop_os_release()
    if (kit.HOST, os_info["ID"], os_info["VERSION_ID"]) != ("linux-x86_64", "ubuntu", "24.04"):
        raise ValueError("Build on Ubuntu 24.04 x86-64")
    info = kit.verify(root, expected)
    if info["compiler"] in kit.SUPPORTED_BETAS and info["compiler"] != kit.BETA:
        raise ValueError("Use the matching checkout to repackage an older beta")
    if not os.access(root / kit.CLI, os.X_OK):
        raise ValueError("Compiler is not executable")
    if output.exists() or output.is_symlink() or output.resolve().is_relative_to(root.resolve()):
        raise ValueError("Choose a new output directory outside the kit")
    name = "jaba-" + info["id"]
    beta = info["compiler"] == kit.BETA
    package_name = "jaba-beta-kit" if beta else "jaba-dev-kit"
    version = kit.BETA.replace("-beta.", "~beta.") if beta else "0.9.0~dev." + info["revision"][:12]
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        work = Path(tmp)
        results = work / "results"
        results.mkdir()
        package_root = work / "package"
        payload = package_root / "opt" / name
        shutil.copytree(root, payload, symlinks=True)
        kit.verify(payload, expected)
        for path in [package_root, payload.parent, payload, *payload.rglob("*")]:
            path.chmod(0o755 if path.is_dir() or path == payload / kit.CLI else 0o644)
        # The package owns its entry point. A relative link also works in
        # an isolated dpkg root. Keep the portable archive unchanged.
        command = package_root / "usr/bin/jaba"
        command.parent.mkdir(parents=True)
        for folder in (command.parent, command.parent.parent):
            folder.chmod(0o755)
        command.symlink_to(Path("../../opt") / name / kit.CLI)
        # shared-mime-info discovers these declarations via its normal
        # dpkg trigger. No handler or executable action is registered.
        mime = package_root / "usr/share/mime/packages/io.github.hassanraza_ai.Jaba.xml"
        mime.parent.mkdir(parents=True)
        for parent in mime.parents:
            if parent == package_root:
                break
            parent.chmod(0o755)
        mime.write_text("""<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="text/x-jaba">
    <comment>Jaba source file</comment>
    <comment xml:lang="ps">د ژبې فايل</comment>
    <sub-class-of type="text/plain"/>
    <generic-icon name="text-x-generic"/>
    <glob pattern="*.jaba"/>
  </mime-type>
</mime-info>
""", encoding="utf-8")
        mime.chmod(0o644)
        other = "jaba-dev-kit" if beta else "jaba-beta-kit"
        control = package_root / "DEBIAN"
        control.mkdir(mode=0o755)
        (control / "control").write_text(
            f"Package: {package_name}\nVersion: {version}\nArchitecture: amd64\n"
            "Maintainer: Jaba project <hassanraza-ai@users.noreply.github.com>\n"
            "Section: devel\nPriority: optional\n"
            f"Conflicts: {other}\n"
            "Depends: clang-18, build-essential\n"
            "Suggests: python3 (>= 3.11)\n"
            "Description: Jaba development compiler, runtime and offline guide\n",
            encoding="ascii",
        )
        archive = results / (name + ".tar.gz")
        deb = results / (name + ".deb" if beta else f"jaba-dev-kit_{version}_amd64.deb")
        subprocess.run(["tar", "--sort=name", "--mtime=@0", "--owner=0", "--group=0",
                        "--numeric-owner", "-czf", archive, "-C", payload.parent, name], check=True)
        subprocess.run(["dpkg-deb", "--root-owner-group", "--build", package_root, deb],
                       env={**os.environ, "SOURCE_DATE_EPOCH": "0"}, check=True)
        checks = "".join(f"{kit.digest(p)}  {p.name}\n" for p in (archive, deb))
        (results / "SHA256SUMS").write_text(checks, encoding="ascii")
        results.rename(output)
        print(checks, end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kit", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--sha256", required=True, help="Trusted digest of jaba-kit.json")
    args = parser.parse_args()
    package(args.kit, args.sha256, args.output)
