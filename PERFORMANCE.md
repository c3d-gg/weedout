# Offline editing workflow

Windows x64, 2026-12-13. Measured integration `64386f1` against the historical
GPUI engine at `6f0e3fa`. Ryzen 7 5700X, RTX 5070 Ti, driver 621.47,
Rust 1.100.1 MSVC, ONNX Runtime 1.26.0. This checks Lite with Standard edges
and full-size transparent PNGs. It makes no claims about other models, edge
modes, photographic quality, other systems or the final release.

## Repeating the comparison

Use disposable directories, locally cached dependencies and verified copies
of the model, CPU runtime and [33 acceleration files](crates/acceleration/src/cuda.json).
Use a fresh directory for each output. Never point setup or repair at installed
files. SHA-256 identities for this comparison are

| File | SHA-256 |
| --- | --- |
| Lite | `5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333` |
| CPU DLL | `b2ba7ca16e0e4fe71ad5148744ab885a2f5809e52a0c3de4d9ba3853a03977f9` |
| GPU DLL | `c233af066f77141cb68a37bcc048b48c72b6f2927421593b9afd683ff59a18d9` |

Use the synthetic #2 corpus. The local comparison kit at `b8a0f04` contains
the Pillow 13 generator, RGB and device-specific alpha hashes, release drivers
and desktop automation. These stay outside the source export. With access
to that archive, extract the kit and reference sources into scratch, follow
its release build instructions with offline dependencies, and use the paired
runner with `MATCH_VERIFY=1` so both CUDA processes verify their runtime.
Use Python 3.12, psutil 7.2.2 and pywin32 312. Check each input RGB digest
and each output size, source RGB (even behind transparent pixels) and alpha
digest. Cross-device comparisons are invalid.

For a standalone repeat, supply four synthetic RGB PNGs and independent
transparent RGBA8 reference exports of the same names from the same device.
The original cases are small.png (256 × 192), large.png (4096 × 3072),
fine.png (1024 × 768) and translucent.png (800 × 600). They show a vase
on stripes, with fine stems and translucent fill in the last two variants.
Keep the center of large opaque. Different fixtures give different timings.
Set absolute paths for `WEEDOUT_INPUTS`, `WEEDOUT_REFERENCE` (the matching
export directory), `WEEDOUT_WEIGHTS` and `WEEDOUT_CUDA_DIR`. Set
`ORT_DYLIB_PATH` to the CPU DLL for CPU and unset it for CUDA. Set
`WEEDOUT_DEVICE` to `cpu` or `cuda`. Run from the checkout root.

```powershell
cargo test --release --offline --locked -p weedout-application --test workflow -- --ignored --nocapture
```

This opt-in regression test checks a full erase, undo, redo and file export
in addition to warm timings. It does extra verification between cases. Use
the paired drivers for the timing comparison. Each fresh process primes once
on small, then reuses the processor on the four cases in order. Reject fallback.
Time decoded input through mask adoption, excluding previews. Time full-size
render and PNG encoding into memory separately, excluding disk. Alternate
which build runs first. Compare medians per case against the 5% slowdown
limit. Keep prime, picker and disk times out of both comparisons.

## Desktop procedure

Build with `pnpm install --offline --frozen-lockfile`, `pnpm -r build` and
`cargo build --offline --release --locked -p weedout --features custom-protocol`.
Stage the executable beside the verified [portable CPU runtime](PACKAGING.md).
For each process create a new root with distinct `WEBVIEW2_USER_DATA_FOLDER`,
`WEEDOUT_LIBRARY_DIR`, `WEEDOUT_WINDOW_DIR`, `WEEDOUT_MODEL_DIR` and
`WEEDOUT_OUTPUT`. Use the scratch Lite and CUDA files above. Keep preload
and retention off. Disable WebView background networking, map external DNS
to failure and set HTTPS_PROXY to a closed loopback port. No host network
disconnect, downloads, clipboard or personal data are needed.

1. Attach Playwright to the new WebView2 via its ephemeral debugging port.
   Measure spawn to visible Open photo plus two animation callbacks. This
   includes attachment, uses a cold process and leaves OS file caches warm.
2. Sample process and recursive child working sets and GPU Process Memory
   dedicated bytes by PID about every 100 ms. At 30 seconds after readiness,
   also sum Windows WorkingSetPrivateSize. Shared pages can count repeatedly
   in the total. Brief peaks can fall between samples.
3. Import large via Open photo, remove the background on Automatic and
   require CUDA. Zoom to 125%. Exercise pan, alternating wheel zoom, divider
   drag and erase for ten seconds each. Check the divider reaches 100%
   original, fit before painting and verify center alpha after erase and undo.
4. Replace the moving stroke with a radius-20 hard dab at (2048, 1536).
   Undo, redo and save to a new path through the app's own native dialog.
   Require one 4096 × 3072 RGBA8 PNG. Check all source RGB bytes and the
   reference alpha with only pixel centers within radius 20 set to zero.
