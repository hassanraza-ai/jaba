"""Exercise a locally built, unsigned manager under a disposable GUI profile."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import desktop_actions as desktop
import kit
from manager_package import package


source = Path(sys.argv[1]).resolve(strict=True)
expected = kit.digest(source / kit.MANIFEST)
with tempfile.TemporaryDirectory(prefix="Jaba ژبه ") as temp:
    work = Path(temp)
    folder = work / "زما بنډل"
    package(source, expected, folder)
    gui = folder / ("JabaManager.app/Contents/MacOS/JabaManager" if sys.platform == "darwin"
                    else desktop.LAUNCH)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("PYTHON", "VIRTUAL_ENV"))}
    env.update(HOME=temp, USERPROFILE=temp, XDG_CONFIG_HOME=temp, XDG_DATA_HOME=temp)
    if os.name != "nt":
        env["PATH"] = "/usr/bin:/bin"
    # Change the working directory. No kit directory or Python venv on PATH.
    subprocess.run([gui, "--smoke"], cwd=work, env=env, check=True, timeout=120)
    kit.verify(folder / "kit", expected)
    if sys.platform == "darwin":
        import plistlib
        plist = plistlib.loads((folder / "JabaManager.app/Contents/Info.plist").read_bytes())
        doc = plist["CFBundleDocumentTypes"][0]
        assert doc["LSHandlerRank"] == "Alternate" and doc["CFBundleTypeRole"] == "Viewer"
        assert doc["CFBundleTypeExtensions"] == ["jaba"]
        if os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted":
            desktop.register(folder, "add")
            desktop.register(folder, "remove")
    print("Standalone manager entered and left Tk with its paired kit", kit.HOST)
