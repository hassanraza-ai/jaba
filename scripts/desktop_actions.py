"""Opt-in, per-user source viewer. Never alter a user's default editor."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

APP = "io.github.hassanraza-ai.JabaViewer"
LAUNCH = Path("JabaManager/JabaManager.exe" if os.name == "nt" else "JabaManager/JabaManager")
LSREGISTER = Path("/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister")


def source_file(name):
    path = Path(name).absolute()
    if path.suffix.lower() != ".jaba" or path.is_symlink() or not path.is_file():
        raise ValueError("Choose a regular .jaba source file")
    if path.stat().st_size > 2 * 1024 * 1024:
        raise ValueError("Use an editor to open files over 2 MiB")
    return path, path.read_text(encoding="utf-8")


def terminal(folder):
    # Launch only an OS terminal, with a literal working directory.
    if os.name == "nt":
        cmd = [Path(os.environ["SystemRoot"]) / "System32/cmd.exe", "/d"]
        subprocess.Popen(cmd, cwd=folder, creationflags=subprocess.CREATE_NEW_CONSOLE)
    elif sys.platform == "darwin":
        subprocess.Popen(["/usr/bin/open", "-a", "Terminal", folder])
    else:
        binary = Path("/usr/bin/x-terminal-emulator")
        if not binary.is_file():
            raise ValueError("Open a terminal in " + str(folder))
        subprocess.Popen([binary], cwd=folder)


def linux_entry(binary):
    # Desktop Entry Exec quoting and key-value escaping are separate layers.
    raw = str(binary)
    if not binary.is_absolute() or any(ch in raw for ch in "\r\n\0"):
        raise ValueError("Expected an absolute launcher path")
    raw = "".join("\\" + ch if ch in '\\"$`' else ch for ch in raw)
    escaped = raw.replace("\\", "\\\\").replace("%", "%%")
    return ('[Desktop Entry]\nType=Application\nName=Jaba Viewer\nName[ps]=ژبه\n'
            'Icon=text-x-generic\nCategories=Development;\nTerminal=false\n'
            'MimeType=text/x-jaba;\nExec="' + escaped + '" --open %f\n').encode()


def linux(root, action, data):
    target = data / "applications" / (APP + ".desktop")
    if not target.is_absolute() or target.is_symlink() or target.parent.is_symlink():
        raise ValueError("Use an absolute personal applications directory without links")
    payload = linux_entry(root / LAUNCH)
    if target.exists() and (not target.is_file() or target.read_bytes() != payload):
        raise ValueError("Existing desktop entry preserved")
    if action == "add" and not target.exists():
        target.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=target.parent) as tmp:
            draft = Path(tmp) / "launcher"
            draft.write_bytes(payload)
            draft.chmod(0o644)
            os.link(draft, target)
    elif action == "remove" and target.exists():
        target.unlink()
    if action != "preview" and target.parent.exists() and Path("/usr/bin/update-desktop-database").is_file():
        subprocess.run(["/usr/bin/update-desktop-database", target.parent], check=True)
    return str(target)


def windows(root, action, prefix=r"Software\Classes"):
    import winreg as reg
    # Always quote the executable, even when its path contains no spaces.
    if '"' in str(root) or '%' in str(root):
        raise ValueError("Choose a path without percent or quote characters")
    command = f'"{root / LAUNCH}" --open "%1"'
    viewer = prefix + "\\" + APP
    branch = viewer + r"\shell\open\command"
    choices = prefix + r"\.jaba\OpenWithProgids"

    def read(key, name):
        try:
            with reg.OpenKey(reg.HKEY_CURRENT_USER, key) as opened:
                return reg.QueryValueEx(opened, name)
        except FileNotFoundError:
            return None

    previous = read(branch, "")
    option = read(choices, APP)
    if previous not in (None, (command, reg.REG_SZ)) or option not in (None, ("", reg.REG_SZ)):
        raise ValueError("Changed desktop association preserved")
    if previous is None and option is not None:
        raise ValueError("Unexpected registration preserved")
    if action == "add":
        for key, name, value in ((branch, "", command), (choices, APP, "")):
            with reg.CreateKey(reg.HKEY_CURRENT_USER, key) as opened:
                reg.SetValueEx(opened, name, 0, reg.REG_SZ, value)
    elif action == "remove" and previous:
        for key, name in ((choices, APP), (branch, "")):
            if read(key, name) is not None:
                with reg.OpenKey(reg.HKEY_CURRENT_USER, key, 0, reg.KEY_SET_VALUE) as opened:
                    reg.DeleteValue(opened, name)
        for key in (branch, viewer + r"\shell\open", viewer + r"\shell", viewer):
            with reg.OpenKey(reg.HKEY_CURRENT_USER, key) as opened:
                if reg.QueryInfoKey(opened)[:2] != (0, 0):
                    break
            reg.DeleteKey(reg.HKEY_CURRENT_USER, key)
    return "HKCU\\" + choices + " → " + command


def register(root, action):
    if action not in ("preview", "add", "remove") or not root.is_absolute():
        raise ValueError("Expected an absolute installation and preview, add or remove")
    if sys.platform == "darwin":
        bundle = root / "JabaManager.app"
        if bundle.is_symlink() or not (bundle / "Contents/MacOS/JabaManager").is_file():
            raise ValueError("Select a built JabaManager.app")
        if action != "preview":
            subprocess.run([LSREGISTER, "-f" if action == "add" else "-u", bundle], check=True)
        return str(bundle)
    if action == "add" and not (root / LAUNCH).is_file():
        raise ValueError("Build the trusted standalone manager first")
    if os.name == "nt":
        return windows(root, action)
    data = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share")
    return linux(root, action, data)


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("installation", type=Path)
    parser.add_argument("action", choices=["preview", "add", "remove"], default="preview", nargs="?")
    args = parser.parse_args()
    print(register(args.installation.resolve(strict=True), args.action))
