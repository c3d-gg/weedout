# Portable CPU packages

Extract the complete Weedout folder to a fresh writable location. Launch
`weedout.exe` on Windows x64 or `./weedout` on Ubuntu amd64. Keep the CPU
libraries beside the executable. The Windows ZIP requires WebView2 and the
Microsoft Visual C++ x64 runtime. The Ubuntu tarball needs a graphical
session, WebKitGTK 4.1, GTK 3, OpenSSL, `libdbus-1.so.3`, CA certificates
and Zenity for Save PNG. Confirm before replacing an existing PNG. On Linux,
paste the copied PNG before exiting Weedout because the desktop may clear
it on exit.

On Ubuntu, drop one local JPEG, PNG or WebP file onto Home, or press
Ctrl+V with image data on the clipboard. Copying a filename or URL
does not copy the image. Use Select image for symbolic links. The input
limit is 64 MiB encoded and 256 MiB decoded.

Removing this folder uninstalls the portable application. It leaves exported
photos, Library projects, models and preferences stored outside it intact. Download releases from https://github.com/c3d-gg/weedout/releases/latest.

## Build and rehearse locally

Use an empty checkout or a reviewed source export on a disposable x64
machine. Run these commands at its root. No Git history, credentials,
GPU, system ONNX installation or personal files are needed.

- Both platforms use Node 24.19.0, pnpm 11.20.0, Rust 1.100.1, curl and tar.
  Windows needs the MSVC toolchain, Windows SDK, built-in bsdtar, Windows
  PowerShell and an interactive desktop. Use the Windows build prerequisites
  in CONTRIBUTING.md.
- On Ubuntu 24.04 amd64 use the GNU Rust toolchain and provision
  `build-essential pkg-config curl unzip libwebkit2gtk-4.1-dev libssl-dev
  libxdo-dev libayatana-appindicator3-dev librsvg2-dev zenity python3-gi
  gir1.2-atspi-2.0 at-spi2-core xvfb xauth dbus-x11`. Python and AT-SPI
  inspect the rendered window during testing only.

```sh
node scripts/source.mjs
pnpm install --frozen-lockfile
pnpm -r build
node scripts/package.test.mjs
node scripts/runtime.test.mjs
node scripts/package.mjs --fetch-model
```

The runtime test downloads both Microsoft CPU archives from the ONNX
Runtime v1.26.0 GitHub release. The packager needs only its own platform's
archive and verifies SHA-256 before extracting the two libraries, MIT
license and ThirdPartyNotices.txt. The explicit model flag downloads
224,005,088 bytes from the rembg v0.0.0 BiRefNet General Lite release
into `target/package/lite.onnx`. The packager keeps ZhengPeng’s MIT notice beside
that file and verifies SHA-256 before use. Review the [model catalog](THIRD_PARTY.md#model-downloads)
for the author export, weight terms and separate training data questions.

To repeat offline with the dependencies and downloads cached, disconnect
the test machine, set `CARGO_NET_OFFLINE=true` and run
`node scripts/package.mjs` without the download flag. Add `--debug`
for a quicker rehearsal. The default builds the locked release profile.
The Portable releases workflow tests both packages before publication. Tool versions and input hashes are pinned.
OS packages and archive timestamps can change between runs.

Keep only a passing `target/package/Weedout-*.zip` or
`Weedout-*.tar.gz` and its matching `.sha256`. Never distribute the cache
directory. Verify the checksum with Get-FileHash or sha256sum. The script
extracts into a new folder, compares every installed file to staging,
launches Home with isolated storage, then runs a separate Rust integration
test beside those same libraries. It verifies the CPU fallback reason,
processes generated pixels, restores and erases, writes a full-size PNG,
reopens from the Library and checks identical pixels. The test executable,
model and NVIDIA downloads stay outside the archive. Uninstall removes
only the new program directory and checks a neighboring sentinel file.

## Required acceptance on each platform

Repeat on the exact candidate revision and on the final workflow outputs. Use clean disposable VMs with synthetic test
data. Keep clipboard history and host folder sharing disabled.

On Windows, run the isolated restart journey against the extracted ZIP
before testing defaults inside a disposable VM. From the source checkout, run
`pnpm --filter @weedout/desktop exec node tests/window.mjs "C:\path\to\weedout.exe"`
with the absolute installed path. Repeat with mixed display scales and
check physical header dragging and edge resizing on Home and in the editor.
On Ubuntu, verify the desktop still provides the only window controls.

1. Record OS, tools, commit or source inventory, package SHA-256 and
   prerequisite versions. Set up dummy unrelated files and a simulated
   older installation. Record hashes and monitor file access for both.
2. Install the archive, launch with no overrides and confirm the Library
   is empty. In Models, check source and size, download Lite and wait for
   SHA-256 verification. Disconnect networking and restart.
3. Enable Library saving, import a generated test PNG and remove the
   background on Automatic without NVIDIA installed. Check the visible CPU
   fallback reason and repeat on CPU only. Zoom, erase, undo and restore.
4. Save to a new PNG using the native dialog. Verify source dimensions
   and transparency, wait for saved status, exit and reopen offline.
   Compare the reopened export pixel for pixel. Uninstall. Verify that
   exports and saved projects remain, and that unrelated and simulated
   old files had no access or changes.
5. Record failures and skips. Review the final dependency licenses,
   notices and source obligations separately for each binary. Include
   the project MIT license, shadcn-svelte, PyMatting, both ONNX notices
   and `DEPENDENCIES.txt`. Run `node scripts/notices.test.mjs <extracted-folder>`
   to repeat the attribution check against the extracted archive.
   The source attribution index alone cannot clear binary distribution.

## Verification and upgrades

Compare the complete archive SHA-256 with its release sidecar before
extraction. Use `Get-FileHash -Algorithm SHA256 <archive>` on Windows or
`sha256sum -c <archive>.sha256` on Ubuntu from the download directory.
Stop on a mismatch. Extract alongside the old installation and verify
saved work before removing the old program folder. Settings → Updates
checks on demand. Startup checks and automatic downloads are separate
opt-ins. A verified download still needs manual extraction. Move a
conflicting download aside yourself if appropriate.

The retired v0.1.0 packages predate DEPENDENCIES.txt. The current build
includes it. See AUDIT.md in the matching source for coverage. Windows
developer-host and Ubuntu 26.04 WSL X11 journeys do not certify clean
systems, mixed DPI or Wayland. Intermittent Linux WebKit shutdown crashes
occurred after successful exports, including with v0.1.0. Check child
exits as well as Weedout.
