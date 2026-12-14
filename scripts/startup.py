"""Check the installed WebKit view inside a private Xvfb and D-Bus session."""
import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def rendered(element):
    if not element:
        return False
    if element.get_role() == Atspi.Role.PUSH_BUTTON and element.get_name() == "Select image":
        return True
    return any(rendered(element.get_child_at_index(i))
               for i in range(element.get_child_count()))


desktop = Atspi.get_desktop(0)
with subprocess.Popen([sys.argv[1]]) as app:
    try:
        deadline = time.monotonic() + 40
        while time.monotonic() < deadline:
            if app.poll() is not None:
                raise RuntimeError("Weedout exited before rendering Home")
            try:
                if rendered(desktop):
                    print("Weedout rendered the launch screen.")
                    break
            except GLib.Error:
                pass  # The WebKit accessibility tree can change during startup.
            time.sleep(0.25)
        else:
            raise RuntimeError("Weedout did not render Home")
    finally:
        app.terminate()
