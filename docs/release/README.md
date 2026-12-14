# Portable releases

Publication approved for v0.1.2

Start with a rehearsal. Review the [distribution audit](audit.md),
[open checks](verification.md) and [release notes](notes.md) before
following the [publication procedure](#publication-procedure). Approval
for a version still requires a separately reviewed commit SHA.

## Build and rehearse locally

Use a fresh checkout or a reviewed source export on a disposable x64
machine. Run these commands at its root. No Git history, credentials,
GPU, system ONNX installation or personal files are needed.

- Both platforms use Node 24.19.0, pnpm 11.20.0, Rust 1.100.1, curl and tar.
  Windows needs the MSVC toolchain, Windows SDK, built-in bsdtar, Windows
  PowerShell and an interactive desktop. Use the Windows build prerequisites
  in [development](../development.md).
- On Ubuntu 24.04 amd64 use the GNU Rust toolchain and provision
  `build-essential pkg-config curl unzip libwebkit2gtk-4.1-dev libssl-dev
  libxdo-dev libayatana-appindicator3-dev librsvg2-dev zenity python3-gi
  gir1.2-atspi-2.0 at-spi2-core xvfb xauth dbus-x11 dpkg desktop-file-utils`. Python and AT-SPI
  inspect the rendered window during testing only.

```sh
node scripts/source.mjs
node scripts/notices.test.mjs --inputs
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
into `target/package/lite.onnx`. The packager keeps ZhengPeng’s MIT notice
beside that file and verifies SHA-256 before use. Review the
[model catalog](../../THIRD_PARTY.md#model-downloads) for the author export,
weight terms and separate training data questions.

To repeat offline with the dependencies and downloads cached, disconnect
the test machine, set `CARGO_NET_OFFLINE=true` and run
`node scripts/package.mjs` without the download flag. Add `--debug`
for a quicker rehearsal. The default builds the locked release profile.
The [Portable releases workflow](../../.github/workflows/package.yml) tests
both packages before publication. Tool versions and input hashes are pinned.
OS packages and archive timestamps can change between runs. The archive
includes [installation instructions](../installation.md) as `PACKAGING.md`.

Keep only a passing `target/package/Weedout-*.zip` or
`Weedout-*.tar.gz` and its matching `.sha256`. Never distribute the cache
directory. Verify the checksum with Get-FileHash or sha256sum. The script
extracts into a new folder, compares every installed file to staging,
launches Home with isolated storage, then runs a separate Rust integration
test beside those same libraries. It verifies the CPU fallback reason,
processes generated pixels, restores and erases, writes a full-size PNG,
reopens from the Library and checks identical pixels. The test executable,
model and NVIDIA files stay outside the archive. Uninstall removes
only the new program directory and checks a neighboring sentinel file.

### Share one build between formats

Run `scripts/package.mjs` once per platform. It builds the app with embedded
frontend resources and a separate test probe, then checks the common
directory against the reviewed file list and notices. The payload records
the SHA-256 of each common file before any format runs.

Add each installer as a separate function beside the call to
`portable(payload, ...)` in that same run. Give it the payload, version,
work directory and output directory. Keep the installer tooling, control
files, shortcuts and helpers outside the common directory.

- On Windows call `payload.copyTo(appDir, 'setup')` and feed that fresh
  directory to NSIS. The ZIP route uses `'zip'`.
- On Ubuntu call `payload.copyTo(appDir, 'deb')` for the Debian application
  directory. Preserve executable permissions. The tar.gz route uses
  `'tar.gz'`.
- Each call creates a new directory under an existing parent and writes
  `PACKAGE_FORMAT` beside the executable, containing the identifier and
  one LF. Rust's `weedout::PackageFormat::current()` reads only that file.
  Missing or unknown markers return `None`. Never infer a format from the
  profile or working directory.
- Run `payload.verify(extractedAppDir, format)` on the final application
  files before adding any test probe. It requires the exact file set,
  bytes and marker. Check installer-only files separately and record
  their redistribution terms. Never rebuild the app or copy the smoke
  model, probe or package cache into a distribution.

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

On Windows, run the isolated restart journey against the extracted ZIP
before testing defaults inside a disposable VM. From the source checkout, run
`pnpm --filter @weedout/desktop exec node tests/window.mjs "C:\path\to\weedout.exe"`
with the absolute installed path. Repeat with mixed display scales and
check physical header dragging and edge resizing on Home and in the editor.
On Ubuntu, verify the desktop provides the only window controls. Check
Weedout and WebKit child exit status separately after opening a saved
cutout and closing. A successful export can precede a shutdown crash.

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
   the project MIT license, rembg, shadcn-svelte, PyMatting, both ONNX notices
   and `DEPENDENCIES.txt`. Run `node scripts/notices.test.mjs <extracted-folder>`
   from the matching checkout to repeat the attribution check against
   the extracted archive. Append `--fixtures` to also test damaged copies.
   The source attribution index alone cannot clear binary distribution.

## Reviewing a notice failure

Contributor CI checks both lockfiles, the CUDA manifest and the reviewed
source, SDK, model and acceleration sections of `THIRD_PARTY.md` offline. Both portable jobs check the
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

On each x64 target use an empty disposable directory in `scratch` and
the absolute directory containing both candidate archives and sidecars
in `archives`. Independently compare lengths and hashes with the build
record. From the candidate checkout in Bash with cached dependencies run

```sh
git -c core.autocrlf=false archive bf20dbff85950fa889767d88405e9aba83581918 | tar -x -C "$scratch"
cat scripts/update-fixture.rs >> "$scratch/apps/desktop/src-tauri/src/updates.rs"
(cd "$scratch" && WEEDOUT_ARCHIVES="$archives" cargo test --release --offline --locked -p weedout --bin weedout updates::)
```

The test derives synthetic metadata from sidecars and lengths and exercises
tagged selection and saving with local streams and temporary destinations.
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
Confirm the desktop Cargo version and lockfile agree. Use **Portable releases**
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
push its matching stable vX.Y.Z tag. Both jobs build and test packages.
Verify actual workflow outputs since rebuilds can change hashes. Only
the publish job writes releases. Publish the tested archives and checksums
with prerequisites and limitations. Never upload caches, profiles, models
or NVIDIA files. Re-download both, verify hashes against sidecars and
GitHub digests, check latest metadata names and sizes and repeat Settings
→ Updates from the prior version in isolated guests. Verify downloaded
bytes and preservation, then confirm the new build is current.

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
