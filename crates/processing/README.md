# Offline CPU cutouts

Run `cargo test --locked -p weedout-processing` from the workspace root.
After the crates are cached, add `--offline`. The default checks need no
runtime library, model, GPU or private image.

## General, Lite and Portrait on Windows x64

Use the required files from the [catalog](../setup/src/lib.rs). Set
`WEEDOUT_WEIGHTS` to Lite, `WEEDOUT_GENERAL` to General and `WEEDOUT_INPUT` to
a synthetic RGB PNG. For CPU, set `ORT_DYLIB_PATH` as below and supply independent
full-resolution Standard PNGs in `WEEDOUT_EXPECTED` (Lite) and
`WEEDOUT_GENERAL_EXPECTED` (General). The Portrait test needs only Lite and
Portrait. Set `WEEDOUT_PORTRAIT` to the Portrait weights, `WEEDOUT_INPUT`
to a synthetic headshot and `WEEDOUT_PORTRAIT_EXPECTED` to the full-size
Standard PNG from the previous engine. The repair check uses General and
Portrait. For CUDA, supply all three models and set `WEEDOUT_CUDA_DIR` to the
verified acceleration directory. Run these tests in separate processes.

```powershell
cargo test --locked --offline -p weedout-application --test segmenters standard_switches -- --ignored
cargo test --locked --offline -p weedout-setup --test portrait -- --ignored
cargo test --locked --offline -p weedout-application --test segmenters portrait_only -- --ignored
cargo test --locked --offline -p weedout-application --test segmenters automatic_runs -- --ignored
```

### Portrait reference for #27

The 901 × 1281 synthetic headshot uses integer pixel coordinates. For each
row below, fill the interior of each ellipse with the given RGB value.
Use the first matching row, excluding ellipse boundaries. The tuples are
(center x, center y, horizontal radius, vertical radius).

| Ellipses | RGB |
| --- | --- |
| (450, 1300, 465, 360) | 45, 82, 119 |
| (352, 490, 22, 17), (548, 490, 22, 17) | 35, 32, 30 |
| (450, 652, 65, 12) | 156, 62, 58 |
| (360, 279, 160, 84), (578, 278, 115, 135) | 40, 29, 22 |
| (450, 505, 214, 297), (450, 831, 113, 200) | 223, 161, 123 |
| (450, 483, 262, 362) | 40, 29, 22 |
| Background | 175, 155 + floor(y / 15), 206 |

The previous Rust engine (6f0e3fa) ran `remove_background` with Portrait
and ONNX Runtime 1.26 on CPU. Its full-resolution Standard RGBA PNG
(image 0.25.10) has SHA-256
`6962d81d54920cc19cad85c6edc6f832fa07abb5144493fc599da0a9bb31247c`.

On Windows x64, Portrait alone matched every reference RGBA byte on CPU
and in Automatic with the missing NVIDIA acceleration reason. After
switching to Lite and back, corrupting the temporary Portrait file left
the result intact and Lite still ran. Automatic on a GeForce RTX 5070 Ti
returned full-size, nonempty masks on CUDA for General → Lite → Portrait.
The exact comparison covered CPU inference only. The offline repair test
rejected General despite its identical size and accepted Portrait.

### Windows verification for #26

On a Ryzen 7 5700X with ONNX Runtime 1.26, CPU only and Automatic with
an empty acceleration directory matched every Standard RGBA byte from
the previous Rust engine (6f0e3fa) through Lite → General → Lite. The
fallback reported missing NVIDIA acceleration. A corrupt replacement of
the temporary Lite file failed verification. On a GeForce RTX 5070 Ti,
Automatic ran General → Lite with CUDA graph assignments and full-size
masks. The exact pixel comparison covered CPU only.

The synthetic RGB image was 1281 × 769. At integer coordinates inside
a circle of radius 280 centered at (640, 384), excluding the boundary,
use (215, 55, floor(x / 9)). Elsewhere use (floor(x / 8), 180, floor(y / 4)).

## Real-model check

Obtain these separately and keep both outside the checkout.

- Use the CPU library from [ONNX Runtime 1.26.0](https://github.com/microsoft/onnxruntime/releases/tag/v1.26.0).
  On Windows x64, extract the win-x64 archive and select `lib/onnxruntime.dll`.
- Use `BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx` from the
  [rembg release](https://github.com/danielgatis/rembg/releases/tag/v0.0.0).
  The loader checks 224005088 bytes and SHA-256
  `5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333`
  before passing those bytes to the runtime.

In PowerShell set `ORT_DYLIB_PATH` to the absolute path of the trusted
library. Set `WEEDOUT_WEIGHTS` to the model file and `WEEDOUT_INPUT` to
a JPEG, PNG or WebP photo. With dependencies cached, go offline and run

```powershell
cargo run --locked --offline --release -p weedout-processing --example cutout -- $env:WEEDOUT_WEIGHTS target/cutouts $env:WEEDOUT_INPUT
```

Choose a fresh output folder each time. Append more input paths with distinct
stems to reuse the CPU session. Each PNG retains the oriented source RGB
and uses the predicted Standard mask as alpha. This path explicitly selects
CPU and never attempts GPU acceleration.

For an exact comparison, set `WEEDOUT_EXPECTED` to an independent full-size
RGBA PNG from the same photo, CPU runtime and model with Standard edges,
no edits and a transparent background. Run

```powershell
cargo test --locked --offline --release -p weedout-processing --test offline -- --ignored
```

The check compares dimensions and every decoded alpha byte. Keep the photo
and expected PNG outside the checkout.

## Integration and provenance

`decode` applies source orientation and returns RGB8. Keep a
`CpuSegmenter::load` result and call `segment(&photo)` for each input.
Pass `mask.width()`, `mask.height()` and `mask.into_raw()` to the editing
crate's `Document::from_alpha`. The crates are independent.

Adapted Matheus Costa's Rust photo decoding, fixed-point Lanczos resampling,
BiRefNet preprocessing, CPU session and mask conversion, plus the offline
error and reference checks. The model identity comes from the same
verified catalog. This crate includes closed-form CPU Alpha Matting and
ViTMatte inference. Model downloads and GPU setup live in separate crates. Confirm reuse and redistribution rights
for code, models and runtime separately before release.
