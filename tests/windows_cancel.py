"""Cancel the test Inno wizard before installation on a disposable Windows runner."""
import ctypes
from ctypes import wintypes as win
import os
import subprocess
import time


def cancel(installer, destination):
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or os.name != "nt":
        raise RuntimeError("Disposable Windows runner only")
    user = ctypes.WinDLL("user32", use_last_error=True)
    callback = ctypes.WINFUNCTYPE(win.BOOL, win.HWND, win.LPARAM)
    user.EnumWindows.argtypes = [callback, win.LPARAM]
    user.GetWindowThreadProcessId.argtypes = [win.HWND, ctypes.POINTER(win.DWORD)]
    user.GetWindowTextW.argtypes = [win.HWND, win.LPWSTR, ctypes.c_int]
    user.IsWindowVisible.argtypes = [win.HWND]
    user.GetDlgItem.argtypes = [win.HWND, ctypes.c_int]
    user.GetDlgItem.restype = win.HWND
    user.PostMessageW.argtypes = [win.HWND, win.UINT, win.WPARAM, win.LPARAM]
    owner = win.DWORD()
    title = ctypes.create_unicode_buffer(512)
    closed = False
    confirmed = False
    # Inno runs the wizard in a temporary child. Only interact with this
    # specific process tree, never another window with the same title.
    setup = subprocess.Popen([installer, "/CURRENTUSER", "/SP-", f"/DIR={destination}"])
    pids = {setup.pid}

    @callback
    def visit(hwnd, unused):
        nonlocal closed, confirmed
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value not in pids or not user.IsWindowVisible(hwnd):
            return True
        user.GetWindowTextW(hwnd, title, len(title))
        if not closed and "Jaba development kit" in title.value:
            closed = bool(user.PostMessageW(hwnd, 0x0010, 0, 0))  # WM_CLOSE
        elif closed and not confirmed:
            yes = user.GetDlgItem(hwnd, 6)  # IDYES in the Exit Setup confirmation
            if yes and user.IsWindowVisible(yes):
                confirmed = bool(user.PostMessageW(yes, 0x00F5, 0, 0))  # BM_CLICK
        return True

    try:
        end = time.monotonic() + 50
        while setup.poll() is None and time.monotonic() < end:
            if len(pids) == 1:
                children = subprocess.check_output(
                    ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                     f'(Get-CimInstance Win32_Process -Filter "ParentProcessId={setup.pid}").ProcessId'],
                    text=True, timeout=15)
                pids.update(int(v) for v in children.split() if v.isdigit())
            user.EnumWindows(visit, 0)
            time.sleep(.2)
        assert closed and setup.poll() == 2, (closed, confirmed, setup.poll())
        assert not destination.exists()
        print("Installer wizard canceled before file changes")
    finally:
        if setup.poll() is None:
            subprocess.run(["taskkill.exe", "/PID", str(setup.pid), "/T", "/F"], timeout=20)
