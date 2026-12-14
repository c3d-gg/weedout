# Developing Weedout

Run commands from the repository root. The desktop app uses Svelte 5
and Tauri 2. The image engine is a Rust workspace. You can start the app,
import a photo and run the default checks without downloading model weights.

## Set up a checkout

Use Git, Node.js 24, pnpm 11.20.0 and Rust with rustfmt.
[Contributor CI](../.github/workflows/check.yml) uses Node.js 24.19.0 and
Rust 1.100.1 on Windows. Keep the checkout path short on Windows.

- **Windows x64** — Install the MSVC Rust toolchain, Visual Studio C++ Build
  Tools with a Windows SDK and Microsoft Edge WebView2 Runtime.
- **Ubuntu amd64** — Use a graphical session to launch the app. Install
  the native build dependencies below. The [package workflow](../.github/workflows/package.yml)
  lists additional tools for headless package tests on Ubuntu 24.04.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libwebkit2gtk-4.1-dev libssl-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev zenity
```

On a fresh clone, check the source inventory **before** installing dependencies.

```sh
node scripts/source.mjs
pnpm install --frozen-lockfile
```

## Run the app

Development builds use the same default storage as the portable app.
Before testing saves or model management, point `WEEDOUT_LIBRARY_DIR`,
`WEEDOUT_MODEL_DIR` and `WEEDOUT_CUDA_DIR` at separate disposable directories.
Use absolute paths. On Windows, use a fresh `WEBVIEW2_USER_DATA_FOLDER`
to isolate preferences too. The [automated desktop checks](testing.md#windows-desktop-checks)
set up their own profiles.

Run `pnpm dev` to start Vite at `127.0.0.1:1420` and open the desktop app.
Edit the frontend for live updates. To run without the development server,
stop it and use `pnpm start`. This builds the frontend and embeds it in
the debug executable under `target/debug/`.

For real background removal in a source build, set `ORT_DYLIB_PATH` to the
absolute path of a trusted [ONNX Runtime CPU library](../crates/processing/README.md#real-model-check)
before launch. Then [install a model](../apps/desktop/README.md#offline-processing).
Portable packages include the CPU runtime.

## Where to make a change

Use the [project vocabulary](../CONTEXT.md) for the distinction between
a project, a private edit and an exported PNG.

| Behavior | Start here |
| --- | --- |
| Interaction, keyboard input, Canvas previews | [Desktop frontend](../apps/desktop/src) and [desktop guide](../apps/desktop/README.md) |
| Shared controls and viewport geometry | [UI](../packages/ui/README.md) and [viewport](../packages/viewport/index.ts) |
| Native dialogs, IPC and worker dispatch | [Tauri host](../apps/desktop/src-tauri/src) |
| Session revisions, Library saves, stale jobs, export and close decisions | [Application](../crates/application/README.md) |
| Mask replay, brush strokes, undo and foreground cleanup | [Editing](../crates/editing/README.md) |
| Image decoding, model inference and matting | [Processing](../crates/processing/README.md) |
| Preview sizing, model verification and optional GPU files | [Preview](../crates/preview), [setup](../crates/setup) and [acceleration](../crates/acceleration/README.md) |

Keep full-size pixels in Rust. Send bounded previews to the frontend.
On processing failure, keep the last successful result available and report
the actual device and any CPU fallback reason for each stage.

### Public interfaces

- In TypeScript, list public exports explicitly in the package's root
  `index.ts`. Other packages and apps import from the package root.
  Internal files can import each other. Keep tests in `tests/` and import
  only public entry points and that project's own `tests/fixtures/`.
  Keep production code independent of tests.
- In Rust, keep implementation modules private and expose selected items
  from the crate root. Exercise them through integration tests such as
  [preview sizing](../crates/preview/tests/size.rs).

## Source inventory

[The inventory](../SOURCE.txt) lists every file distributed with the source.
Review the contents and redistribution rights of each addition, update the
affected paths individually and stage the intended changes. Keep both lockfiles
current when dependencies change.

In an installed checkout, inspect untracked files separately and check the
working copies of files known to Git.

```sh
git status --short
node scripts/source.mjs --tracked
```

The strict check in CI runs `node scripts/source.mjs` in a fresh checkout.
It also inspects untracked and hidden files and rejects links, dependencies
and build products. Use a clean checkout of the commit for that check.
Once installed, follow the [testing guide](testing.md).
