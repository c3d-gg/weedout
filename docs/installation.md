# Install Weedout

Weedout runs from an extracted folder. Each download includes the CPU
runtime. Download background removal models separately. See `THIRD_PARTY.md`
in the archive for the notices shipped with your version.

- **Latest release (v0.1.1)** offers ViTMatte download and repair and, on
  supported Windows PCs, NVIDIA installation and repair. Those terms are
  under review. You can skip both and use Lite with Standard edges on CPU.
  Keep a copy of [ZhengPeng’s MIT notice](https://github.com/ZhengPeng7/BiRefNet/blob/main/LICENSE)
  with BiRefNet weights. This version does not save it automatically.
- **Candidate (v0.1.2)** disables those ViTMatte and NVIDIA downloads and
  repairs. Existing verified files still work. New and repaired BiRefNet
  downloads include a separate `.onnx.LICENSE.txt` file beside the weights.

## Choose a download

Open [GitHub Releases](https://github.com/c3d-gg/weedout/releases/latest).
Download the archive for your computer and its matching `.sha256` file
into the same directory.

| Platform | Archive suffix | Requirements |
| --- | --- | --- |
| Windows x64 | `-windows-x64.zip` | WebView2 and Microsoft Visual C++ x64 runtime |
| Ubuntu amd64 | `-ubuntu-amd64.tar.gz` | Graphical session, WebKitGTK 4.1, GTK 3, OpenSSL, `libdbus-1.so.3`, CA certificates and Zenity for Save PNG |

The retired v0.1.0 packages lacked dependency notices and source instructions.
Existing users can get corrections for [Windows](https://github.com/c3d-gg/weedout/blob/main/corrections/v0.1.0/windows.md)
or [Ubuntu](https://github.com/c3d-gg/weedout/blob/main/corrections/v0.1.0/ubuntu.md).

## Verify and launch

From the download directory, replace `VERSION` below with the version in
the filename, such as `0.1.1`. Stop if verification fails.

**Windows** — Run these commands in PowerShell. Compare the hash in
the first result with the first field in the second, ignoring letter case.

```powershell
Get-FileHash -Algorithm SHA256 Weedout-VERSION-windows-x64.zip
Get-Content Weedout-VERSION-windows-x64.zip.sha256
```

Choose **Extract All** in File Explorer. Open the extracted folder and
run `weedout.exe`. Keep the DLLs beside it.

**Ubuntu** — Check that the first command reports `OK` before extracting
into a fresh writable directory.

```sh
sha256sum -c Weedout-VERSION-ubuntu-amd64.tar.gz.sha256
tar -xzf Weedout-VERSION-ubuntu-amd64.tar.gz
cd Weedout-VERSION-ubuntu-amd64
./weedout
```

## First cutout

1. Press **Ctrl+M** to open Models and review Lite’s source and terms
   in `THIRD_PARTY.md`. Download Lite and wait for verification before
   going offline. The CPU works without NVIDIA software.
2. Choose whether to save new photos and edits to the Library **before**
   importing. Private edits stay in memory until replaced or closed.
3. Select, drop or paste a JPEG, PNG or WebP. Choose **Remove background**,
   then **Save PNG** to keep a copy. Check the destination before
   replacing an existing file.

On Ubuntu, drop one local file or paste image data with Ctrl+V. Copying a
filename or URL does not copy the image. Use **Select image** for symbolic
links. The input limits are 64 MiB encoded and 256 MiB decoded. Paste copied
results before exiting because the desktop may clear them on exit.

## Update or remove

Use **Settings → Updates** to check on demand. Startup checks and automatic
downloads are separate opt-ins. A verified download still needs manual
extraction. If a file conflicts, inspect it before moving it aside.

Extract each update into a fresh folder alongside the previous version.
Check that your saved projects reopen before removing the old program
folder. Removing the program folder leaves Library projects, exports,
preferences and models stored outside it intact.

Save your work before closing. Tests under Ubuntu on WSL with X11 showed
intermittent WebKit crashes during shutdown, including with v0.1.0.
See the release notes for the limitations of your version.
