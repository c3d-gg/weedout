# Release verification

Use the [testing guide](../testing.md) for normal changes. Use the checks
below to evaluate a release candidate. Record the revision, input hashes,
hardware, display configuration and any gaps with each result. Previous
runs establish coverage only for the binaries and environments tested.

## Open checks

The [v0.1.1 review](https://github.com/c3d-gg/weedout/issues/52) kept
six issues open pending verification or explicit maintainer decisions.

| Issue | Existing evidence | Still required |
| --- | --- | --- |
| [#10 Imports](https://github.com/c3d-gg/weedout/issues/10) | Windows WebView2 passed JPEG, PNG and WebP via simulated picker, drop and paste. Private X11 input passed after the Library drop fix. | Exercise the real Windows picker, Explorer drag and clipboard formats in a private desktop. Repeat focus, replacement recovery, retention and resume checks. |
| [#25 Windows](https://github.com/c3d-gg/weedout/issues/25) | Packaged Windows controls, restart, malformed settings, simulated missing monitors and guarded close passed. | Check physical dragging, resize, double-click, icon, protected close and placement across real monitor removal, taskbar and scale changes. Check Ubuntu decorations under a window manager. |
| [#22 Installation](https://github.com/c3d-gg/weedout/issues/22) | [Local rehearsals](audit.md) preserved files but Ubuntu WSL X11 showed intermittent WebKit shutdown crashes. | Run [installed acceptance](README.md#required-acceptance-on-each-platform) on clean systems including Ubuntu 24.04 and Wayland. Collect crash traces and trace file access through upgrade and removal. |
| [#15 Performance](https://github.com/c3d-gg/weedout/issues/15) | Windows idle exceeded the target. Some warm inference and export tests missed. Linux remains unmeasured. | Repeat the [benchmarks](#performance) on final builds and investigate misses. |
| [#23 Distribution](https://github.com/c3d-gg/weedout/issues/23) | The [audit](audit.md) records v0.1.0 corrections and v0.1.1 dependency findings. ViTMatte and NVIDIA acquisition are disabled. | Verify private reporting, check notices and review [terms](../../THIRD_PARTY.md) for dependencies, runtimes, model conversions and NVIDIA components. |
| [#24 Release](https://github.com/c3d-gg/weedout/issues/24) | Earlier revisions passed some local checks. The source-level updater test used simulated metadata. | Repeat inventory, contributor CI, installed acceptance, archive and [updater](README.md#update-rehearsal) checks on the exact revision. Rebuild when inputs change. |

The original [import](https://github.com/c3d-gg/weedout/blob/bf20dbff85950fa889767d88405e9aba83581918/IMPORT-CHECKS.md)
and [window](https://github.com/c3d-gg/weedout/blob/bf20dbff85950fa889767d88405e9aba83581918/WINDOW-CHECKS.md)
reports include per-revision test commands and coverage.

## Engine parity

This optional comparison needs historical source and model weights.
Ordinary builds and contributor checks work without either.

From the workspace root use PowerShell 7.4+, Rust 1.100.1 MSVC, cached
dependencies for both workspaces and Windows x64 ONNX Runtime 1.26.0.
Point `WEEDOUT_MODEL_DIR` at scratch copies of all four [catalog](../../crates/setup/src/lib.rs)
models. Set `ORT_DYLIB_PATH` to the trusted CPU DLL and `WEEDOUT_CUDA_DIR`
to a [verified CUDA directory](../../crates/acceleration/src/cuda.json).
See [runtime hashes](#performance). Use absolute paths. Set
`$history` to a local historical Git repository containing
`6f0e3faa8f50397fe8acb52c6731038aceaa6255` and `$scratch` to an empty
directory outside either checkout. The historical objects are not distributed
here. No model download, app launch or access to an existing Library is needed.

```powershell
pwsh -NoProfile -File scripts/parity/run.ps1 -History $history -Scratch "$scratch/cpu" -Device cpu
pwsh -NoProfile -File scripts/parity/run.ps1 -History $history -Scratch "$scratch/cuda" -Device cuda
```

The [runner](../../scripts/parity/run.ps1) archives only the historical processing
and setup crates plus lockfile into scratch. Its [example](../../scripts/parity/reference.rs)
draws the 901 × 1281 [Portrait headshot](../../crates/processing/README.md),
a version with two-pixel hair strands and a version with a translucent band.
The runner compares each export with the matching historical result.

Each device produces its own references. Automatic with missing acceleration
uses CPU references. The [application tests](../../crates/application/tests/parity.rs)
require the requested segmenter and actual segmentation and matting devices,
then check decoded full-size exports. Standard, Decontaminate and ViTMatte
require exact RGBA. For Alpha Matting, #30 permits peak alpha error 2 and
peak composite error 3, with mean absolute error ≤0.1 separately for alpha,
black and white on the 0–255 scale. Each composite uses nearest-integer
source-over RGB. Every mode checks source opacity and exact original RGB
at zero output alpha.

The [original parity report](https://github.com/c3d-gg/weedout/blob/bf20dbff85950fa889767d88405e9aba83581918/PARITY.md)
records CPU, CUDA and fallback results for all 36 exports per run and
separate Windows and Ubuntu editor checks at `7695ed7`.

## Performance

Use Lite with Standard edges and transparent PNGs. Compare to GPUI
`6f0e3fa` on the same hardware. Windows startup and memory exceptions
covered v0.1.0 only. For each miss, investigate and record the cause
or an explicit maintainer decision.

- **Startup** — Less than 500 ms added time to Home with fresh profiles.
  Pair equivalent readiness markers and record cache state before claiming
  a cold launch.
- **Idle** — Less than 200 MiB added summed RSS at 30 seconds. Report
  private working set separately. The rebuilt Windows candidate exceeded
  the limit in all three runs (+301.9 MiB median in an unpaired comparison).
- **Warm inference and PNG encoding** — At most 5% slower per case on
  CPU and CUDA. Check both change between medians and median within-pair
  change. Investigate individual misses separately.
- **Interaction** — Verify 60 Hz with physical input and presented frames.
  Animation callbacks alone cannot establish this.

See the [measurement record](https://github.com/c3d-gg/weedout/blob/bf20dbff85950fa889767d88405e9aba83581918/PERFORMANCE.md)
for prior samples, quiet-pair criteria and the external comparison kit.
Recheck the 5.48% small CUDA miss, other warm and export outliers, and
the 7503 ms desktop cutout. Keep desktop results separate from engine
timings. Earlier GPUI desktop measurements covered only Home and idle.

Use disposable directories, locally cached dependencies and verified copies
of the model, CPU runtime and [33 acceleration files](../../crates/acceleration/src/cuda.json).
Use a fresh directory for each output. Never point setup or repair at installed
files. SHA-256 identities for this comparison are

| File | SHA-256 |
| --- | --- |
| Lite | `5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333` |
| CPU DLL | `b2ba7ca16e0e4fe71ad5148744ab885a2f5809e52a0c3de4d9ba3853a03977f9` |
| GPU DLL | `c233af066f77141cb68a37bcc048b48c72b6f2927421593b9afd683ff59a18d9` |

For matched comparisons, use the synthetic #2 corpus. The local comparison kit at `b8a0f04` contains
the Pillow 13 generator, RGB and device-specific alpha hashes, release drivers
and desktop automation. These stay outside the source export. With access
to that archive, extract the kit and reference sources into scratch, follow
its release build instructions with offline dependencies, and use the paired
runner with `MATCH_VERIFY=1` so both CUDA processes verify their runtime.
Use Python 3.12, psutil 7.2.2 and pywin32 312. Check each input RGB digest
and each output size, source RGB (even behind transparent pixels) and alpha
digest. Cross-device comparisons are invalid.

### Standalone regression test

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
in addition to warm timings. Its warm timer includes default cleanup.
It then switches to Standard outside both timers, using cached segmentation.
It does extra verification between cases.

### Paired engine comparison

Use the external kit for the timing comparison. Each fresh process primes once
on small, then reuses the processor on the four cases in order. Reject fallback.
Time decoded input through mask adoption, excluding previews. Time full-size
render and PNG encoding into memory separately, excluding disk. Alternate
which build runs first. Compare medians per case against the 5% slowdown
limit. Keep prime, picker and disk times out of both comparisons.

### Desktop procedure

Build with `pnpm install --offline --frozen-lockfile`, `pnpm -r build` and
`cargo build --offline --release --locked -p weedout --features custom-protocol`.
Stage the executable beside the verified [portable CPU runtime](README.md#build-and-rehearse-locally).
For each process create a new root with distinct `WEBVIEW2_USER_DATA_FOLDER`,
`WEEDOUT_LIBRARY_DIR`, `WEEDOUT_WINDOW_DIR`, `WEEDOUT_MODEL_DIR` and
`WEEDOUT_OUTPUT`. Use the scratch Lite and CUDA files above. Keep preload
and retention off. Disable WebView background networking, map external DNS
to failure and set HTTPS_PROXY to a closed loopback port. No host network
disconnect, downloads, clipboard or personal data are needed.

1. Attach Playwright to the new WebView2 via its ephemeral debugging port.
   Measure spawn to visible Select image plus two animation callbacks. This
   includes attachment, uses a fresh process and leaves OS caches uncontrolled.
2. Sample process and recursive child working sets and GPU Process Memory
   dedicated bytes by PID about every 100 ms. At 30 seconds after readiness,
   also sum Windows WorkingSetPrivateSize. Shared pages can count repeatedly
   in the total. Brief peaks can fall between samples.
3. Import large via Select image, remove the background on Automatic and
   require CUDA. Zoom to 125%. Exercise pan, alternating wheel zoom and divider
   drag for ten seconds each. Check the divider reaches 100% original.
4. Fit, select Erase, set Diameter to 40 source pixels and Hardness to 100%.
   Fit again and read the new canvas bounds before the ten-second erase.
   Verify center alpha after erase and undo.
   Replace the moving stroke with a radius-20 hard dab at (2048, 1536).
   Undo, redo and save to a new path through the app's own native dialog.
   Require one 4096 × 3072 RGBA8 PNG. Check all source RGB bytes and the
   reference alpha with only pixel centers within radius 20 set to zero.
