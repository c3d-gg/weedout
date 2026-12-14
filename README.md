# Weedout

Weedout is a local background removal app for Windows x64. From Home,
open, drop or paste a JPEG, PNG or WebP. Return Home and choose Resume edit
to continue with the same photo. New photos are private by default.
Before importing, select **Save new photos and edits to Library** to keep
a local project. Open **Library** on Home to resume saved projects without
model weights. Private photos stay in memory until replacement or exit.
Export a PNG to keep a copy. Choose **Remove background** to run
the local model on CPU or with [existing verified NVIDIA libraries](crates/acceleration/README.md).
Automatic NVIDIA installation and repair are disabled pending license review.
See [offline processing](apps/desktop/README.md#offline-processing)
for setup and verification.

Thank you to Daniel Gatis and the rembg contributors for
[rembg](https://github.com/danielgatis/rembg), Weedout’s biggest inspiration.
It shaped how Weedout uses segmentation to separate the subject from the
background and edge refinement to preserve fine details like hair.

## Download

Get the Windows x64 ZIP or Ubuntu amd64 tarball from
[GitHub Releases](https://github.com/c3d-gg/weedout/releases/latest).
[Extract the entire folder](PACKAGING.md) before launching Weedout. Models
are separate. Before downloading weights, review the [model catalog](THIRD_PARTY.md#model-downloads)
for sources, terms and verification details. In **Settings → Updates**, check for a newer version or opt into
startup checks and verified downloads. Portable updates require manual extraction.

We retired the v0.1.0 downloads because the packages lacked dependency notices
and source instructions. If you already have a copy, use the
[archive checksums](AUDIT.md#published-v010) to identify your build.
Get the missing notices and source instructions for
[Windows x64](corrections/v0.1.0/windows.md) or
[Ubuntu amd64](corrections/v0.1.0/ubuntu.md) without upgrading or downloading the app again.

## Build and check

Install Node.js 24, pnpm 11.20.0, stable Rust for x64 MSVC (tested with
1.100.1), Visual Studio C++ Build Tools with a Windows SDK, and Microsoft
Edge WebView2 Runtime. From a fresh source root, run these checks before
launching the app.

```powershell
node scripts/source.mjs
pnpm install --frozen-lockfile
pnpm check
```

For an optional interactive Windows check and launch, use the default Cargo
target directory.

```powershell
pnpm smoke
pnpm start
```

The first build downloads dependencies. The check runs Svelte and TypeScript
diagnostics, builds the frontend and runs the locked Cargo workspace tests.
The smoke test launches the embedded app with a fresh WebView2 profile under
Cargo's target directory (`CARGO_TARGET_DIR` or `target/`), disables GPU acceleration
and external hostname resolution, checks the visible launch text through Windows
UI Automation, closes the window and removes the temporary profile.

`pnpm start` builds and opens the embedded app. Once built, launch
`target\debug\weedout.exe` directly offline. No model, GPU or prior app data
is required. WebView2 stores its normal profile under
`%LOCALAPPDATA%\gg.c3d.weedout`. For live frontend changes use `pnpm dev`
instead, which runs Vite on 127.0.0.1 port 1420.

## Workspace

- `apps/desktop` contains the Svelte 5 interface, Vite configuration and Tauri 2 host.
- `packages/*` is for TypeScript packages.
- `crates/*` is for Rust libraries.

Keep local development snapshots outside the publication tree. The source
tree needs only its own files and the tools listed above.

## Module boundaries

Use a small root `index.ts` for each TypeScript package. List the public
names explicitly and avoid blanket `export *` declarations. For example,
`@weedout/viewport` exposes `fitScale` and keeps its implementation in
`src/`. Internal files can import each other. Other packages and apps must
use the root. Keep tests in `tests/` and import only public entry points
and fixtures in the same project's `tests/fixtures/`. Keep production code
independent of test files.

Run `pnpm boundaries` for a quick dependency-cruiser scan. It checks app
and package imports, including tests and cycles. The checker also reads
Svelte scripts for type imports erased during compilation. `pnpm check`
runs this scan, exercises allowed and forbidden imports in a temporary
workspace under `target/`, verifies a clean scan after removal, and runs
the type checks, behavior tests and build.

In Rust, keep implementation modules private and expose selected items
from the crate root. See `crates/preview/tests/size.rs` for an integration
test that exercises preview sizing through `weedout_preview::preview_size`.

## Project information

[Contributing and architecture](CONTRIBUTING.md) · [Security](SECURITY.md) ·
[Source audit and release](RELEASE.md) · [MIT license](LICENSE) ·
[Third-party notices](THIRD_PARTY.md)
