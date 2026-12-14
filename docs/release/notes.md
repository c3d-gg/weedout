# Weedout 0.1.2

## What changed

Thank you to Daniel Gatis and the [rembg](https://github.com/danielgatis/rembg)
contributors for inspiring Weedout’s segmentation and edge refinement.
Both packages include the rembg MIT notice and WebView2 SDK texts.

- Review the [model sources and terms](https://github.com/c3d-gg/weedout/blob/v0.1.2/THIRD_PARTY.md#model-downloads)
  before downloading BiRefNet Lite, General or Portrait. The download
  includes the author’s MIT notice. Training data questions remain open.
- Fine detail still works with a verified local ViTMatte model. Downloads
  and repairs are disabled pending review of the conversion.
- On Windows, Automatic can still use verified local NVIDIA libraries.
  Installation and repair are disabled pending license review. Automatic
  reports why it falls back to CPU. CPU only skips NVIDIA setup.

We retired v0.1.0 downloads. Earlier recipients can get missing notices
and source instructions for [Windows](https://github.com/c3d-gg/weedout/blob/v0.1.2/corrections/v0.1.0/windows.md)
or [Ubuntu](https://github.com/c3d-gg/weedout/blob/v0.1.2/corrections/v0.1.0/ubuntu.md).

## Eigen source

The separate [Eigen source ZIP](https://github.com/c3d-gg/weedout/releases/download/v0.1.2/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip)
is for source access only. You do not need it to run Weedout. See the
[revision, checksum and patch instructions](https://github.com/c3d-gg/weedout/blob/v0.1.2/THIRD_PARTY.md#eigen-source-for-onnx-runtime-1260).
All recorded Windows CPU Eigen headers matched. The Linux build recipe
points to the same source, pending upstream confirmation.

## Installation

Download the Windows x64 ZIP or Ubuntu amd64 tarball and its matching
`.sha256` file. Verify the checksum and extract the entire folder into a
fresh writable location. Keep the CPU libraries beside the executable.
Download a segmentation model separately in Settings → Models.

- Windows requires WebView2 and the Microsoft Visual C++ x64 runtime.
  Launch `weedout.exe`.
- Ubuntu requires a graphical session, WebKitGTK 4.1, GTK 3, OpenSSL,
  `libdbus-1.so.3`, CA certificates and Zenity for Save PNG. Launch
  `./weedout`.

See the [installation requirements](https://github.com/c3d-gg/weedout/blob/v0.1.2/docs/installation.md).
Removing the portable folder leaves your Library, preferences, models
and exports in place.

Settings → Updates checks and downloads are opt-in. Verify the downloaded
archive and extract it yourself.

## Tested behavior

The portable smoke test launches the extracted app with isolated storage.
It uses a separate test program beside the packaged CPU libraries to run
BiRefNet General Lite on synthetic pixels, check Automatic fallback, edit
the mask, export a PNG and reopen the saved project. It skips the online
model picker and physical desktop interactions.

## Known limitations

- Earlier Linux builds showed file picker warnings and intermittent crashes on shutdown,
  even when exports matched. Save your work before closing.
- Clean installs, Ubuntu 24.04 and Wayland, physical input, mixed-DPI
  displays and hardware coverage remain incomplete.
- An earlier Windows build failed the idle memory target. In an unpaired comparison,
  median summed RSS increased by 301.9 MiB against a target of less
  than 200 MiB. No exception applies to this release.
- Matched startup comparisons, cold launch and physical 60 Hz interaction
  remain unresolved. Some inference and export measurements missed their
  targets. Linux performance remains unmeasured.
- Full online setup and updates from the previous executable over HTTPS
  still need verification.

See the [release audit](https://github.com/c3d-gg/weedout/blob/v0.1.2/docs/release/audit.md)
for the tested builds, remaining distribution reviews and evidence limits.
