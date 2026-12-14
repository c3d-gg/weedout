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

### Portrait reference fixture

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

### General and Lite reference fixture

The synthetic RGB image is 1281 × 769. At integer coordinates inside
a circle of radius 280 centered at (640, 384), excluding the boundary,
use (215, 55, floor(x / 9)). Elsewhere use (floor(x / 8), 180, floor(y / 4)).

## Real-model check

Obtain these separately and keep both outside the checkout.

- Use the CPU library from [ONNX Runtime 1.26.0](https://github.com/microsoft/onnxruntime/releases/tag/v1.26.0).
  On Windows x64, use `lib/onnxruntime.dll` from the win-x64 archive.
  On Ubuntu amd64, use `lib/libonnxruntime.so.1.26.0` from the linux-x64 archive.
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
ViTMatte inference. Model downloads and GPU file verification live in separate crates. Confirm reuse and redistribution rights
for code, models and runtime separately before release.
