# Desktop releases

Publication approved for v0.1.3

On 14 December 2026 the maintainer authorized merging to main and releasing
v0.1.3 once all CI passes and the pull request is ready. The final main
commit still requires review and an exact `REVIEWED_RELEASE_SHA` match.

For v0.1.3 we downloaded the [preserved Eigen ZIP](https://github.com/c3d-gg/weedout/releases/download/v0.1.2/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip)
from v0.1.2 and verified SHA-256
`6a60d76351f97132669daeeb721d6bf14b008101883ad2d687a3201c5c461eb0`.
Keep this source available at its existing URL. The eight new release
files consist of four packages and their checksums.

Start with a rehearsal. Review the [distribution audit](audit.md),
[open checks](verification.md) and [release notes](notes.md) before
following the [publication procedure](#publication-procedure). Approval
for a version still requires a separately reviewed commit SHA.

## Build and rehearse locally

Use a fresh checkout or a reviewed source export on a disposable x64
machine. Run these commands at its root. No Git history, credentials,
GPU, system ONNX installation or personal files are needed.

- Both platforms use Node 26.15.0, pnpm 12.29.0, Rust 1.100.1, curl and tar.
  Windows needs the MSVC toolchain, Windows SDK, built-in bsdtar, Windows
  PowerShell and an interactive desktop. Use the Windows build prerequisites
  in [development](../development.md) and [Windows packaging tools](windows.md)
  including NSIS 3.13 and 7-Zip 26.02 x64 on PATH.
- On Ubuntu 24.04 amd64 use the GNU Rust toolchain and provision
  `build-essential pkg-config curl unzip libwebkit2gtk-4.1-dev libssl-dev
  libxdo-dev libayatana-appindicator3-dev librsvg2-dev zenity python3-gi
  gir1.2-atspi-2.0 at-spi2-core xvfb xauth xdotool dbus-x11 dpkg desktop-file-utils`. Python and AT-SPI
  inspect the rendered window during testing only.

```sh
node scripts/source.mjs
node scripts/notices.test.mjs --inputs
pnpm install --frozen-lockfile
pnpm -r build
node scripts/package.test.mjs
node scripts/release.test.mjs
# Windows: node scripts/windows.test.mjs
# Ubuntu: node scripts/debian.test.mjs
node scripts/runtime.test.mjs
node scripts/package.mjs --fetch-model
```

The runtime test downloads both Microsoft CPU archives from the ONNX
Runtime v1.26.0 GitHub release. The packager needs only its own platform's
archive and verifies SHA-256 before extracting the two libraries, MIT
license and ThirdPartyNotices.txt. The explicit model flag downloads
224,005,088 bytes from the rembg v0.0.0 BiRefNet General Lite release
into `target/package/lite.onnx`. The packager keeps ZhengPeng’s MIT notice
beside that file and verifies SHA-256 before use. Review the
[model catalog](../../THIRD_PARTY.md#model-downloads) for the author export,
weight terms and separate training data questions.

To repeat offline with the dependencies and downloads cached, disconnect
the test machine, set `CARGO_NET_OFFLINE=true` and run
`node scripts/package.mjs` without the download flag. Add `--debug`
for a quicker rehearsal. The default builds the locked release profile.
The [Desktop releases workflow](../../.github/workflows/package.yml) pins
the NSIS ZIP from Tauri's binary mirror and the upstream 7-Zip x64
installer by SHA-256. It extracts the tools on the disposable builder.
OS packages and timestamps can change between runs.

### Rehearse without publishing

Run **Desktop releases** on the candidate branch with **Publish** unchecked.
For the CLI, substitute a branch already available on GitHub.

```sh
gh workflow run package.yml --ref BRANCH -f publish=false
```

Confirm the run's head SHA before using its results. Only the hosted
workflow uses `--rehearse-install`. It changes real OS registrations.
Never run that command on a personal computer. Each job builds once,
verifies notices and source references, and compares every application
file and format marker to the common payload. Both formats include the
[installation guide](../installation.md) as `PACKAGING.md`. Keep caches,
test probes and Lite outside the candidate directory.

The Windows job cancels Setup once, then checks Setup, the Start shortcut,
Installed apps metadata and the registered uninstaller. Ubuntu uses APT
and verifies dpkg status, the launcher and icon. Both launch the installed
app through its registered shortcut or desktop entry and run the portable
executable directly. In a separate isolated profile for each format, the
app shows a saved synthetic project and changes the Library preference.
The installer jobs remove and reinstall the same bytes, checking the
Library, model, license, PNG and an unrelated file across both operations.
The app then checks the preference and reopens the cutout. On Linux the
test opens and cancels the native Save PNG dialog and checks the host and
observed WebKit exit codes. Both jobs repeat the restart for portable copies.
A separate Rust probe beside copies of the verified libraries uses the
same Library and verified Lite file as the app. It exercises private import,
Automatic fallback, CPU mode, erase, undo, restore, Library save and
pixel-identical PNG reopen without fetching weights again.

Download both three-day workflow artifacts (`candidate-Windows` and
`candidate-Linux`) into one empty directory. Run
`node scripts/release.mjs DIRECTORY` from the same checkout. Compare all
eight hashes with the job summaries. The rehearsal job does this on the
downloaded outputs and runs the [update rehearsal](#update-rehearsal).
Save the summaries, tool logs, revision and manual observations with
the audit. Hosted runners stay connected. They cannot establish physical
menu behavior, OS warnings, completing native saves, disconnected operation or
missing-prerequisite recovery. Complete the guest checks below.

On Ubuntu run `node scripts/debian.test.mjs` to check a synthetic package
with dpkg-deb and desktop-file-validate. The Linux packager also extracts
the final `.deb` and verifies `/usr/lib/weedout` against the same reviewed
payload as the tarball. The only additions are the Debian control record,
the desktop entry and the existing 512 px leaf icon. These are project
materials covered by the Weedout MIT license. No maintainer scripts,
packaging tools or third-party helpers ship with the app.

On a disposable Ubuntu 24.04 desktop, follow the [APT instructions](../installation.md).
Start with Zenity absent and repositories unavailable, check that APT reports
the missing dependency, then restore repository access and retry. Compare
`dpkg-deb -c` with installed paths and check that one Weedout launcher opens
the app as a normal user. After the editing checks, remove `weedout` and
reinstall the same file. Verify one registration, preserved Library projects,
preferences, verified models and exports, and untouched unrelated files.

## Required acceptance on each platform

Repeat on the exact candidate revision and on the final workflow outputs.
Use clean disposable VMs with synthetic test data. Keep clipboard history
and host folder sharing disabled.

Follow the [Windows checklist](windows.md). Run the isolated restart
journey against Setup and the extracted ZIP
before testing defaults inside a disposable VM. From the source checkout, run
`pnpm --filter @weedout/desktop exec node tests/window.mjs "C:\path\to\weedout.exe"`
with the absolute installed path. Repeat with mixed display scales and
check physical header dragging and edge resizing on Home and in the editor.
On Ubuntu, verify the desktop provides the only window controls. Check
Weedout and WebKit child exit status separately after opening a saved
cutout and closing. A successful export can precede a shutdown crash.

1. Record OS, tools, commit or source inventory, package SHA-256 and
   prerequisite versions. Set up unrelated sentinel files.
   Record hashes and monitor access. Use only this candidate.
2. Install or extract each format, launch with no overrides and confirm the Library
   is empty. In Models, check source and size, download Lite and wait for
   SHA-256 verification. Disconnect networking and restart.
3. Import a generated test PNG privately and remove the
   background on Automatic without NVIDIA installed. Check the visible CPU
   fallback reason and repeat on CPU only. Zoom, erase, undo and restore.
4. Save to a new PNG using the native dialog. Verify source dimensions
   and transparency, choose Save to Library, wait for saved status, exit and reopen offline.
   Compare the reopened export pixel for pixel. Uninstall. Verify that
   exports and saved projects remain, and that unrelated files remain untouched.
   Reinstall the same package and check the launcher, model and saved work.
5. Record failures and skips. Review the final dependency licenses,
   notices and source obligations separately for each binary. Include
   the project MIT license, rembg, shadcn-svelte, PyMatting, both ONNX notices
   and `DEPENDENCIES.txt`. Run `node scripts/notices.test.mjs <app-folder> --format FORMAT`
   from the matching checkout to repeat the attribution check against
   the extracted application directory. Use `setup` for the Setup `app` folder,
   `deb` for Debian's `usr/lib/weedout`, or `zip` or `tar.gz` for portable copies.
   Append `--fixtures` to also test damaged copies.
   The source attribution index alone cannot clear binary distribution.

## Reviewing a notice failure

Contributor CI checks both lockfiles, the CUDA manifest and the reviewed
source, SDK, model and acceleration sections of `THIRD_PARTY.md` offline. Both platform jobs check the
extracted files and exercise omissions, stale links, changed versions,
weights and NVIDIA libraries on a temporary copy before upload.
Publication depends on both jobs passing.

Compare a changed report with the [distribution audit](audit.md) on
its native target. After removal of ZIP extraction the Windows and Ubuntu
reports dropped only `zip` and `zlib-rs`, leaving 259 and 287 Rust entries.
Check the dependency graph, complete upstream texts, source downloads,
checksums and patches before revising the [reviewed hashes](../../scripts/notices.test.mjs).
The checks normalize CRLF to LF and ignore the desktop version line in
`Cargo.lock`. Review even prose changes within pinned sections. Record
live source verification and licensing decisions separately in the audit.

## Update rehearsal

Run `cargo test --locked -p weedout --test updates` for four-format synthetic
metadata, interrupted transfers, digest failures and file conflicts. For a
candidate rehearsal, independently compare lengths and hashes with the build
record. Set `WEEDOUT_PACKAGES` to the absolute directory containing all four
current packages and their SHA-256 sidecars. From the candidate checkout run

```sh
cargo test --release --offline --locked -p weedout --test updates candidate_packages -- --ignored
```

The test uses a synthetic newer tag and asset names with the current files’
lengths and sidecar digests. It streams the unchanged candidate bytes into
temporary Downloads without executing them.
Production reads GitHub asset digests. Run the [desktop tests](../../apps/desktop/tests/updates.mjs)
separately for opt-in, offline and private editing behavior with a simulated
Tauri bridge. Neither test exercises the shipped executable over HTTPS.
Use a disconnected disposable guest with guest-only fixture trust and
private Downloads for that check. Serve latest-release metadata and exact
asset paths, repeat with damaged bytes and existing files, check request
counts and private edits through completion, then destroy the guest.
Never redirect host traffic or use personal data.

## Publication procedure

Review paths, lockfiles, fixtures, binaries and notices. Run the
[inventory and contributor checks](../../CONTRIBUTING.md) before [packaging](#build-and-rehearse-locally).
Confirm the desktop Cargo version and lockfile agree. Use **Desktop releases**
with **Publish** unchecked for a rehearsal. Ordinary main pushes run CI.
Record revision, OS, prerequisites, hashes, coverage and limitations.
Review [release notes](notes.md) against the exact candidate,
including versioned links, prerequisites, tested behavior and unresolved
limitations. Obtain explicit maintainer authorization before tagging or
publication. Only then replace the approval status above with the single line
`Publication approved for vX.Y.Z` using the reviewed version and record
the authorization. A maintainer must verify the final commit including
that line and set the repository variable `REVIEWED_RELEASE_SHA` to its
full commit SHA. Both publication paths require an exact match. A later
commit needs fresh review even if the version is unchanged. Clear the
variable after publication or withdrawal and reset the line to pending
when preparing the next candidate. Rehearsals need neither approval.

On approval use the reviewed main revision with **Publish** selected or
push its matching stable vX.Y.Z tag. The publish job requires the
successful rehearsal and rechecks its full SHA-256 manifest before
uploading just the eight files. Never upload caches, profiles, models or
NVIDIA files.

### After authorized publication

From the reviewed checkout on Ubuntu, set `tag` to the published stable
tag. Download the latest release into a fresh directory and check all
eight files against GitHub digests, sizes, the sidecars and the saved
workflow hashes. Stop on any discrepancy.

```bash
set -euo pipefail
repo=c3d-gg/weedout
dir=$(mktemp -d)
gh api "repos/$repo/releases/latest" > "$dir/latest.json"
jq -e --arg tag "$tag" '.tag_name == $tag' "$dir/latest.json"
gh release download "$tag" -R "$repo" -D "$dir/packages"
node scripts/release.mjs "$dir/packages" | tee "$dir/hashes"
jq -r '.assets[] | (.digest | sub("^sha256:"; "")) + "  " + .name' "$dir/latest.json" |
  LC_ALL=C sort -k2 | diff - "$dir/hashes"
jq -r '.assets[] | "\(.size)  \(.name)"' "$dir/latest.json" | LC_ALL=C sort -k2 |
  diff - <(cd "$dir/packages" && stat -c '%s  %n' * | LC_ALL=C sort -k2)
```

Repeat the [guest checks](#required-acceptance-on-each-platform) and
[update rehearsal](#update-rehearsal) on those bytes. Check that Settings
reports the published build as current over HTTPS. Record observed warnings,
installation results, retained data and limitations in the audit.

## Candidate scope

[SOURCE.txt](../../SOURCE.txt) is the exact repository inventory. The
maintainer chose MIT for original Weedout code and confirmed rights to
publish their authored code reused from the earlier background remover.
This includes the adapted Rust image and model processing, mask editing,
verification, persistence, export behavior and regression cases. Preserve
the [processing credit](../../crates/processing/README.md#integration-and-provenance).
Third-party adaptations retain their own [notices](../../THIRD_PARTY.md).

- Root manifests, public registry lockfiles, contributor CI, scripts and
  documentation belong in the source inventory. Only in-tree workspace
  packages provide local dependencies. No reference checkout or history.
- Desktop and UI sources include a geometric leaf mark, inline toucan
  illustration and hand-drawn controls. Reviewed binary assets include
  the native leaf icon PNG and ICO and the [README screenshot](../../.github/readme/editor.webp).
  The screenshot shows Weedout's Compare view after running BiRefNet General
  Lite on CPU with an AI-generated red panda photo. The site includes
  WebP copies of that photo and its cutout made with BiRefNet General Lite
  via ONNX Runtime on CPU. Its social preview JPEG is a browser capture
  of the landing page adapted for link previews. The [inventory check](../../scripts/source.mjs)
  pins the asset hashes. Review changes visually and
  verify authorship before accepting new art. System font stacks use
  Segoe UI, Cascadia Mono and fallbacks. No font files are distributed.
- Tests contain generated pixels, dimensions, synthetic project names
  and numeric expected values. Personal photos, reference exports, model
  weights, optional GPU files and platform runtimes stay outside source.
- Check for secrets, user directories, personal media, databases, installers,
  dependency caches and out-of-tree paths. The inventory alone cannot detect
  secrets or establish ownership.
