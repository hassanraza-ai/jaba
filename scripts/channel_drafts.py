"""Generate private review files for the existing unsigned beta. No feed is published."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

VERSION = "0.12.0-beta.2"
BASE = f"https://hassanraza-ai.github.io/jaba/downloads/v{VERSION}/"
RECEIPT = "io.github.hassanraza-ai.jaba.dev.210029e3da1d"
CATALOG = Path(__file__).with_name("beta-downloads.json")


def stage(downloads, destination):
    if destination.exists() or destination.is_symlink() or destination.resolve().is_relative_to(downloads.resolve()):
        raise ValueError("Choose a new, separate staging folder")
    records = json.loads(CATALOG.read_bytes())
    sums = "".join(f"{r['sha256']}  {n}\n" for n, r in sorted(records.items()))
    if (downloads / "SHA256SUMS").read_text() != sums:
        raise ValueError("Unexpected release checksums")
    for name, record in records.items():
        file = downloads / name
        if file.is_symlink() or not file.is_file() or file.stat().st_size != record["bytes"]:
            raise ValueError("Missing release file " + name)
        with file.open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != record["sha256"]:
                raise ValueError("Changed release file " + name)

    def artifact(suffix):
        return f"jaba-{VERSION}-{suffix}"

    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        folder = Path(tmp) / "beta"
        apt = folder / "apt"
        pool = apt / "pool"
        pool.mkdir(parents=True)
        deb = artifact("linux-x86_64.deb")
        shutil.copyfile(downloads / deb, pool / deb)
        index = subprocess.check_output(["dpkg-scanpackages", "pool", "/dev/null"], cwd=apt)
        if (b"Package: jaba-beta-kit\n" not in index or b"Architecture: amd64\n" not in index
                or records[deb]["sha256"].encode() not in index):
            raise ValueError("Unexpected Debian package metadata")
        (apt / "Packages").write_bytes(index)
        (apt / "Packages.gz").write_bytes(gzip.compress(index, mtime=0))
        winget = folder / "winget"
        winget.mkdir()
        exe = artifact("windows-x86_64-setup.exe")
        # JSON is a YAML 1.2 subset. Withhold the publisher/locale manifest
        # until the registry identity has been verified.
        common = dict(PackageIdentifier="HassanRazaAI.Jaba.Beta", PackageVersion=VERSION,
                      ManifestVersion="1.9.0")
        for kind, fields in [
            ("version", dict(DefaultLocale="en-US")),
            ("installer", dict(InstallerType="inno", Scope="user", UpgradeBehavior="uninstallPrevious",
                               Installers=[dict(Architecture="x64", InstallerUrl=BASE+exe,
                                                InstallerSha256=records[exe]["sha256"].upper())])),
        ]:
            suffix = ".installer" if kind == "installer" else ""
            (winget / (common["PackageIdentifier"] + suffix + ".yaml")).write_text(
                json.dumps(dict(**common, ManifestType=kind, **fields), indent=2) + "\n")
        brew = folder / "homebrew"
        brew.mkdir()
        arm = records[artifact("macos-aarch64.pkg")]["sha256"]
        intel = records[artifact("macos-x86_64.pkg")]["sha256"]
        (brew / "jaba-beta.rb").write_text(f'''cask "jaba-beta" do
  arch arm: "aarch64", intel: "x86_64"

  version "{VERSION}"
  sha256 arm: "{arm}",
         intel: "{intel}"

  url "{BASE}jaba-#{{version}}-macos-#{{arch}}.pkg"
  name "Jaba Beta"
  desc "Pakistani Pashto programming language"
  homepage "https://hassanraza-ai.github.io/jaba/"

  livecheck do
    skip "Beta changes require manual review"
  end

  pkg "jaba-#{{version}}-macos-#{{arch}}.pkg"
  uninstall pkgutil: "{RECEIPT}"
end
''')
        (folder / "REVIEW.txt").write_text(
            "Jaba project license is Apache-2.0. Private drafts only. No signed apt Release or WinGet publisher manifest.\n"
            "Check rights, registry names, signatures and native upgrades before publication.\n")
        folder.rename(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("downloads", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    stage(args.downloads, args.destination)
