"""Native X11 regression for the portable app. Run via linux-input.sh only."""
import base64
import ctypes
import os
from pathlib import Path
import signal
import subprocess as sp
import sys
import time

import gi

if (os.getenv("DISPLAY") != ":157" or not Path("/tmp/.X11-unix/X157").is_socket()
        or os.getenv("WAYLAND_DISPLAY") or Path("/mnt/wslg").exists()
        or os.readlink("/proc/self/ns/net") == os.getenv("OUTNET", os.readlink("/proc/self/ns/net"))
        or not Path("/test/app/weedout").is_file()):
    sys.exit("Private Xvfb required")


def exit_status(code):
    if code >= 0:
        return str(code)
    try:
        return signal.Signals(-code).name
    except ValueError:
        return f"signal {-code}"


def supervise():
    # Adopt orphaned WebKit helpers in a process with no other children.
    # The driver bounds the entire shutdown, including late helper exits.
    PR_SET_CHILD_SUBREAPER = 36
    libc = ctypes.CDLL(None, use_errno=True)
    libc.prctl.argtypes = [ctypes.c_int] + [ctypes.c_ulong] * 4
    libc.prctl.restype = ctypes.c_int
    if libc.prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "Cannot monitor Weedout descendants")
    status = sp.call(["/test/app/weedout"], cwd="/test/app")
    print("Weedout exit", exit_status(status))
    failed = status != 0
    web_seen = False
    while True:
        try:
            child = os.waitid(os.P_ALL, 0, os.WEXITED | os.WNOWAIT)
        except ChildProcessError:
            break
        # Read comm before reaping. Linux can truncate it to 15 characters.
        name = Path(f"/proc/{child.si_pid}/comm").read_text().strip()
        code = os.waitstatus_to_exitcode(os.waitpid(child.si_pid, 0)[1])
        print(name, "exit", exit_status(code))
        # The picker leaves sandbox wrappers that are killed on teardown
        # even when Weedout and both WebKit processes exit cleanly.
        if status == 0 and name == "bwrap" and code == -signal.SIGKILL:
            continue
        web_seen |= name.startswith("WebKitWebProces")
        failed |= code != 0
    if failed:
        sys.exit(1)
    if not web_seen:
        sys.exit("No WebKit web process exit observed")
    sys.exit(0)


if sys.argv[1:] == ["supervise"]:
    supervise()


def launch():
    return sp.Popen([sys.executable, "-u", "input.py", "supervise"])


def check_shutdown(app):
    try:
        status = app.wait(timeout=10)
    except sp.TimeoutExpired as error:
        raise AssertionError(
            f"Timed out after {error.timeout} seconds waiting for Weedout and its helpers to exit"
        ) from None
    if status != 0:
        raise AssertionError(f"Weedout or helper shutdown failed (supervisor exit {exit_status(status)})")


gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gdk, GdkPixbuf, GLib, Gtk


def source():
    window = Gtk.Window(title="Synthetic source")
    window.move(1330, 300)
    button = Gtk.Button(label="Drag PNG")
    button.set_size_request(180, 100)
    button.drag_source_set(Gdk.ModifierType.BUTTON1_MASK,
                           [Gtk.TargetEntry.new("text/uri-list", 0, 0)], Gdk.DragAction.COPY)

    def provide(w, ctx, data, info, when):
        Path("requested").touch()
        data.set_uris(Path("uris").read_text().splitlines())

    button.connect("drag-data-get", provide)
    window.add(button)
    window.show_all()
    # Offer exactly one encoded format and count requests without reading a clipboard.
    selection = Gdk.SELECTION_CLIPBOARD

    def supply(widget, data, info, when):
        Path("read").touch()
        data.set(data.get_target(), 8, Path("home/drop." + data.get_target().name().split("/")[1]).read_bytes())

    def change(_):
        kind = Path("format").read_text()
        if kind == "text":
            Gtk.Clipboard.get(selection).set_text("synthetic-folder", -1)
            return
        Gtk.selection_clear_targets(window, selection)
        Gtk.selection_add_target(window, selection, Gdk.Atom.intern("image/" + kind, False), 0)
        assert Gtk.selection_owner_set(window, selection, Gdk.CURRENT_TIME)

    window.connect("selection-get", supply)
    button.connect("clicked", change)
    change(None)
    Gtk.main()


if len(sys.argv) > 1:
    source()
    sys.exit()


def xd(*args):
    return sp.check_output(["xdotool", *map(str, args)], text=True).strip()


def walk(element):
    yield element
    for i in range(element.get_child_count()):
        child = element.get_child_at_index(i)
        if child:
            yield from walk(child)


def find(label, named=False):
    for _ in range(35):
        try:
            for item in walk(desktop):
                if (item.get_name() or "").startswith(label):
                    return item
                if not named and "Text" in item.get_interfaces() and Atspi.Text.get_text(item, 0, -1).startswith(label):
                    return item
        except GLib.Error as error:
            # A picker can disappear or lose Text between discovery and get_text.
            stale_text = error.message.startswith("No such interface") and "org.a11y.atspi.Text" in error.message
            if error.domain != "atspi_error" or not ("no longer exists" in error.message or stale_text):
                raise
        time.sleep(.15)
    raise AssertionError(label)


def hit(label):
    rect = find(label, named=True).get_extents(Atspi.CoordType.SCREEN)
    xd("mousemove", rect.x + rect.width // 2, rect.y + rect.height // 2, "click", 1)
    time.sleep(.4)


def drag(*uris, allowed=True, leave=False):
    Path("requested").unlink(missing_ok=True)
    Path("uris").write_text("\n".join(uris))
    xd("mousemove", 1410, 350, "mousedown", 1)
    for x in range(1380, 300, -30):
        xd("mousemove", x, 440)
        time.sleep(.035)
    time.sleep(.3)
    if allowed:
        find("Release to open")
    if leave:
        xd("mousemove", 1500, 500)
        find("Drop an image")
    xd("mouseup", 1)
    time.sleep(.6)
    assert Path("requested").exists() == (allowed and not leave), "Unexpected URI request"


def key(name):
    xd("key", name)
    time.sleep(.5)


def check_editor(name):
    find("Remove background")
    find(name)
    print("Editor opened", name)


Path("jwmrc").write_text("<JWM><WindowStyle><Width>6</Width><Height>30</Height></WindowStyle><Key mask=\"A\" key=\"F4\">close</Key></JWM>")
sp.Popen(["wm/bin/jwm", "-f", "/test/jwmrc"],
         env=dict(os.environ, LD_LIBRARY_PATH="/test/wm/lib/x86_64-linux-gnu"))
time.sleep(1)
assert "window id" in sp.check_output(["xprop", "-root", "_NET_SUPPORTING_WM_CHECK"], text=True)
desktop = Atspi.get_desktop(0)
image = GdkPixbuf.Pixbuf.new(GdkPixbuf.Colorspace.RGB, False, 8, 384, 256)
image.fill(0xffa000ff)
image.savev("home/drop.png", "png", [], [])
image.savev("home/drop.jpeg", "jpeg", [], [])
# Same solid orange rectangle, encoded losslessly with libwebp.
Path("home/drop.webp").write_bytes(base64.b64decode("UklGRiYAAABXRUJQVlA4TBkAAAAvf8E/AAdQ0P5H/wMAivT/P0X0P/W///0HAA=="))
Path("format").write_text("png")
Path("home/link.png").symlink_to("drop.png")
os.mkfifo("home/pipe.png")
Path("home/bad.png").write_bytes(b"GIF89a")
with open("home/large.png", "wb") as file:
    file.truncate(64 * 1024 * 1024 + 1)
sp.Popen([sys.executable, "input.py", "source"])
find("Drag PNG")
app = launch()
find("Select image")
win = xd("search", "--onlyvisible", "--name", "^Weedout$").splitlines()[0]
xd("windowactivate", win)
png = "file:///test/home/drop.png"
hit("Remove a background")
drag(png, leave=True)
drag(png)
check_editor("drop.png")
drag(png, allowed=False)
key("ctrl+v")
check_editor("drop.png")
key("Escape")
find("Resume edit")
drag(png)
hit("Keep editing")
drag(png)
find("Discard")
drag("file:///test/home/bad.png", allowed=False)
hit("Discard")
check_editor("drop.png")
key("Escape")
key("ctrl+v")
hit("Keep editing")
hit("Resume edit")
check_editor("drop.png")
key("Escape")
drag("file:///test/home/bad.png")
hit("Discard")
find("Couldn\u2019t open this photo. Try a valid JPEG, PNG or WebP.")
hit("Resume edit")
check_editor("drop.png")
key("alt+F4")
hit("Keep editing")
key("Escape")
key("ctrl+v")
find("Discard")
time.sleep(11)
hit("Discard")
find("Paste expired. Press Ctrl+V again.")
assert not Path("read").exists(), "Editor, cancelled or expired paste read image data"
hit("Remove a background")
key("ctrl+v")
hit("Discard")
check_editor("Pasted photo")
print("Home drop and paste passed")
key("alt+F4")
hit("Discard")
check_shutdown(app)
print("Private replacement and close guards passed")

app = launch()
hit("Save new photos")
sp.run(["setxkbmap", "-layout", "ru,us"], check=True)
time.sleep(.4)
# Xvfb keycode 55 is Cyrillic em in group zero and V in the Latin group.
keymap = Gdk.Keymap.get_for_display(Gdk.Display.get_default())
assert keymap.translate_keyboard_state(55, Gdk.ModifierType(0), 0)[1] == Gdk.KEY_Cyrillic_em
key("ctrl+55")
sp.run(["setxkbmap", "-layout", "us"], check=True)
check_editor("Pasted photo")
find("Saved to Library")
key("Escape")
find("Library (1)")
drag(png)
check_editor("drop.png")
find("Saved to Library")
key("Escape")
find("Library (2)")
print("One Library entry per native gesture")

for count, kind in enumerate(["jpeg", "webp"], 3):
    Path("format").write_text(kind)
    Path("read").unlink()
    xd("mousemove", 1410, 350, "click", 1)
    hit("Remove a background")
    key("ctrl+v")
    check_editor("Pasted photo")
    assert Path("read").exists()
    find("Saved to Library")
    key("Escape")
    find(f"Library ({count})")
    print(kind, "only clipboard passed")

Path("format").write_text("text")
xd("mousemove", 1410, 350, "click", 1)
hit("Remove a background")
key("ctrl+v")
find("No photo found")
hit("Library storage")
drag(png, allowed=False)
hit("Parent folder")
key("ctrl+v")
find("synthetic-folder")
key("Escape")
for uris, message in [
        ([png, png], "Choose one photo"),
        (["file:///test/home/large.png"], "Choose a photo up to 64 MiB"),
        (["file://remote/test/home/drop.png"], "Drop a JPEG"),
        (["file:///test/home/link.png"], "Drop a JPEG"),
        (["file:///test/home/pipe.png"], "Drop a JPEG"),
        (["file:///test/home"], "Drop a JPEG")]:
    drag(*uris)
    find(message)
print("Text paste, multi-file, size, remote URI, symlink, FIFO and directory checks passed")
hit("Select image")
time.sleep(1)
key("ctrl+l")
xd("type", "--delay", 35, "/test/home/drop.png")
key("Return")
time.sleep(1)
if "Select File" in xd("search", "--onlyvisible", "--name", ".*", "getwindowname", "%@"):
    key("Return")
check_editor("drop.png")
find("Saved to Library")
key("Escape")
find("Library (5)")
hit("Library (5)")
for count, control in [(6, "Search filenames"), (7, "Tags for drop.png")]:
    if count == 7:
        hit("Library (6)")
    hit(control)
    key("ctrl+v")
    field = find("synthetic-folder")
    assert field.get_state_set().contains(Atspi.StateType.FOCUSED)
    drag(png)
    check_editor("drop.png")
    find("Saved to Library")
    key("Escape")
    find(f"Library ({count})")
    print(control, "text paste and focused drop passed")
key("alt+F4")
check_shutdown(app)
print("Picker and retention passed")
