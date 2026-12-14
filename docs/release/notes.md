# Weedout 0.1.1

## Installation

Download the Windows x64 ZIP or Ubuntu amd64 tarball and its matching
`.sha256` file. Verify the checksum and extract the entire folder into a
fresh writable location. Keep the CPU libraries beside the executable.
Download models separately in Settings. NVIDIA components are optional
and installed separately.

- Windows requires WebView2 and the Microsoft Visual C++ x64 runtime.
  Launch `weedout.exe`.
- Ubuntu requires a graphical session, WebKitGTK 4.1, GTK 3, OpenSSL,
  `libdbus-1.so.3`, CA certificates and Zenity for Save PNG. Launch
  `./weedout`.

See the [installation requirements](https://github.com/c3d-gg/weedout/blob/v0.1.1/docs/installation.md).
Removing the portable folder leaves your Library, preferences, models
and exports in place.

## Tested behavior

The local 0.1.1 rehearsal used packages with dependency notices and source
links. Release CI rebuilds and tests the archives, so their checksums may
differ from the local builds. On Windows and Ubuntu 26.04 under WSL2 with
X11, local tests used a cached Lite model and synthetic images. CPU
processing, mask edits, PNG export and reopening saved projects passed.
Removal preserved the checked files, including the earlier installation.

Settings → Updates checks and downloads are opt-in. Open the verified
archive in Downloads and extract it yourself. Tests with the 0.1.0 updater
source accepted matching archives, rejected damaged downloads and left
conflicting files untouched. A simulated download let private editing
continue through success and failure.

## Known limitations

- Linux showed file picker warnings and intermittent crashes on shutdown,
  even when exports matched. Save your work before closing.
- Clean installs, Ubuntu 24.04 and Wayland, physical input, mixed-DPI
  displays and hardware coverage remain incomplete.
- Windows failed the idle memory target. In an unpaired comparison,
  median summed RSS increased by 301.9 MiB against a target of less
  than 200 MiB. No exception applies to this release.
- Matched startup comparisons, cold launch and physical 60 Hz interaction
  remain unresolved. Some inference and export measurements missed their
  targets. Linux performance remains unmeasured.
- The local rehearsal did not exercise the published executable over
  HTTPS or repeat online model acquisition.

See the [candidate audit](https://github.com/c3d-gg/weedout/blob/v0.1.1/docs/release/audit.md)
for the tested builds, remaining distribution reviews and evidence limits.
