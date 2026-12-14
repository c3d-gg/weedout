# Testing Weedout

Run commands from the repository root after [setup](development.md).
Use synthetic images, a temporary Library and disposable profiles. Keep
automation away from your personal Library, clipboard and clipboard history.

## Everyday checks

Start with the smallest test that reproduces the behavior.

| Change | Focused check |
| --- | --- |
| TypeScript and Svelte imports, including erased type imports and cycles | `pnpm boundaries` |
| Viewport geometry | `pnpm --filter @weedout/viewport check` |
| Session state, saves and stale results | `cargo test --locked -p weedout-application` |
| Mask adjustments and replay | `cargo test --locked -p weedout-editing` |
| Image decoding and processing | `cargo test --locked -p weedout-processing` |
| Desktop interactions | [Browser suite](#browser-suite) |

Before submitting code, run the same formatting and workspace checks as
[contributor CI](../.github/workflows/check.yml).

```sh
cargo fmt --all -- --check
pnpm check
```

`pnpm check` tests the import rules, runs package checks and frontend builds,
then runs the locked Rust workspace tests. These use generated inputs.
You don't need a model, ONNX Runtime, GPU, account or interactive desktop.
Check [the source inventory](development.md#source-inventory) separately.

## Browser suite

```sh
pnpm --filter @weedout/desktop test:ui
```

The suite builds the production frontend and starts a temporary loopback
Vite preview. It uses installed Edge headlessly. Set `UI_BROWSER=chrome`
to use an installed Chrome instead. It checks keyboard focus, reduced motion,
comparison and brush controls at several display scales, plus setup, Library,
export and update flows. Simulated Tauri commands let it exercise errors and
retry without accessing the clipboard, downloading weights or running inference.

## Windows desktop checks

Use an interactive Windows x64 session with WebView2. Finish `pnpm check`
first because Cargo tests can replace the embedded executable with a build
that expects a development server. Run `pnpm smoke` to build it again.
The smoke test checks launch text via Windows UI Automation using a fresh
profile with GPU acceleration and external hostname resolution disabled.

Run only the checks relevant to your change after smoke.

```powershell
pnpm --filter @weedout/desktop exec node tests/home.mjs
pnpm --filter @weedout/desktop exec node tests/models.mjs
pnpm --filter @weedout/desktop exec node tests/window.mjs
cargo test --locked -p weedout --features custom-protocol --test retention desktop_library_journey -- --ignored
```

- **Home** simulates picker input, drag and paste, then checks resume,
  preview dimensions and recovery from missing weights.
- **Models** checks offline status, failed repair and confirmed removal.
- **Window** checks [placement and restart behavior](../apps/desktop/README.md#windows-header-and-placement).
- **Retention** exercises [Library recovery](../apps/desktop/README.md#retention-and-recovery)
  and checks saved pixels after a disconnect and retry.

These tests use isolated profiles. Check physical input, display changes
and platform file pickers separately on a test desktop.

## Native export and input

- On Windows, `cargo test --locked -p weedout --test save -- --ignored`
  drives the native save dialog and checks both overwrite decisions.
  `cargo test --locked -p weedout --test clipboard -- --ignored` requires
  permission to create a separate window station and desktop. If isolation
  fails, leave this check skipped.
- On Linux, `cargo test --locked -p weedout --test destination --test clipboard_png`
  checks Zenity decisions and clipboard PNGs with simulated desktop services.
  For a trusted extracted package, follow the [isolated Ubuntu input procedure](../apps/desktop/README.md#ubuntu-native-input).

## Real models and hardware

These tests are opt-in. Run named tests individually with the listed
prerequisites. Use absolute paths to verified assets outside the checkout.
For CPU inference set `ORT_DYLIB_PATH` to the [trusted runtime](../crates/processing/README.md#real-model-check).

After `pnpm smoke` on Windows, append **one** flag to the corresponding
desktop command above. Each test uses temporary copies of the model files.

| Script and flag | Required input | Coverage |
| --- | --- | --- |
| `home.mjs --inference` | `WEEDOUT_WEIGHTS` (Lite) | Retry after installation and replace a photo during processing |
| `models.mjs --offline-switch` | `WEEDOUT_WEIGHTS` (Lite) | Checks missing alternatives and Undo while Lite is installed, then removes Lite and switches edge modes using cached segmentation. |
| `models.mjs --offline-general` | `WEEDOUT_GENERAL` | General alone |
| `models.mjs --offline-portrait` | `WEEDOUT_PORTRAIT` | Portrait alone and repair after corruption |
| `models.mjs --download` | Network access for a real download | Cancellation, retry, verification and offline inference after restart |

Set `WEEDOUT_MATTE` to verified ViTMatte weights to extend the Home and
offline-switch checks. For application-level edge tests, run
`cargo test --locked -p weedout-application --test refine all_edges -- --ignored`
with those weights. For real CPU cutouts, set `WEEDOUT_MODEL_DIR` to a
folder with Lite and ViTMatte, `WEEDOUT_FIXTURES` to a folder containing
`fine.png` and `translucent.png`, then run
`cargo test --locked -p weedout-application --test refine real_edges -- --ignored`.

For deeper verification, see the [segmenter comparisons](../crates/processing/README.md),
[NVIDIA hardware checks](../crates/acceleration/README.md#separate-windows-checks),
[engine parity](release/verification.md#engine-parity),
[performance measurements](release/verification.md#performance)
and [package rehearsal](release/README.md#build-and-rehearse-locally).
Report which devices actually ran and any coverage you skipped.

## Reusing build artifacts

Cargo reuses dependencies in `target/`. For sequential checks across
worktrees, set `CARGO_TARGET_DIR` to a shared absolute path. Use separate
targets for concurrent builds that launch binaries. Check `target/package/`
before cleaning because it can contain portable builds, models and test data.
On Windows, after `cargo fetch --locked --target x86_64-pc-windows-msvc`,
set `$env:CARGO_NET_OFFLINE = 'true'` to run Cargo without downloads.
