# Windows Setup rehearsal

On the Windows x64 builder, put the complete NSIS 3.13 distribution
(`makensis.exe`, includes, stubs and x86 Unicode plug-ins) and 7-Zip
(`7z.exe`, tested with 26.02 x64) on PATH. Pin and verify both tool
archives in CI. Run `node scripts/windows.test.mjs` from the repository
root with Windows PowerShell and an interactive desktop available. The test
runs a temporary NSIS fixture with the Setup dialogs and a dummy uninstaller.
It checks cancellation, prerequisite diagnostics, install, repair, conflict
and removal without registering anything. It separately compiles synthetic
files and reads the resulting PE metadata and archive without executing Setup. It
also exercises the ownership helper with temporary files and a private shortcut,
including missing or redirected staging paths, rollback on a locked shortcut
and retry.

The hosted ZIP and Setup restart checks try WebView2 debugging first.
If the first launch stays alive without a debugging endpoint, they use
Windows UI Automation and window messages scoped to that app. To exercise
this path locally, append `--uia` after the executable path in the
[restart command](README.md#required-acceptance-on-each-platform). Use a
disposable desktop. The native test opens a synthetic PNG in the file picker.
Keep the regular debugging run for JavaScript error reporting.

The [x64 redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
must cover the newest build tools used by the payload. Both pinned ONNX
Runtime DLLs report linker 14.44. Setup takes the highest v14 linker minor
from the executable and DLLs, with a floor of 44. Check the full build and
redistributable versions during rehearsal. The registry gate compares major
and minor only. Setup offers Microsoft's x64 14.52.37025 installer only when
the check fails. It downloads directly from Microsoft and verifies the pinned
SHA-256 before launch. No Microsoft installer is bundled. When raising the
linker ceiling in `scripts/windows.mjs`, verify the Microsoft signature and
version, refresh the URL and digest in `scripts/vcredist.ps1` and update
the Windows test fixture. The helper runs the installer with
`/install /passive /norestart`. Only the Microsoft installer may need elevation.

The [release build](README.md#build-and-rehearse-locally) produces Setup
after the ZIP smoke test. Retain the versioned `-windows-x64-setup.exe`
and its own `.sha256` alongside the ZIP and ZIP sidecar. Exclude debug
artifacts. Packaging extracts Setup with 7-Zip, compares every app file
with the reviewed payload and checks the extra file list. No installation,
signing or registration runs in this step.

The NSIS Unicode stub, generated uninstaller, temporary System.dll
(architecture and file access checks) and zlib compressor use the
zlib/libpng terms in NSIS 3.13 COPYING. Review that file and tool hashes
against the build inputs. Setup carries version resources, writes a
current-user shortcut and uninstall metadata, and installs
`Uninstall.exe` and `ownership.json` beside `app`. The project’s MIT-licensed
PowerShell helper runs from temporary storage. It checks the shortcut target
and recorded SHA-256 hashes before replacement or removal. The compiler and 7-Zip stay on the builder.

## Disposable desktop tests

Use fresh Windows x64 snapshots with guest-only storage, no shared
clipboard or clipboard history and no developer overrides. Record OS,
architecture, account type, revision, tool and runtime versions, hashes,
warnings and results. Verify [Setup](../installation.md#windows-x64-setup)
before each run. Use only the same candidate throughout.

1. With WebView2 absent from both machine and account, check for the
   Evergreen prompt. Cancel and confirm no files, Start shortcut or
   Installed apps entry appeared. Repeat without the x64 VC++ runtime
   and with an older x64 runtime (neither x86 alone nor 14.40 should pass).
   Cancel the offer and check that nothing downloaded. Accept it offline,
   restore connectivity and retry. Check the Microsoft publisher at the
   Windows approval prompt. Test denial and approval separately. Confirm
   Setup continues only after the required version is registered. If a
   reboot is requested, check that Setup stops without restarting Windows.
   With a sufficient runtime, verify offline installation with no offer.
   Repeat with prerequisites missing after installation, checking hashes
   and registrations stay unchanged on cancel. Use guest snapshots only.
2. Cancel the initial prompt, then install normally. Check for exactly
   one Weedout in Start and Installed apps, the correct version and
   a quoted uninstall path under the current user's
   `Software\Microsoft\Windows\CurrentVersion\Uninstall\gg.c3d.weedout`.
   Verify the shortcut targets `%LOCALAPPDATA%\Programs\Weedout\app\weedout.exe`.
   Extract the verified Setup with `7z x` to an empty folder. Compare all
   relative paths and SHA-256 hashes in its `$PLUGINSDIR/stage/app` with the installed
   `app`, including notices, CPU DLLs and the six bytes `setup\n`.
3. Launch from Start. Repeat from an unrelated working directory.
   Check private import by default, download and verify Lite, disconnect
   and restart. Follow the [desktop checks](README.md#required-acceptance-on-each-platform)
   with a synthetic photo. Check the Automatic CPU fallback reason without
   NVIDIA, CPU only, Erase, Undo, Restore, Save PNG and Save to Library.
   Restart offline, reopen and compare full-resolution exported pixels.
4. Leave an edit open. Run Setup again and try removal separately. Both
   must ask to close Weedout. Cancel each, check the edit and installed
   hashes remain intact. Repeat Setup, save, close and retry. Check for
   one launch entry and one installed version. Add unrelated sentinels
   beside and inside the app folder. Remove via Installed apps, check
   that owned files and registrations disappear and sentinels remain.
   Reinstall offline and confirm the Library, preferences, verified Lite,
   exports and sentinels survived. Repeat on the exact workflow outputs.
5. Enforce an unsigned-script restriction in a guest snapshot. Check that
   Setup and removal report a PowerShell policy issue without changing files
   or registration. Restore the snapshot. Deny deletion of the uninstall
   key and try removal. Verify the ownership record and uninstaller remain,
   restore permissions and retry removal from Installed apps. In a fresh
   snapshot deny writes to the uninstall key during registration. Restore
   permissions at the registration prompt, choose Retry and check all
   Installed apps values and the single Start shortcut.
