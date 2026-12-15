"""Exercise Weedout in a private Xvfb and D-Bus session."""
import ctypes
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib


def find(element, role, name):
    if element.get_role() == role and name in (element.get_name() or ""):
        return element
    for i in range(element.get_child_count()):
        child = element.get_child_at_index(i)
        match = child and find(child, role, name)
        if match:
            return match


def wait(role, name):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        if os.waitpid(pid, os.WNOHANG)[0]:
            raise RuntimeError("Weedout exited early")
        try:
            match = find(desktop, role, name)
            if match:
                return match
        except GLib.Error:
            pass  # The accessibility tree can change during startup.
        time.sleep(0.25)
    raise RuntimeError("Missing control: " + name)


def xd(*args):
    return subprocess.check_output(["xdotool", *args], text=True, timeout=10).strip()


def close(window):
    # Bare Xvfb has no window manager to translate Alt+F4 into WM_DELETE_WINDOW.
    x = ctypes.CDLL("libX11.so.6")
    x.XOpenDisplay.restype = ctypes.c_void_p
    display = ctypes.c_void_p(x.XOpenDisplay(None))
    assert display.value
    protocols = x.XInternAtom(display, b"WM_PROTOCOLS", 0)
    delete = x.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
    # XClientMessageEvent in the XEvent union on amd64.
    event = (ctypes.c_long * 24)(33, 0, 1, display.value, window, protocols, 32, delete)
    assert x.XSendEvent(display, window, 0, 0, ctypes.byref(event))
    x.XCloseDisplay(display)


desktop = Atspi.get_desktop(0)
# Adopt orphaned WebKit helpers so a clean host exit cannot hide a renderer crash.
PR_SET_CHILD_SUBREAPER = 36
if ctypes.CDLL(None).prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0):
    raise RuntimeError("Cannot supervise WebKit")
if sys.argv[1].endswith(".desktop"):
    pids = []
    launcher = Gio.DesktopAppInfo.new_from_filename(sys.argv[1])
    launcher.launch_uris_as_manager([], None, GLib.SpawnFlags.DO_NOT_REAP_CHILD,
                                    None, None, lambda _, child, *args: pids.append(child), None)
    pid, = pids
else:
    pid = os.posix_spawn(sys.argv[1], [sys.argv[1]], os.environ)

try:
    wait(Atspi.Role.PUSH_BUTTON, "Select image")
    window = int(xd("search", "--all", "--onlyvisible", "--pid", str(pid), "--name", "^Weedout$").splitlines()[0])
    recent = wait(Atspi.Role.PUSH_BUTTON, "square.png")
    retain = wait(Atspi.Role.CHECK_BOX, "Save new photos")
    checked = retain.get_state_set().contains(Atspi.StateType.CHECKED)
    if os.getenv("WEEDOUT_SMOKE_REOPEN"):
        assert checked, "Library preference was lost"
        assert recent.do_action(0)
        save = wait(Atspi.Role.PUSH_BUTTON, "Save PNG")
        assert save.do_action(0)
        dialog_search = ["--onlyvisible", "--name", "^Save Weedout PNG$"]
        dialogs = xd("search", "--sync", *dialog_search).splitlines()
        deadline = time.monotonic() + 5
        while dialogs:
            if time.monotonic() >= deadline:
                raise RuntimeError(f"Save dialog still visible: {dialogs}")
            # Closing the top window can also dismiss other matching windows.
            xd("windowfocus", "--sync", dialogs[-1], "key", "Escape")
            time.sleep(0.5)
            result = subprocess.run(["xdotool", "search", *dialog_search],
                                    capture_output=True, text=True, timeout=10)
            if result.returncode not in (0, 1) or result.stderr:
                raise RuntimeError(f"Cannot check Save dialog: {result.stderr}")
            dialogs = result.stdout.splitlines()
    else:
        assert not checked, "Expected private imports"
        assert retain.do_action(0)
        time.sleep(0.5)
        assert retain.get_state_set().contains(Atspi.StateType.CHECKED)
    close(window)
    signal.alarm(15)
    _, status = os.waitpid(pid, 0)
    assert os.waitstatus_to_exitcode(status) == 0, status
    helpers = {}
    while True:
        try:
            child = os.waitid(os.P_ALL, 0, os.WEXITED | os.WNOWAIT)
        except ChildProcessError:
            break
        name = Path(f"/proc/{child.si_pid}/comm").read_text().strip()
        code = os.waitstatus_to_exitcode(os.waitpid(child.si_pid, 0)[1])
        print(name, "exit", code)
        if name.startswith("WebKit"):
            helpers[child.si_pid] = (name, code)
    signal.alarm(0)
    assert any(name.startswith("WebKitWebProces") for name, _ in helpers.values()), helpers
    assert all(code == 0 for _, code in helpers.values()), helpers
    print("Weedout rendered the saved project and exited cleanly.")
finally:
    try:
        if not os.waitpid(pid, os.WNOHANG)[0]:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
    except ChildProcessError:
        pass
