# Processing and editor parity · #37

Local checks on 2026-12-13 against the application at `7695ed7`.
The engine matrix and packaged journeys have different coverage.
[Performance acceptance](PERFORMANCE.md), independent reviews and
[release gates](RELEASE.md) remain separate.

## Reproduce the engine matrix

From the workspace root use PowerShell 7.4+, Rust 1.100.1 MSVC, cached
dependencies for both workspaces and Windows x64 ONNX Runtime 1.26.0.
Point `WEEDOUT_MODEL_DIR` at scratch copies of all four [catalog](crates/setup/src/lib.rs)
models. Set `ORT_DYLIB_PATH` to the trusted CPU DLL and `WEEDOUT_CUDA_DIR`
to a [verified CUDA directory](crates/acceleration/src/cuda.json).
See [runtime hashes](PERFORMANCE.md). Use absolute paths. Set
`$history` to a local historical Git repository containing
`6f0e3faa8f50397fe8acb52c6731038aceaa6255` and `$scratch` to an empty
directory outside either checkout. The historical objects are not distributed
here. No model download, app launch or access to an existing Library is needed.

```powershell
pwsh -NoProfile -File scripts/parity/run.ps1 -History $history -Scratch "$scratch/cpu" -Device cpu
pwsh -NoProfile -File scripts/parity/run.ps1 -History $history -Scratch "$scratch/cuda" -Device cuda
```

The [runner](scripts/parity/run.ps1) archives only the historical processing
and setup crates plus lockfile into scratch. Its [example](scripts/parity/reference.rs)
draws the 901 × 1281 [Portrait headshot](crates/processing/README.md),
a version with two-pixel hair strands and a version with a translucent band.
The first CPU Portrait Standard PNG reproduced the published SHA-256
`6962d81d54920cc19cad85c6edc6f832fa07abb5144493fc599da0a9bb31247c`.
The old engine inputs RGB. For the band, cap reference alpha at source
opacity and restore source RGB where source alpha is zero. A denser trial
with ten long strands per side hit the historical solver’s 1,500-iteration
limit on Portrait. The final fixture uses three shorter strands per side.
Solver limits stayed unchanged.

Each device produces its own references. Automatic with missing acceleration
uses CPU references. The [application tests](crates/application/tests/parity.rs)
require the requested segmenter and actual segmentation and matting devices,
then check decoded full-size exports. Standard, Decontaminate and ViTMatte
require exact RGBA. For Alpha Matting, #30 permits peak alpha error 2 and
peak composite error 3, with mean absolute error ≤0.1 separately for alpha,
black and white on the 0–255 scale. Each composite uses nearest-integer
source-over RGB. Every mode checks source opacity and exact original RGB
at zero output alpha.

## Engine results

Windows 11 x64, Ryzen 7 5700X, GeForce RTX 5070 Ti, driver 621.47, release
builds. Each cell counts fixtures matching the reference for one device.
All measured alpha and composite errors were zero.

| Segmenter | Standard | Decontaminate | Alpha Matting | ViTMatte |
| --- | --- | --- | --- | --- |
| Portrait | 3 | 3 | 3 | 3 |
| Lite | 3 | 3 | 3 | 3 |
| General | 3 | 3 | 3 | 3 |

CPU, CUDA and Automatic with missing acceleration each passed all 36 exports.
Fallback showed “NVIDIA acceleration is not installed.” for segmentation
and ViTMatte. A second CUDA run also matched. All 36 edge changes per run
reported cached segmentation with zero elapsed time. Cleanup and closed-form
matting ran on CPU. Each saved ViTMatte project reopened in a fresh process
with model, acceleration and runtime paths missing. All nine per run retained
the segmenter, segmentation device and matte mode and reproduced every RGBA
byte. Reopen showed no new inference run. Fallback retained its device
category without the original reason in that build. The revised offline
test requires the specific known cause for newly saved projects.

Observed ranges in ms under concurrent load, rounded. Warm segmentation
uses the second and third image per model. Other columns include first
use. Export includes full-size rendering, encoding and disk. The logs
include preparation in the initial segmentation and identify cached stages.

| Run | Warm segmentation | Alpha Matting | ViTMatte | Uncached cleanup | PNG |
| --- | ---: | ---: | ---: | ---: | ---: |
| CPU | 7432–17229 | 165–470 | 2612–3751 | 96–172 | 9–63 |
| Automatic fallback | 8833–22873 | 166–406 | 2500–4543 | 98–168 | 8–161 |
| CUDA first run | 598–2421 | 210–712 | 194–1297 | 126–273 | 12–61 |
| CUDA repeat | 287–1102 | 170–593 | 142–2111 | 99–206 | 9–35 |

Historical warm segmentation ranged from 8058 to 20964 ms on CPU and
286 to 458 ms on the CUDA repeat. Run order and concurrent workloads
varied. The historical export timer covers PNG writes after rendering,
so it cannot establish the #15 export delta.

The [switch probe](scripts/parity/memory.ps1) cycles Portrait → Lite →
General twice on one headshot. Each segmentation starts with Decontaminate,
then selects Alpha Matting, ViTMatte and Decontaminate again. Undo and redo
traversed all 24 states. During undo, 18 distinct non-source foreground
buffers remained accessible, totaling 62,325,774 RGB bytes (59.4 MiB).
This excludes masks, source pixels and inference allocations. Repeating
the same cleanup reused its buffer within each segmentation. Additional
reprocessing could still grow undo memory in that build. Across 101 observations in 105 s
on CUDA, the test process reached a 3475 MiB peak working set. The
highest valid per-process dedicated GPU sample was 3919 MiB. Sampling
roughly once a second can miss short GPU peaks.

After the review fixes, the CUDA switch test verified RGB and mask hashes
through all 24 states in both directions. It ran in 81.93 s with 79 samples,
a 3438 MiB peak working set and 3547 MiB maximum sampled dedicated GPU
memory. CPU parity ran concurrently. The editor now releases inactive
foregrounds and [bounds segmentation history](crates/editing/README.md).
Allocation addresses can be reused after eviction, so the test compares
pixels instead of inferring live memory from distinct pointers.

## Packaged Windows release · 7695ed7

Windows 11 Pro x64, Node 24.19.0, pnpm 11.20.0. Offline frozen install,
workspace build and `node scripts/package.mjs` with cached inputs produced ZIP
SHA-256 `0d15f7bc1522aad08681b3d9807e934de4f27a49cc27fb8d318c415e695bd8ca`.
Installed smoke, window controls and isolated restarts passed. Use fresh
window, model, empty CUDA, Library and WebView2 directories as in
[the desktop procedure](PERFORMANCE.md). Drive only the extracted app’s
WebView and its native save dialogs. External WebView DNS was blocked.

- A 640 × 400 orange canvas with a navy disk of radius 150 at (320, 200)
  opened privately. Automatic Lite reported missing NVIDIA acceleration
  and CPU fallback. Discard private changes, enable Library, then run Lite
  CPU only. All four edges worked with cached segmentation on changes.
- A separate CPU-only pass exported the same disk at 640 × 400 for
  **12/12** combinations. For Lite, General and Portrait, export
  Decontaminate → Standard → Alpha Matting → ViTMatte. All nine edge
  changes reported cached segmentation. Standard and Decontaminate
  matched in alpha and hidden RGB for each model. Cleanup changed 5396,
  5756 and 7272 RGB pixels respectively. With weights absent, Portrait
  ViTMatte reopened with identical RGBA, SHA-256
  `dd31c4df52e6020742e757bcd1a7aad94cb8ff301c624d596a7b401179d0e93c`.
  This disk checks UI and export consistency. The historical comparisons
  above use separate fixtures.
- Mask center gray went 254 → 0 on erase → 254 on Reset Mask → 0 on undo
  → 254 on redo. Undo, Restore and undo produced 0 → 255 → 0. Black,
  white and custom green previews yielded identical transparent exports
  with hidden navy at the center. A solid white export was opaque.
- Canceling General kept Lite. Confirmed General → Portrait → Lite and
  three undos restored the erased pixels. Restart with missing weights
  showed private mode and one saved project. Reopen and native export
  matched the first decoded RGBA SHA-256
  `7222219c874cc714e27e2840b761a9a485997611b155c22a1e72f6787c87f9f7`.
- Corrupt scratch Lite left Save available and exposed Repair. Replacing
  it offline and rescanning preserved the prior export. Retry succeeded.
  A second erase drag, Restore at diameter 65 and hardness 79, Feather 1
  and Save from Mask matched after another weightless restart, SHA-256
  `9f7e0fb7ac48f0bea60066ccb387f653d31c9e4d29902286c7f9c1a5b12ac58a`.
- The setup test suite with scratch General and Portrait passed nine cases,
  including cancellation before transfer, interrupted and invalid transfers,
  same-size substitution rejection and verified repair. Live downloads,
  mid-transfer network cancellation and online Repair were skipped.

Spawn through Home detection took 922 and 1322 ms. At about 5 s the seven
processes totaled 351 MiB working set and 262 MiB private bytes. Summed
working sets peaked at 6544 and 5439 MiB with roughly 200 ms sampling
(shared pages can count repeatedly). The existing Windows idle exception
applies. In one 10 s pass each, p95 event-to-animation-callback latency was
14.3 ms pan, 33.9 wheel, 16.2 divider and 16.6 erase. Keyboard zoom/pan p95
was 11.4–16.6 ms over 24 cycles and undo/redo 45.5/42.9 ms over eight pairs.
Wheel and undo/redo exceeded one 60 Hz frame. These are unpaired observations.
Physical presentation, mixed DPI, preview transfer cost, packaged CUDA and
the #15 matched warm inference/export 5% gate remain unverified here.

## Packaged Ubuntu debug · 7695ed7

Ubuntu 26.04.1 amd64 WSL2, Xvfb, GTK 3.24.52 and WebKitGTK 2.52.6.
Use an LF export (`git -c core.autocrlf=false archive`), matching built
frontend, cached Linux runtime and models, offline Cargo and
`node scripts/package.mjs --debug`. Archive SHA-256
`9b4a939795ca10fe262a2e1282a1d8ea45f1aa5a44173e44177fc86182236455`.
Installed smoke and [isolated X11 checks](apps/desktop/tests/linux-input.sh)
passed. Use their private network, display, D-Bus, HOME and XDG pattern
with scratch storage. GTK intermittently logged picker assertions, although
imports succeeded.

- Open a 384 × 256 orange image with a 192 × 192 navy square at (96, 32).
  Automatic showed “This build has no GPU backend.” Lite and General
  completed all four modes with cached segmentation on edge changes.
  Portrait retained Standard and offered Decontaminate when Alpha Matting
  rejected the square’s missing foreground/background trimap.
  A 384 × 256 oval portrait with dark hair, tan face and navy shoulders
  on pale blue completed all four Portrait modes. Together the two inputs
  covered all 12 combinations through visible controls and stage messages.
  Portrait reported 73,522 ms segmentation, 1,013 ms Alpha Matting and
  9,192 ms ViTMatte with cached segmentation on edge changes. Its main
  process reached 7,257,996 KiB peak resident memory, excluding WebKit
  subprocesses. These debug observations do not establish #15 performance.
- In Lite, zoom, fit, erase in Mask, reset, undo, switch to Photo and try
  checkerboard, white, black and a custom preview. Save a transparent PNG,
  restart with missing models and export the Library entry again. All
  decoded bytes matched, including a transparent center. Intermediate
  reset and preview colors were not independently measured.
- Missing Lite showed installation guidance. Making verified weights
  available and retrying on CPU worked without reimport. Discarding the
  private edit left zero Library files. Only Lite was checked for exported
  byte equality after restart. This Ubuntu build has no CUDA backend.
  Ubuntu release, 24.04, Wayland and physical input remain unverified.
