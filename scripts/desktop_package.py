"""Build unsigned native development packages from a trusted kit."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile

import kit


def receipt(info):
    return "io.github.hassanraza-ai.jaba.dev." + info["revision"][:12]


def windows(root, work, out, name, version):
    with zipfile.ZipFile(out / f"{name}.zip", "x", zipfile.ZIP_DEFLATED) as archive:
        for item in sorted(root.rglob("*")):
            if item.is_file():
                archive.write(item, name + "/" + item.relative_to(root).as_posix())
    # Compile a fixed relative source tree. Keep installer metadata outside
    # the kit so that verifying an installed manifest still checks every file.
    script = work / "setup.iss"
    script.write_text(f"""[Setup]
AppName=Jaba development kit
AppId={name}
AppVersion={version}
DefaultDirName={{localappdata}}\\Programs\\{name}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
UsePreviousAppDir=no
OutputDir=results
OutputBaseFilename={name}-setup
Compression=lzma2
[Files]
Source: "payload\\*"; DestDir: "{{app}}\\kit"; Flags: recursesubdirs createallsubdirs ignoreversion
""", encoding="ascii")
    compiler = shutil.which("ISCC.exe") or r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
    subprocess.run([compiler, "/Q", script], cwd=work, check=True, timeout=240)


def package(source, expected, destination):
    info = kit.verify(source, expected)
    if kit.HOST not in ("windows-x86_64", "macos-x86_64", "macos-aarch64"):
        raise ValueError("Use a native Windows x64 or macOS Intel/Apple Silicon host")
    if destination.exists() or destination.is_symlink() or destination.resolve().is_relative_to(source.resolve()):
        raise ValueError("Choose a new output directory outside the kit")
    name = "jaba-" + info["id"]
    with tempfile.TemporaryDirectory(dir=destination.parent.resolve()) as folder:
        work = Path(folder)
        out = work / "results"
        out.mkdir()
        root = work / "payload"
        shutil.copytree(source, root, symlinks=True)
        kit.verify(root, expected)
        if kit.SYSTEM == "windows":
            windows(root, work, out, name, kit.BETA if info["compiler"] == kit.BETA else "0.9.0-dev")
        else:
            arch = "arm64" if kit.ARCH == "aarch64" else "x86_64"
            for binary in (kit.CLI, kit.RUNTIME):
                subprocess.run(["lipo", root / binary, "-verify_arch", arch], check=True)
            subprocess.run(["pkgbuild", "--root", root, "--identifier", receipt(info),
                            "--version", "0.12.0.1" if info["compiler"] == kit.BETA else "0.9.0",
                            "--install-location", "/opt/" + name,
                            "--ownership", "recommended", out / f"{name}.pkg"], check=True)
        checks = "".join(f"{kit.digest(p)}  {p.name}\n" for p in sorted(out.iterdir()))
        (out / "SHA256SUMS").write_text(checks, encoding="ascii")
        out.rename(destination)
        print(checks, end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kit", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--sha256", required=True, help="Trusted digest of jaba-kit.json")
    args = parser.parse_args()
    package(args.kit, args.sha256, args.output)
