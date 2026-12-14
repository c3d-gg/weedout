# Third-party notices and source provenance

The [MIT license](LICENSE) covers original Weedout work. Keep these additional
notices with the relevant code and include them in binary distributions.

- Button and Dialog adapt shadcn-svelte. Keep the
  [full MIT notice](packages/ui/LICENSE.shadcn-svelte.md) and
  [source revision and changes](packages/ui/README.md).
- Foreground cleanup adapts [PyMatting 1.1.16](https://github.com/pymatting/pymatting/tree/v1.1.16),
  `foreground/estimate_foreground_ml.py` (Germer et al., 2020).
  The [full MIT notice](crates/editing/src/edges.rs#L1-L24) is retained
  in the Rust port. No Python runtime or package is shipped with the source.

## rembg

[rembg](https://github.com/danielgatis/rembg) inspired Weedout’s approach to
segmentation and edge refinement. The following [MIT notice](https://github.com/danielgatis/rembg/blob/7fb6683169d588f653281d53c3c258838194c950/LICENSE.txt)
covers the rembg software. Model weights have separate terms.

```text
MIT License

Copyright (c) 2020 Daniel Gatis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Dependency review

In portable builds open `DEPENDENCIES.txt` beside the executable for
frontend and Rust notices and exact crates.io source downloads. Also see
`LICENSE.shadcn-svelte.md`, `UI-README.md`, `PyMatting-LICENSE`, `ORT-LICENSE`
and `ORT-ThirdPartyNotices.txt`. Other relative source paths refer to the
[repository](https://github.com/c3d-gg/weedout) at the matching release tag.

Vite generates the JavaScript report during the frontend build. Packaging
adds Tailwind's license and collects license, copyright, copying and notice
files recursively for the target's normal Cargo dependencies. Review new
versions and any exceptions. Missing upstream crate texts were taken from
these repository roots at the revisions recorded in .cargo_vcs_info.json.

- [alloc-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib/blob/0a81fd6928ea3b33c8cd484aa4575d50ffb98012/LICENSE)
- [dlopen2 and dlopen2_derive](https://github.com/OpenByteDev/dlopen2/blob/cc80e4a0a90d499b677fdf7743699b4b3a43a989/LICENSE)
- [webview2-com and sys](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE)
  and [macros](https://github.com/wravery/webview2-rs/blob/dffa41a8a46d3f5565eefbff2de57d38d399f158/LICENSE)
  have identical MIT texts.

For selectors and clipboard-win the standard MPL-2.0 and Boost 1.0 texts
come from cssparser and error-code respectively.

### Rust source for portable builds

In `DEPENDENCIES.txt`, find the name and version, then download the URL
on the next line. Each .crate file is a gzip-compressed tar archive.
Compare its SHA-256 with the matching `checksum` in the release tag's
`Cargo.lock` and extract with `tar -xzf source.crate`. Weedout applies
no changes to the five MPL-2.0 crates in v0.1.1 (cssparser 0.38.0,
cssparser-macros 0.7.1, dtoa-short 0.3.5, option-ext 0.2.0 and
selectors 0.41.0). The cssparser section includes the full MPL text.

### Inline source notices

The filename scan misses notices inside Rust files. [Packaging](scripts/notices.mjs)
also copies these complete opening comments into the corresponding crate sections
of `DEPENDENCIES.txt`. Recheck the target graph, version, source path, file SHA-256
and comment boundaries together on upgrades.

| Targets | Locked crate and source | Included material |
| --- | --- | --- |
| Both | futures-channel 0.3.34 `src/mpsc/queue.rs` | Dmitry Vyukov's 2010–2011 notice, conditions, disclaimer and views paragraph |
| Both | image 0.25.10 `src/codecs/jpeg/transform.rs` | libjpeg 9a translation, Thomas G. Lane and Guido Vollbeding credits, IJG terms and a separate executable acknowledgment |
| Both | tao 0.38.0 `src/keyboard.rs` | winit and Tauri credits, changes to the two 2017 W3C UI Events documents, titles, URIs, license and short notice for `Key` and `KeyCode` |
| Ubuntu | memoffset 0.9.1 `src/raw_field.rs` | 2020 Gilad Naaman and Ralf Jung MIT notice in addition to the 2017 root notice |

### Additional source credits for both platforms

Read these together with the complete license texts in the named sections
of `DEPENDENCIES.txt`. These credits also supplement the v0.1.1 packages.

- Tauri 2.13.1 initialization scripts (MIT or Apache-2.0) — Copyright 2019-2024 Tauri Programme within The Commons Conservancy.
- web_atoms 0.3.0 table generation (MIT or Apache-2.0) — Copyright 2014-2017 The html5ever Project Developers.
- image 0.25.10 adapts the [doc-comment](https://github.com/GuillaumeGomez/doc-comment)
  macro (MIT) — Copyright (c) 2018 Guillaume Gomez.
- schemars_derive 0.8.22 uses a regex helper at compile time
  (`src/regex_syntax.rs`, MIT) — Copyright (c) 2014 The Rust Project Developers.

The following source headers supplement the BSD three-clause conditions
and disclaimer in the moxcms 0.8.2 and pxfm 0.2.1 sections. Dates follow
the source, including the December 2026 header.

```text
moxcms 0.8.2
Copyright 2024 (c) the Radzivon Bartoshyk. All rights reserved.
Copyright (c) Radzivon Bartoshyk 2/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 3/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 5/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 12/2025. All rights reserved.

moxcms 0.8.2 and pxfm 0.2.1
Copyright (c) Radzivon Bartoshyk 4/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 6/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 7/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 8/2025. All rights reserved.

pxfm 0.2.1
Copyright (c) Radzivon Bartoshyk 9/2025. All rights reserved.
Copyright (c) Radzivon Bartoshyk 12/2026. All rights reserved.
```

### Windows x64 static WebView2 loader

On Windows x64 MSVC, `webview2-com-sys` 0.39.1 stages
`x64/WebView2LoaderStatic.lib` and requests static linkage. The library
matches `build/native/x64/WebView2LoaderStatic.lib` in the signed
[Microsoft.Web.WebView2 1.0.3800.47 NuGet package](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47)
byte for byte.

- Static library SHA-256 `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`
- NuGet package SHA-256 `56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`

The SDK license and notices below accompany the Windows loader. The Rust
bindings have their own MIT license. The WebView2 Runtime is installed
separately. The SDK notices cover the whole package and do not establish
which components the linker retained in Weedout.

#### Microsoft.Web.WebView2 1.0.3800.47 LICENSE.txt

```text
Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * The name of Microsoft Corporation, or the names of its contributors
may not be used to endorse or promote products derived from this
software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

#### Microsoft.Web.WebView2 1.0.3800.47 NOTICE.txt

```text
NOTICES AND INFORMATION
Do Not Translate or Localize

This software incorporates material from third parties. Microsoft makes certain
open source code available at https://3rdpartysource.microsoft.com, or you may
send a check or money order for US $5.00, including the product name, the open
source component name, and version number, to:

Source Code Compliance Team
Microsoft Corporation
One Microsoft Way
Redmond, WA 98052
USA

Notwithstanding any other terms, you may reverse engineer this software to the
extent required to debug changes to any libraries licensed under the GNU Lesser
General Public License.

----------------------------------------------------------------

Antlr3.Runtime 3.5.2-rc1 - BSD 3-Clause

[The "BSD license"]
Copyright (c) 2011 The ANTLR Project
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

 1. Redistributions of source code must retain the above copyright
    notice, this list of conditions and the following disclaimer.
 2. Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in the
    documentation and/or other materials provided with the distribution.
 3. Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived from
    this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

---------------------------------------------------------

---------------------------------------------------------

StringTemplate4 4.0.9-rc1 - BSD 3-Clause

[The "BSD license"]
Copyright (c) 2011 The ANTLR Project
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

 1. Redistributions of source code must retain the above copyright
    notice, this list of conditions and the following disclaimer.
 2. Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in the
    documentation and/or other materials provided with the distribution.
 3. Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived from
    this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

---------------------------------------------------------
```

### Release checks

Use the exact lockfiles. Review the production frontend with
`pnpm licenses list --prod` after installation. The Windows review found
MIT, Apache-2.0 and dual Apache-2.0 OR MIT declarations, including Bits UI,
Svelte and the Tauri API. Check the built bundle too, including generated CSS.
For Rust, inspect `cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc`
and `cargo tree --locked -p weedout --edges normal --features custom-protocol`.
Metadata includes build and test dependencies. Keep raw reports local because
they contain absolute paths.

Review each target and feature set against actual packaged files. Collect
license texts, attribution, upstream NOTICE files and source obligations.
In particular, review MPL-2.0 entries (cssparser, cssparser-macros, dtoa-short,
option-ext and selectors), Unicode data, and combined terms such as brotli
and dpi. This source index does not clear any binary for distribution.

## Model downloads

[Download](apps/desktop/src/Models.svelte) requests one model directly from
rembg. The [catalog](crates/setup/src/lib.rs) checks length and SHA-256.
Keep model weights out of source, installers and mirrors. These checks
identify files. They do not grant rights to use or redistribute weights.

- **BiRefNet Portrait**. The [rembg release](https://github.com/danielgatis/rembg/releases/tag/v0.0.0)
  supplies `BiRefNet-portrait-epoch_150.onnx` (972,666,916 bytes) for people
  and headshots. The local reference matches SHA-256
  `1ba1c8ff5a7bbfadc8d8d13fb11d7be793f91f23d9d466549e37a854f6668f99`.
  Verify upstream provenance, training data terms and license coverage for
  this export before release.
- **BiRefNet General**. The [rembg release](https://github.com/danielgatis/rembg/releases/tag/v0.0.0)
  supplies `BiRefNet-general-epoch_244.onnx` (972,666,916 bytes).
  The local reference copy matches the catalog SHA-256. Verify upstream
  provenance, training data terms and license coverage for this specific
  export before release.
- **BiRefNet General Lite**. [rembg asset 188373238](https://api.github.com/repos/danielgatis/rembg/releases/assets/188373238)
  is `BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx` (224,005,088 bytes).
  GitHub reports no digest. A previous independent rembg download matched
  the catalog. [The uploader's discussion](https://github.com/danielgatis/rembg/pull/665)
  links the [author's v1 release](https://github.com/ZhengPeng7/BiRefNet/releases/tag/v1)
  with a same-name, same-size ONNX and corresponding epoch 232 PTH.
  Compare the original ONNX SHA-256 with the catalog. Confirm that the
  [MIT notice](https://github.com/ZhengPeng7/BiRefNet/blob/main/LICENSE)
  (2024 ZhengPeng) covers this export. The [MIT Lite card](https://huggingface.co/ZhengPeng7/BiRefNet_lite/tree/aa62cd87eafb9cc43056d08ef3615a14628b831d)
  lists safetensors. Review the [general Swin-T training data](https://github.com/ZhengPeng7/BiRefNet#model-zoo),
  including [DIS5K terms](https://github.com/xuebinqin/DIS/blob/main/DIS5K-Dataset-Terms-of-Use.pdf).
- **ViTMatte Small**. [rembg asset 517615076](https://api.github.com/repos/danielgatis/rembg/releases/assets/517615076)
  is `vitmatte-small-distinctions-646.onnx` (114,423,212 bytes). GitHub's
  SHA-256 matches the catalog. [rembg's export notes](https://github.com/danielgatis/rembg/pull/846)
  identify the fixed 1024 × 1024 export. The [code is MIT](https://github.com/hustvl/ViTMatte/blob/main/LICENSE)
  (2023 Hust Vision Lab). The [checkpoint card](https://huggingface.co/hustvl/vitmatte-small-distinctions-646/blob/6a0e75d7214b01f4d1163ede0f15b23afbbd480b/README.md)
  declares Apache-2.0. Obtain the exact input revision, conversion record
  and applicable terms from the exporter. The [Distinctions-646 authors](https://github.com/yuhaoliu7456/CVPR2020-HAttMatting)
  describe academic and noncommercial dataset access.

For each model, document permitted inference and any downstream restrictions
before offering the download publicly. Dataset access conditions alone do
not settle trained-weight rights. For any future redistribution, establish
permission separately and include applicable full MIT notices or the
[Apache 2.0 license](https://www.apache.org/licenses/LICENSE-2.0), retained
attributions, applicable NOTICE content and modification notices under §4.

## CPU runtime

[Processing](crates/processing/src/lib.rs) dynamically loads ONNX Runtime
from an absolute `ORT_DYLIB_PATH` or beside the executable on Windows and Linux. The
[Tauri configuration](apps/desktop/src-tauri/tauri.conf.json) declares no
runtime resource. Check the actual package for any additional staging.

For Windows x64, [Microsoft asset 415503188](https://api.github.com/repos/microsoft/onnxruntime/releases/assets/415503188)
is [onnxruntime-win-x64-1.26.0.zip](https://github.com/microsoft/onnxruntime/releases/tag/v1.26.0)
(75,675,381 bytes). GitHub reports SHA-256
`6ebe99b5564bf4d029b6e93eac9ff423682b6212eade769e9ca3f685eaf500b4`.
If shipping `lib/onnxruntime.dll`, verify the whole archive and staged DLL,
include the archive's full [MIT LICENSE](https://github.com/microsoft/onnxruntime/blob/v1.26.0/LICENSE)
and ThirdPartyNotices.txt, and check any component-specific obligations.
Both notice files matched the GPU notice hashes below. Review other targets,
WebView2 and Visual C++ prerequisites separately.

For Ubuntu amd64, the cached [onnxruntime-linux-x64-1.26.0.tgz](https://github.com/microsoft/onnxruntime/releases/download/v1.26.0/onnxruntime-linux-x64-1.26.0.tgz)
is 8,590,023 bytes and matches the [packaging script](scripts/runtime.mjs)
SHA-256 `1254da24fb389cf39dc0ff3451ab48301740ffbfcbaf646849df92f80ee92c57`.
Verify `lib/libonnxruntime.so.1.26.0` staged as `libonnxruntime.so`,
`lib/libonnxruntime_providers_shared.so` staged under its original basename,
and the archive's LICENSE and ThirdPartyNotices.txt staged as `ORT-LICENSE`
and `ORT-ThirdPartyNotices.txt` in the final package.

## Eigen source for ONNX Runtime 1.26.0

The [ONNX Runtime notices](https://github.com/microsoft/onnxruntime/blob/v1.26.0/ThirdPartyNotices.txt)
include Eigen under MPL 2.0. Both published build recipes pin Eigen
`1d8b82b0740839c0de7f1242a3585e3390ff5f33`. Obtain the source from the
[Eigen source ZIP](https://github.com/eigen-mirror/eigen/archive/1d8b82b0740839c0de7f1242a3585e3390ff5f33/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip)
(SHA-256 `6a60d76351f97132669daeeb721d6bf14b008101883ad2d687a3201c5c461eb0`)
or [GitLab source archive](https://gitlab.com/api/v4/projects/libeigen%2Feigen/repository/archive.tar.gz?sha=1d8b82b0740839c0de7f1242a3585e3390ff5f33).
The 1,891 files matched byte for byte after removing the archive root.
Weedout makes no changes to these libraries.

**Likely release route for Windows and Linux CPU and the optional Windows GPU wheel.**
Extract the source without applying either patch below. Microsoft's
[vcpkg configuration](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/vcpkg-configuration.json)
selects the [Eigen port](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/vcpkg-ports/eigen3/portfile.cmake).
It lists no source patches. It adjusts the installed CMake target check and
copies headers into the include directory. The three runtime binaries report
commit `8c546c37b4` and contain vcpkg paths for other dependencies.
The [build switch](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/external/onnxruntime_external_deps.cmake#L557-L561)
and release templates support this interpretation. We lack a per-build
record confirming the exact Eigen headers and modifications for each binary.

**Default FetchContent route.** The
[dependency manifest](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/deps.txt)
pins the ZIP above by SHA-1 `05b19b49e6fbb91246be711d801160528c135e34`.
To reproduce the [default build recipe](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/external/eigen.cmake),
download [s390x-build.patch](https://raw.githubusercontent.com/microsoft/onnxruntime/v1.26.0/cmake/patches/eigen/s390x-build.patch)
and [s390x-build-werror.patch](https://raw.githubusercontent.com/microsoft/onnxruntime/v1.26.0/cmake/patches/eigen/s390x-build-werror.patch).
Save them beside the extracted directory. From inside that directory run

```sh
patch --binary --ignore-whitespace -p1 < ../s390x-build.patch
patch --binary --ignore-whitespace -p1 < ../s390x-build-werror.patch
```

## Optional Windows x64 acceleration

[Acceleration](apps/desktop/src/Acceleration.svelte) starts installation or
repair from PyPI. The [installer](crates/acceleration/src/lib.rs) verifies
wheels and selected DLLs and notices against the [manifest](crates/acceleration/src/cuda.json).
Keep these files out of source, installers and mirrors. All eight URLs,
sizes and SHA-256 values matched PyPI release metadata. Archive range reads
verified all nine notice hashes independently, without testing DLLs.

- [ONNX Runtime GPU 1.26.0](https://pypi.org/project/onnxruntime-gpu/1.26.0/#files)
  (cp312) supplies the runtime and shared and CUDA providers. Preserve
  `onnxruntime-LICENSE` and `onnxruntime-ThirdPartyNotices.txt`.
- [CUDA runtime 12.9.79](https://pypi.org/project/nvidia-cuda-runtime-cu12/12.9.79/#files),
  [NVRTC 12.9.86](https://pypi.org/project/nvidia-cuda-nvrtc-cu12/12.9.86/#files),
  [cuFFT 11.4.1.4](https://pypi.org/project/nvidia-cufft-cu12/11.4.1.4/#files),
  [cuRAND 10.3.10.19](https://pypi.org/project/nvidia-curand-cu12/10.3.10.19/#files),
  [cuBLAS 12.9.2.10](https://pypi.org/project/nvidia-cublas-cu12/12.9.2.10/#files)
  and [nvJitLink 12.9.86](https://pypi.org/project/nvidia-nvjitlink-cu12/12.9.86/#files)
  carry identical License.txt files. Preserve each copy. Their distribution
  list omits nvJitLink. [CUDA 12.9 Update 1 Attachment A](https://docs.nvidia.com/cuda/archive/12.9.1/eula/index.html)
  lists `libnvJitLink.dll`. Confirm coverage of `nvJitLink_120_0.dll` and
  `nvrtc64_120_0.alt.dll` with NVIDIA before relying on redistribution rights.
- [cuDNN 9.29.0.40](https://pypi.org/project/nvidia-cudnn-cu12/9.29.0.40/#files)
  has a separate LICENSE. Retain it in full. Its chapter 8 supplement
  limits development to NVIDIA GPU systems and lists runtime DLLs for
  conditional distribution.

Both NVIDIA agreements require acceptance before download, installation
or use. Local testing links the [CUDA agreement](https://docs.nvidia.com/cuda/archive/12.9.1/eula/index.html)
and [cuDNN agreement and supplement](https://docs.nvidia.com/deeplearning/cudnn/backend/latest/reference/eula.html)
before each transfer. Verify the linked texts against the pinned wheels
before release, especially the changing cuDNN page and CUDA DLL differences.
The per-attempt choice is never saved. It does not establish clearance.
Determine whether app-managed extraction constitutes distribution. If so,
review CUDA §1.1.2 and cuDNN §1.2, including object-code integration,
added functionality, app-only access, compatible downstream terms, user
protection, enforcement and notification duties. Preserve proprietary and
third-party notices. Check export restrictions. Weedout's MIT grant does
not relicense these libraries.
