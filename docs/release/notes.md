# Weedout 0.1.4

## What changed

Windows Setup now offers to install the Microsoft Visual C++ x64 runtime
when it is missing or too old. Setup downloads the installer from Microsoft,
checks its SHA-256 and confirms the installed version before continuing.
If you already have a compatible runtime, Setup skips the download.

## Installation

Choose **Windows x64 Setup** (`-windows-x64-setup.exe`) or the
**Ubuntu 24.04 amd64 Debian package** (`-ubuntu-amd64.deb`). Download
the matching `.sha256` file and follow the
[checksum and installation instructions](https://github.com/c3d-gg/weedout/blob/v0.1.4/docs/installation.md).
Both installers are unsigned. Windows may warn about an unknown publisher.

- Run Setup for your account and open Weedout from Start. The runtime
  download requires internet access and may prompt for administrator approval.
  If asked to restart, restart Windows and run Setup again. Install WebView2
  Evergreen separately if prompted.
- Use `sudo apt install ./Weedout-0.1.4-ubuntu-amd64.deb`. APT resolves
  dependencies including Zenity. Launch from Applications.
- For a portable copy, extract the entire Windows ZIP or Ubuntu tar.gz
  into a new folder and run `weedout.exe` or `./weedout`. Ubuntu needs a
  graphical session, GTK 3, WebKitGTK 4.1, OpenSSL, D-Bus, CA certificates
  and Zenity. The Windows ZIP
  requires WebView2 and the [latest Visual C++ x64 runtime](https://aka.ms/vc14/vc_redist.x64.exe)
  installed separately.

Download Lite separately in Models. All formats include the CPU runtime.
Settings → Updates offers your format. Startup checks and downloads are
separate opt-ins. Save and close Weedout before running a verified installer
or extracting a new portable folder. Remove via Windows Installed apps,
`sudo apt remove weedout` or deletion of the portable folder. Projects,
preferences, models and exports outside the program folder remain.

## Models and credits

Thank you to Daniel Gatis and the [rembg](https://github.com/danielgatis/rembg)
contributors for inspiring Weedout’s segmentation and edge refinement.
All four packages include the rembg MIT notice and WebView2 SDK texts.

- Review the [model sources and terms](https://github.com/c3d-gg/weedout/blob/v0.1.4/THIRD_PARTY.md#model-downloads)
  before downloading BiRefNet Lite, General or Portrait. The download
  includes the author’s MIT notice. Training data questions remain open.
- Fine detail still works with a verified local ViTMatte model. Downloads
  and repairs are disabled pending review of the conversion.
- On Windows, Automatic can still use verified local NVIDIA libraries.
  Installation and repair are disabled pending license review. Automatic
  reports why it falls back to CPU. CPU only skips NVIDIA setup.

We retired v0.1.0 downloads. Earlier recipients can get missing notices
and source instructions for [Windows](https://github.com/c3d-gg/weedout/blob/v0.1.4/corrections/v0.1.0/windows.md)
or [Ubuntu](https://github.com/c3d-gg/weedout/blob/v0.1.4/corrections/v0.1.0/ubuntu.md).

## Eigen source

The v0.1.2 release hosts the [Eigen source ZIP](https://github.com/c3d-gg/weedout/releases/download/v0.1.2/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip)
for this version too. You do not need it to run Weedout. See the
[revision, checksum and patch instructions](https://github.com/c3d-gg/weedout/blob/v0.1.4/THIRD_PARTY.md#eigen-source-for-onnx-runtime-1260).
All recorded Windows CPU Eigen headers matched. The Linux build recipe
points to the same source, pending upstream confirmation.

## Tested behavior

The release workflow checks installed and portable copies with isolated
storage. It removes and reinstalls the same build and checks that saved
work survives. This does not establish upgrade behavior across versions.
It uses a separate probe with copies of the packaged CPU libraries to run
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
- Online setup, operating system warnings and live HTTPS update checks
  still need verification on the final downloads.

See the [release audit](https://github.com/c3d-gg/weedout/blob/v0.1.4/docs/release/audit.md)
for the tested builds, remaining distribution reviews and evidence limits.
