# Optional NVIDIA acceleration

CPU processing needs only the [CPU runtime and model](../processing/README.md).
**CPU only** skips CUDA. **Automatic** can use an existing verified runtime
on Windows x64 and falls back to CPU if CUDA is missing or fails. Weedout
cannot install or repair NVIDIA components while [terms remain unresolved](../../THIRD_PARTY.md#optional-windows-x64-acceleration).
Removing these files in Settings → Models cannot be undone in Weedout.

The hardware check looks for a compatible primary NVIDIA GPU (compute
capability 7.5 through 12.1) and driver 576.02 or newer. Verification checks
the sizes and SHA-256 hashes of every DLL and notice in the
[manifest](src/cuda.json) under the local data directory's `cuda12-v1`
folder or an absolute `WEEDOUT_CUDA_DIR` override. A system CUDA install
alone does not satisfy these checks. Restart with Automatic selected if
the CPU runtime is already loaded. Check the device reported during processing.

## Separate Windows checks

Use release builds. Set `WEEDOUT_WEIGHTS` and `ORT_DYLIB_PATH` as in the
[real-model check](../processing/README.md#real-model-check). For the hardware test
set `WEEDOUT_CUDA_DIR` to an existing verified directory and `WEEDOUT_INPUTS`
to a folder with small.png, large.png, fine.png and translucent.png.
Set `WEEDOUT_OUTPUT` to a fresh absolute path under a disposable directory.

```powershell
cargo test --locked --release -p weedout-application --test cpu -- --ignored
cargo test --locked --release -p weedout-application --test hardware -- --ignored
```

The CPU test uses an absent acceleration directory. The hardware test requires
actual CUDA graph assignments and removes the test weights after preload.
The default offline suite simulates inference failure and checks CPU retry.
It does not establish hardware coverage.
