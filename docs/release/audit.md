# Distribution audit · 14 December 2026

**v0.1.0 downloads retired.** Preserve the first commit, source tag and
[audit record](#published-v010). Keep the original packages for review only.
Never rewrite history to satisfy the original [#24](https://github.com/c3d-gg/weedout/issues/24) gates.

## CI toolchain review after v0.1.2

pnpm 12.29.0 prepended a separate lockfile document for pnpm and its
16 platform binaries. All 17 integrity hashes matched the npm registry,
which lists each package as MIT. These tools run during development and
CI. They are absent from the desktop payload. The application lockfile
document is unchanged, so the distributed dependency credits stay the same.

## v0.1.2 distribution decision

**Approved for v0.1.2.** On 14 December 2026 the maintainer authorized
publication with the [documented limitations](notes.md) and Linux Eigen
confirmation outstanding. Keep automatic NVIDIA installation and repair
and ViTMatte downloads and repair disabled. The [follow-up items](#decisions-still-required)
remain open. Approval applies only to this release and does not establish
legal clearance or completion of outstanding tests.

### Review follow-up for #54

After merging #65, we tested [ae06901641f3c3518402022581fb17b687c1907f](https://github.com/c3d-gg/weedout/commit/ae06901641f3c3518402022581fb17b687c1907f)
with [Contributor checks](https://github.com/c3d-gg/weedout/actions/runs/49414462089)
and a fresh [Portable releases dispatch](https://github.com/c3d-gg/weedout/actions/runs/49414461443)
with `publish=false`. Both workflows passed. Publication was skipped.
The evidence update follows the tested commit.

The [Ubuntu 24.04 job](https://github.com/c3d-gg/weedout/actions/runs/49414461443/job/152098245941)
(image 20261129.29.1) and [Windows Server 2025 job](https://github.com/c3d-gg/weedout/actions/runs/49414461443/job/152098246295)
(image 20261207.335.1) ran the installed Lite cutout, edit, export and
reopen test. Automatic reported no GPU backend on Ubuntu and missing
NVIDIA acceleration on Windows. Both archive hashes matched the job logs
and checksum files. The downloaded artifact ZIPs matched GitHub's digests
for Linux 16820705152 and Windows 16818439675.

| Inner file | Bytes | SHA-256 |
| --- | ---: | --- |
| Weedout-0.1.2-ubuntu-amd64.tar.gz | 13739724 | `ac92564d0fca2e3da9931fd60a454e5291d6c6227c1ec0f76801ff258ff3afa1` |
| Weedout-0.1.2-ubuntu-amd64.tar.gz.sha256 | 100 | `9fa473a4bf621abc337126cd0b6a66de3d5bc322f198dd03010ff59585b11f2c` |
| Weedout-0.1.2-windows-x64.zip | 10266795 | `2c57c5be7c35d8ba67d8426fd5c998c98434709755210a5b546539028c963b33` |
| Weedout-0.1.2-windows-x64.zip.sha256 | 96 | `bfb03db2d8210320eedd6c55a1194bef834af9a7f0c766badddbd8baf9d301fe` |

Both extractions passed the 12-file inventory and notice fixtures,
including missing model provenance and altered NVIDIA license and wheel
digests. The CPU libraries and notices matched the pinned Microsoft
archives. All four compressed frontend assets matched each executable
(`index-YAXFIMdC.js` on Ubuntu and `index-BbBOViEH.js` on Windows).
Both packaged guides matched the source after line-ending normalization.
The acceleration [README](https://github.com/c3d-gg/weedout/blob/3b9fadd53de40943b23ec22b823021700d8ba528/crates/acceleration/README.md)
and [manifest](https://github.com/c3d-gg/weedout/blob/3b9fadd53de40943b23ec22b823021700d8ba528/crates/acceleration/src/cuda.json)
links from each extracted notice returned HTTP 200. Raw bytes matched
the tested Git blobs. The manifest SHA-256 was
`d963922e7f7e8dd0d080e442e736c62ea248c381f977d5e3f1d9f5b356e594e0`.

Local Windows x64 checks passed with isolated storage. The command test
blocked component removal during download, cancelled, then removed the
same synthetic file. Temporarily removing the transfer guard made the
test fail. The browser suite exercised the single NVIDIA status response.
Startup, offline Models repair and removal, offline model switching, Lite
CPU fallback and the debug package smoke test passed. The default and
`--offline-switch` Models journeys also passed on an unmodified copy of
the extracted Windows release with verified Lite weights. No NVIDIA hardware
or installation, ViTMatte acquisition or clean VM acceptance was tested.

### Earlier candidate

The [#63](https://github.com/c3d-gg/weedout/issues/63)
review covers [candidate 1b2648b661d60ddfcd9d6909e80a12d48729fefd](https://github.com/c3d-gg/weedout/commit/1b2648b661d60ddfcd9d6909e80a12d48729fefd)
for [#54](https://github.com/c3d-gg/weedout/issues/54). The
[portable rehearsal](https://github.com/c3d-gg/weedout/actions/runs/49410661095)
used manual dispatch with `publish=false`. No tag or release was created.
The workflow retains artifacts for three days. Recheck any rebuild.

### Public downloads and credit

On 14 December 2026 the anonymous [release list](https://api.github.com/repos/c3d-gg/weedout/releases)
showed only v0.1.1. The v0.1.0 release endpoint returned 404 and its
[source tag](https://github.com/c3d-gg/weedout/tree/v0.1.0) still resolved to
`457b91f0ffccfd859ef5ac19083e9117c1521a2c`. See the [retirement record](#published-v010)
for original hashes and the before/after comparison. Fresh v0.1.1 downloads
matched GitHub's sizes and SHA-256 values. Both sidecars named the right
archives and matched the archive hashes recorded under #58 below.

| v0.1.1 file | Asset ID | Bytes | SHA-256 |
| --- | ---: | ---: | --- |
| Ubuntu tarball | 881938789 | 13674401 | `0dcdd07696d3ffbe2ba74a8c7e717aa33fea3bf7fcc751400b14a452640e1ffd` |
| Ubuntu checksum | 881938788 | 100 | `37041151643447ab18ae7991174b9fcf84916a2f6e9731f0c08b4a923269243f` |
| Windows ZIP | 881938790 | 10359956 | `aae2ae780907cfc0e232445bfb767f6b01907684e02dd13f57c39dc7aa7ddb3b` |
| Windows checksum | 881938795 | 96 | `fcd715c68ce35a2aa80527dcbddd2667886ba21a6625cdaaf561076329c1c4f5` |

GitHub's [rendered candidate README](https://github.com/c3d-gg/weedout/blob/1b2648b661d60ddfcd9d6909e80a12d48729fefd/README.md)
thanked Daniel Gatis and the rembg contributors, linked rembg and named
segmentation and edge refinement before Download. Both
[Windows](https://github.com/c3d-gg/weedout/blob/1b2648b661d60ddfcd9d6909e80a12d48729fefd/corrections/v0.1.0/windows.md)
and [Ubuntu](https://github.com/c3d-gg/weedout/blob/1b2648b661d60ddfcd9d6909e80a12d48729fefd/corrections/v0.1.0/ubuntu.md)
returned HTTP 200 without credentials. All 13 raw files matched the
[correction manifest](../../corrections/v0.1.0/SHA256SUMS).
At `ff93521005c2a61bafe4c50343b2b93c6efa7985`, main lacked this credit
and both correction paths returned 404.

### Portable artifacts

The [Windows Server 2025 job](https://github.com/c3d-gg/weedout/actions/runs/49410661095/job/152086243946)
(image 20261207.335.1) and [Ubuntu 24.04 job](https://github.com/c3d-gg/weedout/actions/runs/49410661095/job/152086243358)
(image 20261129.29.1, WebKitGTK 2.52.6) passed. Publication was skipped.
Both used the [workflow toolchain](../../.github/workflows/package.yml)
and locked release builds. These are the files inside the downloaded Actions artifacts.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| Weedout-0.1.2-windows-x64.zip | 10249897 | `7cdcb5708e6d3fa7c5e7b23d93bd7188f9d068d3c9712218ac290d083d2ee90d` |
| Weedout-0.1.2-windows-x64.zip.sha256 | 96 | `1f20e1ee8af48b515716cbc33676028c23b67a2acaf137d13bcec0b3678ef5c4` |
| Weedout-0.1.2-ubuntu-amd64.tar.gz | 13641466 | `9a5abcc0c5c2dac236d9bfcd02ddaaf03f9886cae9083c61c2f4e131f88c5556` |
| Weedout-0.1.2-ubuntu-amd64.tar.gz.sha256 | 100 | `319f1c5f9de861ebb41c0174fde0030a314fba6ae89b53159c90d8586e57ef33` |

The outer ZIPs matched GitHub's artifact digests (Windows 16818661513,
Linux 16817792360). Each inner archive matched its sidecar and the
installed smoke log. [Packaging](../../scripts/package.mjs) compared
staged and extracted bytes, launched Home and preserved a neighboring
file on removal. The [installed test](../../apps/desktop/src-tauri/tests/installed.rs)
used the packaged CPU libraries and a separate SHA-256-verified Lite model.
It restored and erased pixels, exported at 96 × 64 and reopened identical
pixels. Automatic reported “NVIDIA acceleration is not installed.” on
Windows and “This build has no GPU backend.” on Ubuntu.

After download we repeated [notice and damaged-copy checks](../../scripts/notices.test.mjs)
with `--fixtures` on each extraction. Each had 12 files, including nine
documents, two CPU libraries and the executable. Neither included weights,
wheels or NVIDIA libraries. Both ORT binaries and both ORT texts per target
matched [Microsoft's pinned inputs](../../scripts/runtime.mjs). PE imports
and ELF NEEDED entries agreed with the [native review](#native-dependencies).
The [rembg notice](../../THIRD_PARTY.md#rembg) matched upstream. The
[WebView2 NuGet package and x64 static loader](../../THIRD_PARTY.md#windows-x64-static-webview2-loader)
matched their pinned digests. Both SDK texts matched after trimming
line-end whitespace.

Repeated the [embedded asset comparison](#embedded-assets-and-rust-notices).
All four Brotli streams matched per executable, including Windows
`index-BcnGA1F6.js` and Ubuntu `index-DuoPYL1g.js`. The Vite report
matched. Comparing notice sections to the published v0.1.1 downloads
found only two removals, zip 6.0.0 and zlib-rs 0.6.9. Cached crate hashes
matched Cargo.lock for all 259 Windows and 287 Ubuntu entries.

Both reports linked the same [five MPL versions](../../corrections/v0.1.0/source.md#mozilla-public-license-20).
Fresh downloads matched Cargo.lock. No Weedout patches apply. The
[Eigen ZIP and two patches](../../corrections/v0.1.0/source.md#eigen-source-for-onnx-runtime-1260)
matched their SHA-256 values and applied in order in a disposable copy
for the default recipe. Microsoft's resolved vcpkg inputs remain unknown.

The [v0.1.1 updater rehearsal](README.md#update-rehearsal) passed all
three tests on both Windows x64 and Ubuntu 26.04.1 under WSL2. Each
selected its archive from simulated metadata, rejected damaged streams
and preserved conflicting files. Ubuntu also rendered Home again in
private Xvfb with a writable temporary directory. This startup check
terminates the app and cannot establish a clean interactive shutdown.

### Feature checks

[Contributor checks](https://github.com/c3d-gg/weedout/actions/runs/49410661363)
passed on Windows Server 2025. Local Windows x64 tests used synthetic data,
isolated storage and a [browser suite](../testing.md#browser-suite) with
simulated desktop commands.

On Windows we also ran the [Models journeys](../../apps/desktop/tests/models.mjs)
against a copy of the extracted release directory under the test harness's
`debug` path. The unmodified release executable showed the Lite terms,
cancelled and retried the live download, verified it, restarted offline
and processed a synthetic image on CPU only. The default and
`--offline-switch` runs covered damaged General repair offline, removal,
missing models, unavailable Fine detail and retaining the cutout.
The [window journey](../../apps/desktop/tests/window.mjs#L86) against the
extracted executable initially saw `IsIconic` return false after Minimize.
Two unchanged reruns passed controls and restart. Track the intermittent
result with [#25](https://github.com/c3d-gg/weedout/issues/25).

| Feature | Evidence and outcome |
| --- | --- |
| Lite, General and Portrait | [Catalog and author comparison](../../THIRD_PARTY.md#background-removal), [setup tests](../../crates/setup/tests/models.rs) and [batch UI](../../apps/desktop/tests/batch.mjs). Available after disclosure. Controlled transfers checked cancellation, corruption, retry and retention of the author notice. Only Lite ran inference in this rehearsal. |
| Fine detail | [Conversion record](../../THIRD_PARTY.md#fine-detail), [setup](../../crates/setup/tests/models.rs) and [processing UI](../../apps/desktop/tests/processing.mjs). Acquisition and repair withheld before network or storage access. Verified local copies remain selectable. No real ViTMatte run. |
| NVIDIA installation and repair | [File and agreement review](../../THIRD_PARTY.md#optional-windows-x64-acceleration), [verification tests](../../crates/acceleration/tests/install.rs) and [Settings](../../apps/desktop/tests/ui.mjs). Neither Settings nor batch setup offers acquisition. Missing and corrupt files remain untouched. No terms accepted, wheel extraction or hardware inference. |
| CPU only and Automatic | [Windows real-model test](../../crates/application/tests/cpu.rs) loaded Lite on CPU and reused the session in Automatic with a missing NVIDIA directory. Workspace tests also covered failed CUDA inference and reporting the fallback after success. |

### Decisions still required

- **Release maintainer and counsel, both packages and prior recipients.**
  Resolve the [Microsoft build inputs](#corresponding-source-and-outstanding-evidence)
  and source delivery for each CPU runtime and the optional GPU runtime.
  Decide how to notify earlier recipients and address omissions. Download
  counts do not identify recipients.
- **Public guidance verified.** After #64 merged at dddd950, the README on
  main credited rembg and linked the corrections. All 13 files downloaded
  anonymously and matched the published checksums.
- **Model maintainer and counsel.** Review training inputs and claims
  separately for all three BiRefNet exports. Make no commercial-use
  assurance. Keep Fine detail downloads off until checkpoint, conversion
  and terms are documented and reviewed.
- **Acceleration maintainer and counsel.** Keep NVIDIA installation and
  repair off until CUDA and cuDNN terms, NVRTC variants, nvJitLink and
  selective extraction are resolved. See the [alternatives and limits](../../THIRD_PARTY.md#optional-windows-x64-acceleration).
- **Release maintainer and QA.** Complete the
  [open checks](verification.md#open-checks), including clean systems,
  physical input, Wayland shutdown, performance, private reporting and
  [updates over HTTPS](README.md#update-rehearsal), or record which
  limitations remain for subsequent releases. The [publication procedure](README.md#publication-procedure)
  requires the exact reviewed commit.

## First release evidence

1. **Partial before commit.** The [root review](https://github.com/c3d-gg/weedout/blob/800671595ef2d91e7cb12f21d568d0815aa48c45/RELEASE.md)
   records MIT, reuse rights and first-release-only Windows startup and
   idle memory exceptions. Complete acceptance, precommit inventory
   execution, clean installs, hardware coverage and third-party clearance
   remain unverified for that stage.
2. **Clean ancestry verified.** Single parentless root
   `800671595ef2d91e7cb12f21d568d0815aa48c45`, tree
   `9580151b78a8967c5f9f6feaf3c3f00f12522a78`. All 138 paths match
   its SOURCE.txt. No Actions runs were found for that SHA. Exact-root
   fresh rebuild, CI and installed smoke remain unverified.
3. **Publication verified.** The public MIT repository's lightweight
   [v0.1.0 tag](https://github.com/c3d-gg/weedout/tree/v0.1.0)
   points to `457b91f0ffccfd859ef5ac19083e9117c1521a2c`, 129 commits
   beyond root. All 181 paths match its inventory. [Windows CI](https://github.com/c3d-gg/weedout/actions/runs/49367300573)
   and [dispatched packaging](https://github.com/c3d-gg/weedout/actions/runs/49367289825)
   passed on the tag, including Windows 2025 and Ubuntu 24.04 package
   smoke. [Closure of #1](https://github.com/c3d-gg/weedout/issues/1#issuecomment-7710883968)
   and [download hashes](#published-v010) confirm the result.
   Release notes linked prerequisites but omitted full limitations.
   No separate prior approval record for visibility and publication was
   found. The tagged guidance still called for review. Windows reporting
   current against live metadata verifies only the same-version case.

## Published v0.1.0

GitHub published **Weedout 0.1.0** (release ID `482159871`) on 14 December
2026 at 19:09:43 UTC. We retired the release that day because the packages
omitted dependency notices and source instructions. The
[source tag](https://github.com/c3d-gg/weedout/tree/v0.1.0) still points to
`457b91f0ffccfd859ef5ac19083e9117c1521a2c`.

Before removal we saved the release metadata, notes and all four files for
review. Their sizes and SHA-256 digests matched GitHub's records. Both
archive hashes also matched the accompanying checksum files.

| Original file | Bytes | SHA-256 |
| --- | ---: | --- |
| Weedout-0.1.0-windows-x64.zip | 10242160 | `01dea75a818afed00a2666e802a5f51451e526b47a3440c27a1ddb859576102a` |
| Weedout-0.1.0-windows-x64.zip.sha256 | 96 | `f02d4b283610f54e631710fab5fb0b5f2809e1df9c9b4f1b0d8d2a0b30b108f1` |
| Weedout-0.1.0-ubuntu-amd64.tar.gz | 13541870 | `ef8d92403085fd24404923d4149c5258ec2f6800bf296bc8f73f2b002e5dca6a` |
| Weedout-0.1.0-ubuntu-amd64.tar.gz.sha256 | 100 | `2d4613ccb90e0d348572f7ed3b7e57299671597110e8d406a6aad84c8b46a11c` |

After removal, GitHub's public release list showed only v0.1.1. The v0.1.0
release API and all four download URLs returned HTTP 404. All four v0.1.1
asset IDs, names, sizes and digests matched the pre-removal record.

Each v0.1.0 archive contained 11 files. The executable and two CPU libraries accompanied
LICENSE, THIRD_PARTY.md, PACKAGING.md, LICENSE.shadcn-svelte.md, UI-README.md,
PyMatting-LICENSE, ORT-LICENSE and ORT-ThirdPartyNotices.txt. Both libraries
and both ORT texts matched the corresponding files extracted by
[scripts/runtime.mjs](../../scripts/runtime.mjs) from Microsoft's digest-pinned
1.26.0 archives on each target. No weights, GPU wheels or NVIDIA DLLs appeared.

**Missing notices.** Neither archive supplied a separate collection of
licenses and attributions for the bundled frontend and Rust components or
versioned MPL source directions. The source index refers to checkout paths
absent from the packages. The new archive check failed against both downloads.
Existing users can get checksummed notices and source instructions for
[Windows](../../corrections/v0.1.0/windows.md) and [Ubuntu](../../corrections/v0.1.0/ubuntu.md).

## Published v0.1.1 dependency verification · #58

On 14 December 2026 we matched the [release](https://github.com/c3d-gg/weedout/releases/tag/v0.1.1)
digests and compared all 12 files in each archive against the extracted
copies. Use tag `bf20dbff85950fa889767d88405e9aba83581918` for this check.
Earlier private builds below have different hashes.

| Archive | SHA-256 |
| --- | --- |
| Weedout-0.1.1-windows-x64.zip | `aae2ae780907cfc0e232445bfb767f6b01907684e02dd13f57c39dc7aa7ddb3b` |
| Weedout-0.1.1-ubuntu-amd64.tar.gz | `0dcdd07696d3ffbe2ba74a8c7e717aa33fea3bf7fcc751400b14a452640e1ffd` |

Both contain the same file roles as v0.1.0 plus `DEPENDENCIES.txt`.
Neither includes standalone models, GPU libraries or wheels. Both passed
the tagged `node scripts/notices.test.mjs <extracted-directory>`. Use
the current test on new packages because it also requires rembg credit.

### Embedded assets and Rust notices

1. Run `pnpm install --frozen-lockfile` and `pnpm -r build` with Node 24
   and pnpm 11.20.0. We used Windows checkouts with CRLF for the ZIP and
   LF for the tarball. Compress each `apps/desktop/dist/assets` file with
   brotli 9.1.5 `BrotliCompress`, default parameters except quality 9,
   as in tauri-codegen 2.8.1. All four byte sequences occurred in each
   respective executable, including both SVGs, `index-Cq0sgEk8.css` and
   `index-CQ2zou5O.js` (Windows) or `index-wz6YfOlE.js` (Ubuntu).
   The Vite report covers @tauri-apps/api, bits-ui, clsx, inline-style-parser,
   runed, style-to-object, svelte-toolbelt, svelte and tabbable. The report
   and Tailwind CSS 4.3.5 license matched both packages. Vite and the
   Tailwind compiler run at build time. Tauri also supplies initialization
   scripts through the Rust crate, outside the Vite report.
2. On each native host run `cargo tree --locked -p weedout --features custom-protocol --target "$target" --edges normal --prefix none`.
   Compare unique registry name/version pairs with the source links, then
   run `node scripts/notices.mjs <win32-or-linux> <empty-directory>`.
   The complete reports matched after CRLF normalization. Windows
   (`x86_64-pc-windows-msvc`) had 261 entries and Ubuntu
   (`x86_64-unknown-linux-gnu`) had 289. Targeting Linux from Windows
   adds winapi-util, windows-link and windows-sys via host dependencies.
   With `--edges normal,no-proc-macro` the counts were 202 and 226.
   Of the five MPL entries only option-ext remained on both graphs.
   Preserve all five because generators can contribute output.
3. For each of the 314 distinct versions we hashed the cached `.crate`
   against the tagged Cargo.lock and matched recursively collected license,
   copying, copyright, notice and unlicense texts to its section. This
   includes brotli and dpi combined terms, ICU compiled normalization and
   property data notices and Unicode terms. web_atoms builds name and
   entity tables through host tools. Its inclusion in the full graph
   cannot prove the tables survived linking. The tagged tests cover the
   additional queue, JPEG, keyboard and Ubuntu raw-field headers.
   The [supplemental credits](../../THIRD_PARTY.md#additional-source-credits-for-both-platforms)
   preserve dated BSD lines missing from the root texts and credits from
   scripts and macros. The image doc macro attaches README documentation
   to an empty extern block. The uuid wasm RNG and keyboard-types
   documentation diagrams were outside these native targets.

### Native dependencies

Inspect PE imports (including delay imports) and ELF `DT_NEEDED` for
each executable and both adjacent libraries, for example with `objdump -p`
and `readelf -d`. Weedout loads ORT by path. Both CPU libraries and the
two ORT texts on each platform matched the corresponding entries from
the [pinned Microsoft archives](../../scripts/runtime.mjs) byte for byte.

- Windows imports system and Universal CRT functions. ORT also imports
  MSVCP140, MSVCP140_1, VCRUNTIME140 and VCRUNTIME140_1 across the pair.
  Visual C++ and the WebView2 Runtime are prerequisites. The executable
  contains UTF-16 WebView2 channel identifiers. The MSVC crate requests
  the static loader and its x64 library matched the [SDK digest](../../THIRD_PARTY.md#windows-x64-static-webview2-loader).
  Both packages contained the complete SDK LICENSE and NOTICE after
  whitespace normalization. No SDK tools or separate loader DLL shipped.
- Ubuntu imports system GTK 3, WebKitGTK and JavaScriptCore 4.1,
  libsoup 3, GLib/GIO, Cairo, OpenSSL 3 and D-Bus 1, among others.
  ORT uses system C and C++ runtime libraries. The libdbus-sys vendor
  COPYING files in the report do not imply a bundled D-Bus library.
  ELF symbols include the JPEG encoder and IJG transform. The Windows
  symbol evidence below concerns a private build.

### Corresponding source and outstanding evidence

On both reports take the five URLs immediately below MPL-2.0 headings.
Use `curl -fLsS -o source.crate "$url"`, then `sha256sum source.crate`
and compare with the name/version checksum in the tagged Cargo.lock.
All five downloads passed without authentication. The exact links and
digests are also in the [source table](../../corrections/v0.1.0/source.md#mozilla-public-license-20)
for the identical versions of cssparser, cssparser-macros, dtoa-short,
option-ext and selectors. Weedout applies no crate patches.

We verified the [Eigen downloads and patch order](../../THIRD_PARTY.md#eigen-source-for-onnx-runtime-1260).
The GitHub ZIP passed both hashes. Both patches matched the ORT tag and
applied cleanly in order, changing RandomImpl.h and the ZVector Complex,
MathFunctions and PacketMath headers. The [patch hashes](../../corrections/v0.1.0/source.md#eigen-source-for-onnx-runtime-1260)
also match. GitLab returned HTTP 403 for the port's archive URL. Its API
tarball (SHA-256 `734d6e706b5c8a547ea8899ef2ada46ca73252b36c19d883ee29f9f028b8142e`)
matched the unpatched ZIP by relative path and file content. This checks
source access but leaves the port's specific archive SHA-512 unverified.

Both CPU archives record `8c546c37b43caaca1fa25db430dab94b901cf277`
in GIT_COMMIT_ID, matching ORT v1.26.0. The optional Windows cp312 GPU
wheel matched the [manifest](../../crates/acceleration/src/cuda.json), including
all three selected DLLs and both notices. Search each runtime's printable
strings for `ORT Build Info` and `vcpkg`. All three report `8c546c37b4`.
The evidence agrees with the following Azure build templates.

| ORT 1.26.0 runtime | Binary evidence | Template requesting vcpkg |
| --- | --- | --- |
| Windows CPU | RelWithDebInfo, vcpkg_installed protobuf headers | [win-ci](https://github.com/microsoft/onnxruntime/blob/v1.26.0/tools/ci_build/github/azure-pipelines/templates/win-ci.yml#L184-L187) |
| Linux CPU | Release, vcpkg buildtrees for ONNX | [c-api-linux-cpu](https://github.com/microsoft/onnxruntime/blob/v1.26.0/tools/ci_build/github/azure-pipelines/templates/c-api-linux-cpu.yml#L84) |
| Windows GPU | Release, vcpkg_installed protobuf headers in onnxruntime.dll | [py-win-gpu](https://github.com/microsoft/onnxruntime/blob/v1.26.0/tools/ci_build/github/azure-pipelines/stages/py-win-gpu-stage.yml#L126-L127) |

**Windows x64 CPU evidence.** The DLL SHA-256 was
`b2ba7ca16e0e4fe71ad5148744ab885a2f5809e52a0c3de4d9ba3853a03977f9`.
Use its CodeView GUID and age to retrieve the
[Microsoft PDB](https://msdl.microsoft.com/download/symbols/onnxruntime.pdb/EB14B78FAF8743699CFCE1A8B725A7ED1/onnxruntime.pdb)
(SHA-256 `db0b2fc3f04537086310ecf260ed737c56341b2a9de40f7186d8af97c847e133`).
The GUID matched. The DLL and DBI link age were 1 and the PDB info age
was 2. We mapped the module C13 file checksums through the PDB name
table to paths under `vcpkg_installed/x64-windows-static-md/include`.
All 365 recorded Eigen header SHA-256 values matched the unpatched
[Eigen ZIP](../../THIRD_PARTY.md#eigen-source-for-onnx-runtime-1260).
This includes RandomImpl.h. Two ONNX Runtime wrapper headers were excluded.
This comparison covers recorded headers only.

**Linux CPU and optional GPU follow-up.** The Linux library SHA-256 was
`5bd5bedf736fc501692435d0ec4f6e8b2bdf48cd30af8e6d00d61b3ddc9a7ab8`.
Its build recipe selects the same overlay but the binary lacks equivalent
header evidence. We [asked Microsoft](https://github.com/microsoft/onnxruntime/discussions/34596)
to confirm Linux inputs. Verify any differences and update source delivery
for affected recipients. The Windows CPU results do not establish the GPU
wheel inputs. No GPU libraries ship in the portable packages.

## Candidate and remaining decisions

The maintainer authorized shipping v0.1.1 as-is with the limitations
disclosed in the [v0.1.1 release notes](https://github.com/c3d-gg/weedout/releases/tag/v0.1.1). Performance targets
remain unmet and third-party licensing review continues separately.

See [verification](verification.md) for outstanding checks.

- The [model catalog](../../THIRD_PARTY.md#model-downloads) records the
  verified BiRefNet author exports and MIT weight terms. Review training
  data separately. ViTMatte downloads and repairs remain disabled pending
  [conversion review](../../apps/desktop/README.md#fine-detail-availability).
  Verified local copies still work. Keep weights and optional acceleration
  out of portable archives.
- [Acceleration](../../apps/desktop/src/Acceleration.svelte) and
  [batch setup](../../apps/desktop/src/BatchSetup.svelte) no longer offer
  NVIDIA installation or repair. Automatic can use verified local files
  and falls back to CPU. Resolve [NVIDIA terms](../../THIRD_PARTY.md#optional-windows-x64-acceleration)
  before restoring acquisition, including extraction, DLL scope and the changing cuDNN link.
  The earlier installer checked agreements, wheels and selected entries
  including nine notice files. Decline and interruption tests passed for
  that implementation. Full wheel extraction was skipped.
- GitHub's private-vulnerability-reporting endpoint returned disabled.
  Maintainers need to enable and verify private reporting or publish a
  monitored private address. Follow [SECURITY.md](../../SECURITY.md) meanwhile.

## Contributor evidence

The 181 tracked paths at the tag matched SOURCE.txt in a clean Windows x64
worktree before installation. Reviewed lock sources, workspace paths, fixtures,
SVG landscape and leaf, pinned ICO/PNG, system fonts and the previously
recorded [reuse decision](README.md#candidate-scope). Targeted credential and
absolute-path searches found no apparent secrets or personal paths. Tests
use synthetic paths and generated inputs. Only the opt-in parity harness
requires historical source. No old checkout is a build dependency. These
checks cannot establish authorship or exclude every secret.

On Windows build 26300 with Node 24.19.0, pnpm 11.20.0 and Rust 1.100.1, ran the following using
cached public dependencies and a fresh build directory. No model, GPU,
credentials or desktop interaction was required for these checks.

```powershell
node scripts/source.mjs
cargo fmt --all -- --check
pnpm install --offline --frozen-lockfile
$env:CARGO_NET_OFFLINE = 'true'
pnpm check
```

Boundaries, four viewport tests, Svelte checks, build and 131 Rust tests
passed with 18 opt-in skips. [Contributor CI](../../.github/workflows/check.yml)
runs the connected equivalent. The portable workflow additionally exercises
the extracted package check on both systems. Local Windows debug packaging
used a separate cached Lite model and isolated profile for startup, CPU
cutout, edit, export, reopen and removal. Linux notice generation was
cross-checked on Windows. See the subsequent native package checks below.

## Local v0.1.1 rehearsal · #22

Built `87f10a51fceb11287e5346ff15f1f3d4cf3eed10` on 14 December 2026.
These hashes identify two private builds. Recompute them for any new build.

| Portable archive | SHA-256 |
| --- | --- |
| Weedout-0.1.1-windows-x64.zip | `0bd323b2b008c6e1e9536f899abc1e29c1ad3b2b6edbe7b1bff595edf439fc6a` |
| Weedout-0.1.1-ubuntu-amd64.tar.gz | `da9fbe3e105c179f327bd95a64e24c87e2fe298ff8464722777c77821af9e255` |

**Build and package checks passed.** Used the [local recipe](README.md#build-and-rehearse-locally)
with a clean LF export, Node 24.19.0, pnpm 11.20.0 and Rust 1.100.1.
Source inventory passed on both revisions. After the frozen offline
installation at `94ef1e1`, refreshed the two changed frontend files from
the new export, rebuilt the UI and reused Cargo caches. Both targets
used the Windows-built frontend, offline locked release builds and cached
CPU runtime and Lite inputs. The runtime test passed for both targets.
Each sidecar matched. All 12 extracted files matched staging, including the
11 paths described above plus `DEPENDENCIES.txt`. Both attribution checks
passed. No weights or NVIDIA payloads were present. Rights review remains open.

Both packaged apps rendered Home. Beside each extracted runtime, the
installed Rust test checked automatic CPU fallback, restore, erase,
96×64 PNG alpha values and pixel equality after Library reopen. Removal
preserved the neighboring sentinel. The Windows release run of
`cargo test --locked --offline --release -p weedout-application` passed
59 tests with 11 opt-in skips before the frontend-only fix.

**Fixed a Library drop regression.** At `94ef1e1` the isolated X11 journey
twice timed out waiting for “Release to open” with search focused. The
Library accepted drags but Home alone rendered the prompt. A new desktop
accessibility check reproduced the missing prompt, then passed after the
fix. All eight UI suites and Svelte checks passed. The rebuilt tarball
passed [the private X11 journey](../../apps/desktop/tests/linux-input.sh),
including text paste and image drops with search and tag fields focused.

**Windows 11 Pro x64, build 26300.** Used MSVC 14.44.35207, SDK
10.0.26100.0, WebView2 159.0.4402.55 and VC runtime 14.51.36247.0.
The extracted ZIP passed the isolated window restart journey. In a separate
empty profile the Models UI showed Lite's source and size. After download
cancellation and retry it reported verification. The 224,005,088 bytes
hashed to `5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333`.
On restart the harness blocked WebView DNS and set an unreachable HTTPS
proxy. Windows itself remained connected. With synthetic input, CPU only
and Automatic (visible missing NVIDIA reason) both completed. Zoom, erase,
undo, restore and erase again produced a transparent center. Native Save
PNG produced identical 300×150 RGBA files before and after reopening,
including a separate project created in the verified v0.1.0 ZIP. SHA-256
was `24bcde56c4203ed1e02ea4e46201197cce336ddcb247566088ed44b07bded104`.

**Ubuntu 26.04.1 amd64, WSL2.** Used read-only dependency overlays with
GTK 3.24.52, WebKitGTK 2.52.6, Xvfb X11, JWM, private D-Bus and a separate
network namespace. Downloaded Lite separately with curl, checked the same
SHA-256 and placed it in the disposable home's default model directory.
The GUI journey used the native picker, Automatic with visible CPU fallback,
zoom, brush controls, undo, Save to Library and Zenity. The candidate
reopened both a v0.1.0 project and its own project. All four 384×256
exports had alpha spanning 0–255 and identical decoded RGBA bytes
(`e836c79c5554c5cc6ca87d8863b3cbaae3b30d1c4df1e402d23d518d3832e82a`).

**Ubuntu shutdown failed intermittently.** GTK logged picker assertions
despite successful imports. The upgrade journey also emitted
`corrupted double-linked list` after exporting the older project.
For a separate check, copied a synthetic Library without weights into a
fresh private home and repeated launch, reopen, Zenity export and Alt+F4
five times. All pixels matched and Weedout returned zero each time. A
test driver acting as a Linux child subreaper collected the orphaned
WebKit processes with `waitid` and `waitpid` after each exit. The web
process died with SIGSEGV on run 3 and SIGABRT on run 5, which also
printed the allocator error. All five network processes exited normally.
Repeating with the published v0.1.0 tarball on the same setup also gave
five correct exports and zero foreground exit codes, with SIGABRT on
run 3 and SIGSEGV on runs 4 and 5 in the web process. This predates the
candidate here. The cause and impact on clean Ubuntu remain unresolved.
Do not treat the foreground exit code alone as a clean shutdown.

**Installer review rehearsal (#67, #70).** An offline WSL2 Ubuntu 26.04
Xvfb run from the review worktree based on `4b9afda` reproduced this
failure with Lite present. The portable restart passed. In a separate
bubblewrap session the extracted Debian app was mounted read-only at
`/usr/lib/weedout` and launched via its desktop entry. After reopening
the synthetic cutout and cancelling Zenity, the web process exited with
SIGSEGV three times and SIGABRT twice over five closes. Weedout exited
zero. The new check rejects these exits. This was neither an APT install
nor a clean Ubuntu 24.04 acceptance run.

**Shutdown isolation · #52 and #22.** Rechecked the same v0.1.1 tarball
from a fresh extraction in private WSL X11. One of five matching exports
ended in a web process SIGSEGV. Skipping export still reproduced it.
Open the synthetic saved cutout without models, wait for “Run again”,
then close with Alt+F4. In ten launches Weedout and the network helper
returned zero, but the web process had three SIGABRT and three SIGSEGV
exits. Twelve closes from empty Home were clean.

Standalone GTK 3 WebKit2 controls under the same overlay had 15 clean
closes each with plain HTML and with a canvas drawing the synthetic PNG.
These controls omit Tauri and most editor activity. Reversing dependency
overlay priority still gave five web process crashes in ten reopens.
Replacing overlays with individual read-only mounts of host libraries
and missing extracted dependencies gave two clean sets of ten reopens.
WebKit, Mesa EGL/GLX and software DRI file hashes matched the reversed
overlay. The mount layout and available files also changed, so this
does not isolate OverlayFS or represent a stock Ubuntu installation.
In separate diagnostic runs, setting only
`WEBKIT_DISABLE_COMPOSITING_MODE=1` or only
`WEBKIT_DISABLE_DMABUF_RENDERER=1` gave ten clean reopens each.
Rendering or timing may matter. These samples do not establish the faulty
component or justify changing production settings.

The [private Linux journey](../../apps/desktop/README.md#ubuntu-native-input)
now checks both shutdowns with a dedicated subreaper per launch. It waits
for all adopted descendants and requires a web process exit. It cannot
inspect children already reaped by another process. Two scratch replays
failed on reopens four and six with `Weedout exit 0` and
`WebKitWebProces exit SIGSEGV`. The full input journey also caught
SIGSEGV in **both** Weedout and the web process on the second close
after the focused tag drop. On a repeat, only two `bwrap` wrappers
received SIGKILL while Weedout and both WebKit helpers exited cleanly.
The journey logs that specific wrapper signal without failing on it.
The final full journey passed with default settings and again with
compositing disabled for diagnosis. Both recorded clean Weedout, web
and network exits on both closes.
Keep shutdown open pending a clean Ubuntu comparison and crash traces.

**Preservation.** On each platform, extracted the verified v0.1.0 release
and candidate side by side in scratch space. Removed only the candidate
folder after testing. Rechecked SHA-256 for the 11 older program files,
an unrelated sentinel, Lite, both project files and the exported PNGs.
Hashes establish unchanged contents. File-access tracing was unavailable.

**Open checks.** These development hosts cannot certify clean Windows or
Ubuntu 24.04, Wayland, physical input or mixed DPI. Repeat Windows with
default storage in a disconnected disposable VM. Repeat Ubuntu with in-app
acquisition before disconnecting and explicitly select CPU only. The
portable workflow supports hosted verification. Candidate CI, updater
verification and publication remain separate.

## Release reconciliation · #24

### Provenance follow-up

At `87f10a51fceb11287e5346ff15f1f3d4cf3eed10`, 314 distinct registry
versions across both notice lists matched locked crate hashes and the
selected license files (261 Windows and 289 native Linux). Filename
matching missed source headers. The new [generator](../../scripts/notices.mjs)
pins futures-channel queue, image JPEG transform, tao keyboard and Linux
memoffset raw-field notices. Review the final archives independently.
These counts describe that earlier build only.

The x64 static loader in webview2-com-sys 0.39.1 matches
[Microsoft.Web.WebView2 1.0.3800.47](https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg)
byte for byte. Package SHA-256
`56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`.
.NET 10.0.404 `dotnet nuget verify --all` passed Microsoft author and
NuGet.org countersignature verification. Static library SHA-256
`89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`.
Review SDK LICENSE.txt and NOTICE.txt (including ANTLR) separately.
Matching bytes do not establish original acquisition, runtime version,
which components survived linking or redistribution rights.

Scope checks also found a host proc-macro use of schemars_derive's
regex helper, a wasm-only uuid RNG credit and keyboard-types diagrams
referenced by documentation. The image 0.25.10 doc-comment adaptation
credits Guillaume Gomez. It expands even outside rustdoc, attaching
README documentation to an empty extern block. No callable code was
identified there. Review attribution scope and the dated moxcms and
pxfm BSD headers before clearance. These findings cannot exclude other
generated or embedded material.

### Private candidate · 14 December 2026

Both release archives used **`6bfc8927b9014f3bd4727f603b110ae31ef8464f`**
including performance evidence at `6db7373c983965054a4e3216943edbe9276b3009`.
The later Linux test driver and this record are outside the packages.

| Portable v0.1.1 archive | Bytes | SHA-256 |
| --- | ---: | --- |
| Weedout-0.1.1-windows-x64.zip | 10359468 | `571deee94f971f1e98e916abe4ef0edfbc957efe921d5f1defb75018e0a40a4f` |
| Weedout-0.1.1-ubuntu-amd64.tar.gz | 13677033 | `adb38fa89f2d27aa6bd43914d7b18c4953f83b78245af795bdc4b28fc499e0f2` |

**Passed locally.** Fresh LF Git exports on Windows x64 build 26300,
Node 24.19.0, pnpm 11.20.0 and Rust 1.100.1. Checked 190 paths with
`node scripts/source.mjs` before dependencies, frozen offline install,
workspace formatting and separate rustfmt on the fixture, `pnpm check`
(131 Rust passes, 18 ignored, four viewport tests, clean Svelte checks)
and all eight desktop UI suites. Used cached Cargo builds, verified Lite
and pinned CPU archives. Ran runtime tests and locked release packaging
on Windows and in Ubuntu 26.04.1 WSL2, WebKitGTK 2.52.6, GTK 3.24.52,
private Xvfb, isolated networking and dependency overlays. Used Windows
frontend output and Tailwind license in WSL. Both passed stage comparison,
installed Home, CPU fallback, processing, edits, PNG export, reopen,
removal, sentinel and notice checks. Sidecars matched independently.
Each archive has 12 files, including 261 Windows or 289 Linux Rust
entries in DEPENDENCIES.txt. Neither bundles models or NVIDIA packages.

The Windows executable matched its build output and CodeView identifier
in the PDB. Public symbols included the JPEG encoder, IJG transform and
WebView2 creation function. The staged static loader matched the hash
above. Linux ELF symbols also included the JPEG encoder and transform.
This establishes inclusion without demonstrating user-triggered JPEG
encoding. Linux required libdbus-1.so.3 with 37 undefined D-Bus functions.
The libdbus-sys fingerprint selected pkg-config without vendoring.
No D-Bus library was packaged. These checks leave the rights review open.

**Updater passed at source level.** On both targets used the
[controlled rehearsal](README.md#update-rehearsal) with the tagged
v0.1.0 Rust code, unchanged in this candidate. Three tests passed per OS.
Each selected its own v0.1.1 archive, saved identical bytes, rejected
one-bit damage, short and extra bytes without residue, reused a valid
file and refused existing same-size and shorter conflicts without fetching.
The same metadata gave no update for 0.1.1. A negative Windows trial
with a wrong digest on the earlier archive failed verification as expected.
The extended UI journey passed on both tagged and candidate frontend
source. A simulated bridge exercised defaults, offline startup, opt-in
and delayed success or digest rejection across private undo and redo
without a Library save. It cannot demonstrate persistence or native transfer.
Exact released executable against controlled HTTPS remains **blocked**
without an isolated fixture guest. Live detection, downloaded bytes and
hosted CI remain pending authorized release work.

**Installed journeys.** Reused the synthetic #22 procedure with cached
Lite. Windows isolated restart, controls and guarded close passed.
CPU-only and Automatic fallback both produced 300×150 PNGs. All five
exports including reopened current and previous projects were byte
identical (SHA-256 `24bcde56c4203ed1e02ea4e46201197cce336ddcb247566088ed44b07bded104`).
Removal preserved 21 checked files including the old program, sentinel,
weights, two projects and exports. Windows used browser DNS blocking
and an unreachable HTTPS proxy. This does not prove full disconnection.

Ubuntu reopened both generations and all four 384×256 exports matched
the earlier RGBA digest. GTK picker assertions recurred. **Shutdown failed.**
The last reopen logged `corrupted double-linked list`. In a separate
model-free five-run series all exports matched and all foreground and
network exits were zero. The web process aborted on run four and
segfaulted on run five. Keep #22 open. Neither platform repeated online
acquisition, clean-VM checks or file-access tracing on these archives.

Ubuntu removal also preserved all 21 checked files, including both
synthetic projects, old installation, model, inputs, exports and sentinel.
The tracked private Linux input journey passed once, then failed during
picker teardown when AT-SPI advertised Text but dropped the interface
before the read. Driver-only `e8ea10528e34e9c36ae4e6ffa2bfe804fdb5a3b2`
extends the existing bounded retry to that error. The full rerun passed
drop, private X11 paste, replacement and close guards, focused search
and tags, picker and retention. Both completed journeys logged clean
Weedout and WebKit exits and two bwrap SIGKILLs at the second close.
This result does not resolve the separate model-free shutdown failures.
