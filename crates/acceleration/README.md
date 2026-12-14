# Optional NVIDIA setup

CPU processing needs only the [CPU runtime and model](../processing/README.md).
For GPU acceleration, use Windows x64 with a compatible primary NVIDIA GPU
(compute capability 7.5 through 12.1) and driver 576.02 or newer.
Open Settings → General and choose Install NVIDIA acceleration.
Review the CUDA and cuDNN agreements. Only “Accept both and download”
starts a transfer. Repair and Retry require the same choice each time.
In the tour or offline setup, checking NVIDIA acceleration displays both
agreements and changes the single batch action to “Accept both and download”.
This also applies when retrying unfinished NVIDIA downloads. Uncheck NVIDIA
to download the other items without accepting. Cancel before acceptance to stay offline. During setup, Cancel download
stops at the next progress check, which can take time during a network
read or verification. Previously verified files can be reused. Select Automatic
and restart after setup. ONNX Runtime selects one DLL per process, so switching
from a loaded CPU runtime to CUDA also requires a restart.

The pinned [manifest](src/cuda.json) lists PyPI sources for ONNX Runtime GPU
1.26, CUDA 12 and cuDNN 9, plus sizes and SHA-256 for archives, DLLs and
notices. Allow 5 GB free. Setup stages files under the app's local data
directory in `cuda12-v1`. It verifies each archive before reading it and each
file before replacement. Retry or Repair skips intact packages. Progress
includes skipped packages and can pause during verification. If a library is
locked, close all windows and retry with preload disabled. No GPU files belong
in the installer. For isolated testing set `WEEDOUT_CUDA_DIR` to a new absolute
folder before launching.

## Separate Windows checks

Use release builds for the large files. Set `WEEDOUT_WEIGHTS` and
`ORT_DYLIB_PATH` as in the [real-model check](../processing/README.md#real-model-check).
Set `WEEDOUT_WHEELS` to a directory containing the eight archives listed in
the manifest, with original basenames. Set `WEEDOUT_INPUTS` to a folder with
small.png, large.png, fine.png and translucent.png and `WEEDOUT_OUTPUT` to
a fresh absolute path under a disposable directory. Windows can keep scratch
DLLs beside the output locked until the test process exits.

```powershell
cargo test --locked --release -p weedout-application --test cpu -- --ignored
cargo test --locked --release -p weedout-acceleration -- --ignored
cargo test --locked --release -p weedout-application --test hardware -- --ignored
```

The CPU test uses an absent acceleration directory. The hardware test requires
actual CUDA graph assignments and removes its temporary copy of the weights after preload.
The default offline suite simulates inference failure and checks CPU retry.
It does not establish hardware coverage.
