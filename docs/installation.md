# Install Weedout

Weedout runs from an installed or extracted folder. Each download includes the CPU
runtime. Download background removal models separately. See `THIRD_PARTY.md`
in the application folder for the notices shipped with your version.

- **v0.1.1** offers ViTMatte download and repair and, on
  supported Windows PCs, NVIDIA installation and repair. Those terms are
  under review. You can skip both and use Lite with Standard edges on CPU.
  Keep a copy of [ZhengPeng’s MIT notice](https://github.com/ZhengPeng7/BiRefNet/blob/main/LICENSE)
  with BiRefNet weights. This version does not save it automatically.
- **v0.1.2 through v0.1.4** disable those ViTMatte and NVIDIA downloads and
  repairs. Existing verified files still work. New and repaired BiRefNet
  downloads include a separate `.onnx.LICENSE.txt` file beside the weights.

Starting with **v0.1.3**, choose Setup or the Debian package for a Start
or Applications shortcut. To switch from a portable copy, save your work,
close Weedout and download the installer directly. Keep the portable folder
until you have reopened your saved projects in the installed copy.

## Windows x64 Setup

For releases offering Setup, download `Weedout-VERSION-windows-x64-setup.exe`
and its matching `.sha256` from [GitHub Releases](https://github.com/c3d-gg/weedout/releases/tag/v0.1.4).
Replace VERSION with the release number and run these commands in PowerShell
from the download folder. Stop if the hashes differ, ignoring letter case.

```powershell
Get-FileHash -Algorithm SHA256 Weedout-VERSION-windows-x64-setup.exe
Get-Content Weedout-VERSION-windows-x64-setup.exe.sha256
```

Save your work, close Weedout and open Setup as your normal Windows user.
Setup is unsigned. Windows may show an unknown publisher or SmartScreen
warning. Stop if the source or checksum is unexpected. If prompted, install the
[WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)
from Microsoft and choose **Retry**.

If the Visual C++ x64 runtime is missing or too old, Setup offers to download
and verify Microsoft's installer. Choose **OK** to install the runtime for all
users. Windows may ask for administrator approval. If a restart is required,
restart Windows and reopen Setup. Weedout itself stays in your account.

For Weedout 0.1.3, the portable ZIP, or a failed download, install the latest
[Microsoft Visual C++ v14 x64 Redistributable](https://aka.ms/vc14/vc_redist.x64.exe)
yourself, then retry. If Microsoft reports another version is installed,
compare the downloaded version with the minimum shown by Setup. An older
installer cannot upgrade a newer runtime. Leave the shared runtime installed.

Setup and removal require Windows PowerShell 5.1 to run a local, unsigned
script from temporary storage. They request RemoteSigned for that process
only. Enforced Group Policy still applies. If PowerShell cannot start or
policy blocks the ownership check, contact your administrator. Leave policy
settings in place. The portable ZIP needs no Setup script.

Open **Weedout** from Start. Find the app and notices in
`%LOCALAPPDATA%\Programs\Weedout\app`. To update or repair, close Weedout
and run the verified Setup again. Setup and removal check the existing files
and Start shortcut against the installation record. If ownership cannot be
confirmed, preserve any unrelated files and move conflicting replacements
aside before retrying. To remove it, close Weedout and choose
**Settings → Apps → Installed apps → Weedout → Uninstall**. Library projects,
preferences, models and exports remain available after reinstalling.

Setup and its uninstaller use [NSIS](https://nsis.sourceforge.io/) 3.13
(© 1999–2026 Contributors), including its temporary System plug-in and zlib
compression, under the [zlib/libpng license](https://nsis.sourceforge.io/License).

## Ubuntu 24.04 amd64 Debian package

For releases offering a Debian package, download `Weedout-VERSION-ubuntu-amd64.deb`
and its matching `.sha256` from [GitHub Releases](https://github.com/c3d-gg/weedout/releases/tag/v0.1.4).
Replace VERSION with the release number and run these commands from the
download folder. Check that the first command reports `OK`.
Save your work and close Weedout before installing or updating.

```sh
sha256sum -c Weedout-VERSION-ubuntu-amd64.deb.sha256
sudo apt install ./Weedout-VERSION-ubuntu-amd64.deb
```

This local package has no publisher signature or signed Weedout APT
repository. Verify the sidecar before giving APT permission to install it.
APT installs missing dependencies, including Zenity for Save PNG. If APT
cannot fetch them, restore access to the Ubuntu repositories, run
`sudo apt update` and retry the install command. Open **Weedout** from
Applications as your normal user. Find notices in `/usr/lib/weedout`.

## Portable downloads

Open [GitHub Releases](https://github.com/c3d-gg/weedout/releases/tag/v0.1.4).
Download the archive for your computer and its matching `.sha256` file
into the same directory.

| Platform | Archive suffix | Requirements |
| --- | --- | --- |
| Windows x64 | `-windows-x64.zip` | WebView2 and Microsoft Visual C++ x64 runtime |
| Ubuntu amd64 | `-ubuntu-amd64.tar.gz` | Graphical session, WebKitGTK 4.1, GTK 3, OpenSSL, `libdbus-1.so.3`, CA certificates and Zenity for Save PNG |

The retired v0.1.0 packages lacked dependency notices and source instructions.
Existing users can get corrections for [Windows](https://github.com/c3d-gg/weedout/blob/v0.1.4/corrections/v0.1.0/windows.md)
or [Ubuntu](https://github.com/c3d-gg/weedout/blob/v0.1.4/corrections/v0.1.0/ubuntu.md).

## Verify and launch

From the download directory, replace `VERSION` below with the version in
the filename, such as `0.1.4`. Stop if verification fails.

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
downloads are separate opt-ins. Weedout verifies downloads and leaves
installation to you.
Starting with v0.1.3, keep `PACKAGE_FORMAT` beside the executable. It identifies
which download to offer, even if installed and portable copies share
settings. If it is missing or incompatible, reinstall or extract the
complete package again. If the matching file is missing or verification
fails, keep the current copy and retry later.
If a file conflicts, inspect it before moving it aside.

For a Debian update, repeat the APT installation above with the new file.
To remove the installed app and launcher, save your work, close Weedout and
run `sudo apt remove weedout`. Your Library, preferences, models and exports
stay in your account.

For portable copies, extract each update into a fresh folder alongside
the previous version.
Check that your saved projects reopen before removing the old program
folder. Removing the program folder leaves Library projects, exports,
preferences and models stored outside it intact.

Save your work before closing. Tests under Ubuntu on WSL with X11 showed
intermittent WebKit crashes during shutdown, including with v0.1.0.
See the release notes for the limitations of your version.
