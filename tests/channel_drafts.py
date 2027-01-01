"""Compare local channel drafts to all six original beta artifacts."""
import gzip
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import channel_drafts as channels

source = Path(sys.argv[1])
records = json.loads(channels.CATALOG.read_bytes())
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    stage = root / "review"
    channels.stage(source, stage)
    index = (stage / "apt/Packages").read_bytes()
    assert index == gzip.decompress((stage / "apt/Packages.gz").read_bytes())
    assert index.count(b"Package: jaba-beta-kit\n") == 1 and b"Version: 0.12.0~beta.2\n" in index
    manifest = json.loads(next((stage / "winget").glob("*.installer.yaml")).read_bytes())
    item, = manifest["Installers"]
    assert manifest["Scope"] == "user" and item["Architecture"] == "x64"
    assert item["InstallerUrl"].startswith("https://hassanraza-ai.github.io/jaba/downloads/v0.12.0-beta.2/")
    assert records[item["InstallerUrl"].split("/")[-1]]["sha256"] == item["InstallerSha256"].lower()
    cask = stage / "homebrew/jaba-beta.rb"
    for arch in ("aarch64", "x86_64"):
        assert records[f"jaba-{channels.VERSION}-macos-{arch}.pkg"]["sha256"] in cask.read_text()
    if shutil.which("ruby"):
        subprocess.run(["ruby", "-c", cask], check=True)
    broken = root / "inputs"
    broken.mkdir()
    (broken / "SHA256SUMS").write_bytes(b"incorrect")
    try:
        channels.stage(broken, root / "bad")
    except ValueError:
        pass
    else:
        raise AssertionError("Accepted a different release")
    assert not (root / "bad").exists()
    print("Reviewed apt index, WinGet installer, Mac architecture hashes and rejection of changed input")
