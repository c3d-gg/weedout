<p align="center">
  <img src="apps/desktop/src-tauri/icons/icon.png" width="76" height="76" alt="">
</p>

<h1 align="center">Weedout</h1>

<p align="center">
  Remove image backgrounds on your computer. Touch up the edges and export a transparent PNG.
</p>

<p align="center">
  <a href="https://github.com/c3d-gg/weedout/releases/latest"><strong>Download Weedout</strong></a> ·
  <a href="#your-first-cutout">Getting started</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

![Weedout in Compare view. The left side shows a red panda in a forest. On the right, the forest has been removed, leaving the panda against a transparency grid.](.github/readme/editor.webp)

Weedout is a free, open-source photo editor for Windows and Ubuntu.
Your photos stay on your device. Once you've downloaded a model, you can
remove backgrounds offline with just your CPU.

Thank you to Daniel Gatis and the rembg contributors for
[rembg](https://github.com/danielgatis/rembg), Weedout’s biggest inspiration.
It shaped how Weedout uses segmentation to separate the subject from the
background and edge refinement to preserve fine details like hair.

## Download

Choose the installer for your computer from
[GitHub Releases](https://github.com/c3d-gg/weedout/releases/latest)
when available. Download its matching `.sha256` file and
[verify it before opening](docs/installation.md).

| Platform | Recommended installer | Portable alternative |
| --- | --- | --- |
| Windows x64 | [Setup](docs/installation.md#windows-x64-setup) (`-windows-x64-setup.exe`) | `-windows-x64.zip` |
| Ubuntu 24.04 amd64 | [Debian package](docs/installation.md#ubuntu-2404-amd64-debian-package) (`-ubuntu-amd64.deb`) | `-ubuntu-amd64.tar.gz` |

Run Setup for your Windows account or install the local Debian package
with APT. Open Weedout from Start or Applications. For releases with
[portable downloads](docs/installation.md#portable-downloads) only,
extract the entire folder. All formats include the CPU runtime.
Download Lite separately in **Models** before going offline.

**Settings → Updates** offers the same format. Save and close Weedout
before installing a verified update yourself. See the
[installation guide](docs/installation.md) for prerequisites, signing,
removal and retained data.

We retired the v0.1.0 downloads because the packages lacked dependency notices
and source instructions. If you already have a copy, use the
[archive checksums](docs/release/audit.md#published-v010) to identify your build.
Get the missing notices and source instructions for
[Windows x64](corrections/v0.1.0/windows.md) or
[Ubuntu amd64](corrections/v0.1.0/ubuntu.md) without upgrading or downloading the app again.

## Your first cutout

1. **Get a model.** Open **Settings → Models** (Ctrl+M). Choose
   **BiRefNet General Lite** (about 224 MB). Review the source and
   [model terms](THIRD_PARTY.md#model-downloads), select **Download** and wait
   for verification. Choose **Use for new photos** if prompted.
2. **Open a photo.** Click **Select image**, drop a JPEG, PNG or WebP
   onto the window, or paste an image with Ctrl+V.
3. **Remove the background.** Choose **Remove background**. In **Compare**,
   drag the divider to see what changed.
4. **Touch up the edges.** Switch to **Cutout**. Use **Erase** to remove
   leftover background and **Restore** to bring back missing details.
   Undo a stroke with Ctrl+Z.
5. **Export.** Leave **Transparent** selected and click **Save PNG**
   (Ctrl+S). You can also choose a solid color or **Copy image** to
   paste the result into another app.

## Keep an editable copy

New photos are **private by default**. You can return Home and choose
**Resume edit** until you replace the photo or close Weedout.

Choose **Save to Library** to keep the original and your edits together
on this device. Reopen the project from **Library** even if you've removed
the model. To keep future imports automatically, turn on **Save imports
to Library** in Settings.

**Save PNG** exports a full-resolution image. Private edits stay in memory.
See [Library and recovery](apps/desktop/README.md#retention-and-recovery)
for storage locations and help with interrupted saves.

## Processing and privacy

- Switch to **Mask** to inspect fine details. Try different
  [preview backgrounds](apps/desktop/README.md#photo-inspection) to spot
  halos around hair or fur.
- On Windows, Automatic can
  use [existing verified NVIDIA libraries](crates/acceleration/README.md).
  Weedout v0.1.1 offers NVIDIA installation and repair and
  ViTMatte downloads and repair. Versions 0.1.2 through 0.1.4 disable these
  options pending review. See [setup by version](docs/installation.md)
  for BiRefNet license files and CPU use.
- Model downloads and update checks use the
  network. Processing runs locally. You can opt into startup update checks
  in **Settings → Updates**.

## Development

Follow the [development guide](docs/development.md) for prerequisites.
From a fresh clone, run these commands in order.

```sh
node scripts/source.mjs
pnpm install --frozen-lockfile
pnpm dev
```

You can run the app and [default checks](docs/testing.md) without a model
or GPU. See [Contributing](CONTRIBUTING.md) to report a bug, suggest a
feature or submit a fix. Report vulnerabilities through the
[security policy](SECURITY.md).

## License

Weedout is [MIT licensed](LICENSE). See [third-party notices](THIRD_PARTY.md)
for bundled components and [model terms](THIRD_PARTY.md#model-downloads).
