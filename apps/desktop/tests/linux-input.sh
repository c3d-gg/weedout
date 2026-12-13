#!/usr/bin/env bash
# Run only the trusted extracted portable build, on a fresh private display.
set -euo pipefail
test -x "$1/weedout"
args=()
if [[ -n ${2:-} ]]; then
  for dir in bin include lib/x86_64-linux-gnu lib/python3 share; do
    args+=(--overlay-src /usr/$dir --overlay-src "$2/usr/$dir" --ro-overlay /usr/$dir)
  done
fi
exec env -i OUTNET="$(readlink /proc/self/ns/net)" PATH=/usr/bin:/bin LANG=C.UTF-8 \
  HOME=/test/home XDG_RUNTIME_DIR=/run/private GSETTINGS_BACKEND=memory \
  GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 \
  bwrap --unshare-all --die-with-parent --ro-bind /usr /usr --symlink usr/bin /bin \
  --symlink usr/lib /lib --symlink usr/lib64 /lib64 --ro-bind /etc /etc --ro-bind /sys /sys \
  --dev /dev --proc /proc --tmpfs /tmp --tmpfs /run --dir /var/cache "${args[@]}" \
  --tmpfs /test --dir /test/home --ro-bind "$1" /test/app \
  --ro-bind "${3:-/usr}" /test/wm --ro-bind "$(dirname "$0")/linux-input.py" /test/input.py \
  --chdir /test bash -eu -c '
    mkdir -m700 "$XDG_RUNTIME_DIR"
    test "$(readlink /proc/self/ns/net)" != "$OUTNET"
    test ! -e /mnt/wslg && test ! -e /tmp/.X11-unix || exit 1
    exec xvfb-run -n 157 -s "-screen 0 1600x1000x24 -nolisten tcp" dbus-run-session -- python3 -u input.py
  '
