"""Build a private desktop folder with a standalone manager beside a verified native kit."""
import argparse
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import kit


def package(source, expected, dest):
    source = source.resolve(strict=True)
    kit.verify(source, expected)
    if dest.exists() or dest.is_symlink() or dest.resolve().is_relative_to(source):
        raise ValueError("Choose an unused destination outside the kit")
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent.resolve()) as tmp:
        root = Path(tmp)
        result = root / "product"
        result.mkdir()
        shutil.copytree(source, result / "kit", symlinks=True)
        kit.verify(result / "kit", expected)
        entry = result / "kit/scripts/jaba_manager.py"
        if not entry.is_file() or not entry.with_name("desktop_actions.py").is_file():
            raise ValueError("Build a new kit including the desktop modules")
        # Some portable Python builds expose Tcl/Tk via their own rpath,
        # which the freezer cannot discover when inspecting _tkinter.
        libs = [(str(path), ".") for path in (Path(sys.base_prefix) / "lib").glob("libtcl*.so")
                if path.is_file()] if sys.platform == "linux" else []
        spec = root / "manager.spec"
        spec.write_text(f"""a = Analysis([{str(entry)!a}], pathex=[{str(entry.parent)!a}], hiddenimports=['tkinter'], binaries={libs!a})
pyz = PYZ(a.pure)
exe = EXE(pyz, a.scripts, [], exclude_binaries=True, name='JabaManager', console=False)
bundle = COLLECT(exe, a.binaries, a.datas, name='JabaManager')
""" + ("""app = BUNDLE(bundle, name='JabaManager.app',
    bundle_identifier='io.github.hassanraza-ai.JabaViewer',
    info_plist={'CFBundleDocumentTypes': [dict(CFBundleTypeName='Jaba source',
        CFBundleTypeExtensions=['jaba'], CFBundleTypeRole='Viewer', LSHandlerRank='Alternate')]})
""" if sys.platform == "darwin" else ""), encoding="utf-8")
        subprocess.run([sys.executable, "-B", "-m", "PyInstaller", "--log-level", "WARN",
                        "--distpath", result, "--workpath", root / "work", spec],
                       cwd=root, check=True, timeout=300)
        if sys.platform == "darwin":
            shutil.rmtree(result / "JabaManager")
        kit.verify(result / "kit", expected)
        result.rename(dest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--sha256", required=True)
    args = parser.parse_args()
    package(args.source, args.sha256, args.destination)
