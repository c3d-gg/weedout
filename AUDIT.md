# Distribution audit · 14 December 2026

## Published v0.1.0

The [release](https://github.com/c3d-gg/weedout/releases/tag/v0.1.0) points to
`457b91f0ffccfd859ef5ac19083e9117c1521a2c`. Downloaded both archives and
sidecars with `gh release download v0.1.0`. The local SHA-256 values matched
both the sidecars and GitHub asset digests.

| Portable archive | SHA-256 |
| --- | --- |
| Weedout-0.1.0-windows-x64.zip | `01dea75a818afed00a2666e802a5f51451e526b47a3440c27a1ddb859576102a` |
| Weedout-0.1.0-ubuntu-amd64.tar.gz | `ef8d92403085fd24404923d4149c5258ec2f6800bf296bc8f73f2b002e5dca6a` |

Each contained 11 files. The executable and two CPU libraries accompanied
LICENSE, THIRD_PARTY.md, PACKAGING.md, LICENSE.shadcn-svelte.md, UI-README.md,
PyMatting-LICENSE, ORT-LICENSE and ORT-ThirdPartyNotices.txt. Both libraries
and both ORT texts matched the corresponding files extracted by
[scripts/runtime.mjs](scripts/runtime.mjs) from Microsoft's digest-pinned
1.26.0 archives on each target. No weights, GPU wheels or NVIDIA DLLs appeared.

**Existing release risk.** Neither archive supplied a separate collection of
licenses and attributions for the bundled frontend and Rust components or
versioned MPL source directions. The source index refers to checkout paths
absent from the packages. The new archive check failed against both downloads.
Maintainers should assess continued availability and a corrective notice or
replacement release promptly. This change leaves published files unchanged.

## Candidate and remaining decisions

- [Dependency notices](THIRD_PARTY.md#dependency-review) cover Vite's nine
  JavaScript packages, Tailwind CSS and the locked normal Rust graph. The
  Windows-hosted audit collected 261 registry crates for MSVC and 292 for
  Linux including host dependencies. Compare the native Linux build before
  release. Confirm MPL source availability, combined terms, nested notices
  and any code incorporated by generators or native libraries independently.
- MSVC webview2-com-sys 0.39.1 links WebView2LoaderStatic. Review the
  Microsoft SDK loader terms separately from Bill Avery's Rust bindings.
  Check the system WebView2 and VC++ prerequisites, Ubuntu WebKitGTK, GTK,
  D-Bus and OpenSSL linkage and ONNX component obligations on the final binaries.
- [Model provenance](THIRD_PARTY.md#model-downloads) remains unresolved for
  all four exports. The [author's v1 assets](https://github.com/ZhengPeng7/BiRefNet/releases/tag/v1)
  and [rembg assets](https://github.com/danielgatis/rembg/releases/tag/v0.0.0)
  matched on filenames and sizes for General, Lite and Portrait. Neither
  release API returned digests for those three. The rembg ViTMatte digest
  matched the catalog. Obtain conversion records,
  checkpoint terms and permitted use for each before clearing the download
  flows. Keep weights and optional acceleration out of portable archives.
- [Acceleration](apps/desktop/src/Acceleration.svelte) and
  [batch setup](apps/desktop/src/BatchSetup.svelte) present both agreements.
  Rust rejects declined install and repair before acquisition. The installer
  verifies wheels and selected entries including nine notice files and
  repairs missing or damaged entries. Decline and interruption tests passed.
  Full wheel extraction was skipped. Resolve [NVIDIA terms](THIRD_PARTY.md#optional-windows-x64-acceleration),
  including app-managed extraction, DLL scope and the changing cuDNN link.
- GitHub's private-vulnerability-reporting endpoint returned disabled.
  Maintainers need to enable and verify private reporting or publish a
  monitored private address. Follow [SECURITY.md](SECURITY.md) meanwhile.

## Contributor evidence

The 181 tracked paths at the tag matched SOURCE.txt in a clean Windows x64
worktree before installation. Reviewed lock sources, workspace paths, fixtures,
SVG landscape and leaf, pinned ICO/PNG, system fonts and the previously
recorded [reuse decision](RELEASE.md#candidate-scope). Targeted credential and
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
passed with 18 opt-in skips. [Contributor CI](.github/workflows/check.yml)
runs the connected equivalent. The portable workflow additionally exercises
the extracted package check on both systems. Local Windows debug packaging
used a separate cached Lite model and isolated profile for startup, CPU
cutout, edit, export, reopen and removal. Linux notice generation was
cross-checked on Windows. Native Ubuntu packaging, hosted CI and clean-system
journeys remain separate release checks.
