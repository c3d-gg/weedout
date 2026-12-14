# Home and import checks · #10

Initial checks ran 2026-12-14 on Windows x64 build 26300 with WebView2 159.0.4402.55,
Node 24.19.0, pnpm 11.20.0 and Cargo 1.100.1. The application source is
`c6e75cbbdd081b97061b505384b6c31520c36c36` including the compact header fix.
The tests at `aba1701b526e80f03699e8e54623fa587099ed08` leave the #39 design
and application code unchanged. The desktop runs used a custom-protocol debug
build, generated images, temporary storage and app-scoped WebView2 input.

| #10 criterion | Passed | Gaps at the initial revision |
| --- | --- | --- |
| 1. Import and recovery | All nine combinations of JPEG, PNG and WebP with Ctrl+O selection, file drop and paste opened without setup. An empty picker selection, Keep editing and a malformed replacement preserved the original preview URL. Rust rejected empty, unsupported and truncated bytes while retaining the source pixels. | Windows selection used an intercepted chooser, drop used DevTools file drags and paste used synthetic clipboard events. Physical picker, Explorer and system clipboard formats remain unverified. |
| 2. Retention and resume | Home displayed private retention before import. The Library stayed empty through private imports. Opting in saved café.png and reopened its edit. Returning Home after Undo preserved the cutout URL, center alpha and Redo operation. | Physical desktop and Linux checks were pending. |
| 3. Orientation, preview and keyboard | Rust applied EXIF 6 clockwise to a two-color 3072 × 768 JPEG. The full image measured 768 × 3072 and the PNG preview 384 × 1536, both red above blue. Transparent PNG and WebP retained alpha. Every 2048 × 512 desktop input gave a 1536 × 384 preview. Escape focused Resume edit and accepting replacement focused Home. Text fields kept their normal paste action. | Keyboard events were scoped to the WebView. Native input awaited isolated platform sessions. |

## Initial check reproduction

The Rust suites passed 26 tests. The optional Library journey ran separately
and checked restart, resaving a private edit and full-resolution output.
The Home journey passed both with missing weights and with CPU inference.
The Edge UI, accessibility and gallery journeys also passed at `ed9f60e`,
which differs from `aba1701` only in the WebView2 timing assertion.

Use an offline frozen install and a dedicated Cargo target. These commands
exercise the Rust workspace interface and the embedded WebView2 app.
For the inference run, point `WEEDOUT_WEIGHTS` at the verified General Lite
fixture and `ORT_DYLIB_PATH` at the extracted Windows ONNX Runtime 1.26.0 CPU
DLL. Both input hashes matched the pins in the package and runtime scripts.

```sh
pnpm --filter @weedout/desktop build
cargo test --locked -p weedout --features custom-protocol --test import --test retention --test process
cargo test --locked -p weedout --features custom-protocol --test retention desktop_library_journey -- --ignored --exact
pnpm --filter @weedout/desktop exec node tests/home.mjs
pnpm --filter @weedout/desktop exec node tests/home.mjs --inference
```

The Home journey previously checked Save PNG during recovery and looked for
the CPU cleanup stage as a standalone label. It now waits for the button to
be actionable without clicking it and checks the stage in the timing summary.

## Packaged follow-up · 2026-12-14

Both archives in the [package rehearsal](AUDIT.md#local-v011-rehearsal--22)
were built from `87f10a51fceb11287e5346ff15f1f3d4cf3eed10`.
The next revision, `d22d8ac`, added only the audit record.

**Windows.** Both [Home journeys](apps/desktop/tests/home.mjs) at
`d22d8ac` exited zero against a fresh extraction of the hash-verified ZIP.
The extracted directory was named `debug` under a temporary Cargo target
to run the unchanged harness against the release executable. Each run used
a separate temporary profile, generated images, intercepted selection,
DevTools drops and synthetic paste events. Neither touched the shared
clipboard, clipboard history or personal Library.

Both runs passed all nine import combinations, replacement recovery,
missing-model retry, retention and focused search and tag field checks.
For `--inference`, the harness copied cached General Lite after the missing
model check (SHA-256 `5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333`)
and used the packaged CPU runtime. CPU selection, Automatic fallback,
cutout alpha, undo and redo across Home, and reopening the saved cleanup
and feather settings passed. Save PNG was checked for readiness only.

**Ubuntu 26.04.1 under WSL2.** Dependency overlays enabled the
[isolated X11 journey](apps/desktop/tests/linux-input.sh) with Xvfb and JWM.
At `94ef1e1` the drop prompt failed twice with Library search focused.
After the fix at `87f10a5`, the packaged run passed Home drop and paste,
private replacement and close guards, one Library entry per gesture,
JPEG-only and WebP-only paste, rejected inputs, picker and retention.
Text paste and image drop passed with search and tags focused.

GTK picker assertions and intermittent WebKit web process crashes during
separate shutdown checks remain open. X11 input results do not establish
clean shutdown, Wayland or clean Ubuntu 24.04 support. Windows physical
picker, Explorer drag and system clipboard formats still need a private
desktop session. Keep #10 open pending those checks or disposition.
