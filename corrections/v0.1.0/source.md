# Source for both Weedout v0.1.0 corrections

14 December 2026 · [Windows x64](windows.md) · [Ubuntu amd64](ubuntu.md)

The [original source](https://github.com/c3d-gg/weedout/tree/457b91f0ffccfd859ef5ac19083e9117c1521a2c)
and its lockfiles remain available independently of the retired downloads.
Weedout’s MIT license covers its own work. The [rembg license](https://github.com/danielgatis/rembg/blob/7fb6683169d588f653281d53c3c258838194c950/LICENSE.txt)
covers rembg software. Model weights have separate terms.

## Mozilla Public License 2.0

Download the unmodified crate sources below. Each link returns a gzip-compressed
tar archive. Check its SHA-256 against the table before extracting. Weedout
applied no patches to these crates. The [MPL text](rust-a-i.txt) appears under
cssparser. Each platform’s Rust notices also link every other crate by version.

| Source | SHA-256 in the original Cargo.lock |
| --- | --- |
| [cssparser 0.38.0](https://crates.io/api/v1/crates/cssparser/0.38.0/download) | `11119743ad110e8c1bdccd930d7f5c30c99e5fc76a7b63ec9807e84eef0c5f59` |
| [cssparser-macros 0.7.1](https://crates.io/api/v1/crates/cssparser-macros/0.7.1/download) | `d045de693cb712d0b22c6a64be5b953f67b3ce00ab5ad3dd5d8b441886ab8e1a` |
| [dtoa-short 0.3.5](https://crates.io/api/v1/crates/dtoa-short/0.3.5/download) | `cd1511a7b6a56299bd043a9c167a6d2bfb37bf84a6dfceaba651168adfb43c87` |
| [option-ext 0.2.0](https://crates.io/api/v1/crates/option-ext/0.2.0/download) | `04744f49eae99ab78e0d5c0b603ab218f515ea8cfe5a456d7629ad883a3b6e7d` |
| [selectors 0.41.0](https://crates.io/api/v1/crates/selectors/0.41.0/download) | `8322aebea94a6cc288ff884e8a49bdbceef60206c400c6c46d22e62fc4fd91a6` |

## Eigen source for ONNX Runtime 1.26.0

The [ONNX Runtime notices](https://github.com/microsoft/onnxruntime/blob/v1.26.0/ThirdPartyNotices.txt)
list Eigen under the Mozilla Public License 2.0. To obtain the source used by
the [default build recipe](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/external/eigen.cmake),
download the [Eigen source ZIP](https://github.com/eigen-mirror/eigen/archive/1d8b82b0740839c0de7f1242a3585e3390ff5f33/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip)
pinned in the [dependency manifest](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/deps.txt)
(SHA-1 `05b19b49e6fbb91246be711d801160528c135e34`). Extract it and apply
[s390x-build.patch](https://raw.githubusercontent.com/microsoft/onnxruntime/v1.26.0/cmake/patches/eigen/s390x-build.patch)
then [s390x-build-werror.patch](https://raw.githubusercontent.com/microsoft/onnxruntime/v1.26.0/cmake/patches/eigen/s390x-build-werror.patch)
from the Eigen source root using `patch --binary --ignore-whitespace -p1` for each.

The [vcpkg build](https://github.com/microsoft/onnxruntime/blob/v1.26.0/cmake/external/onnxruntime_external_deps.cmake)
can use an external Eigen package. The default recipe does not establish
which Eigen sources Microsoft used or which code the Windows and Linux CPU
binaries or optional Windows GPU wheel contain.

The archive SHA-256 is `6a60d76351f97132669daeeb721d6bf14b008101883ad2d687a3201c5c461eb0`.
Both patches applied in the order above. Their SHA-256 values are
`6d41f4504f665bc591336c668a1aa16ffc5e0f02fe9c2f9c46c6f5660b54c849` and
`a1a7b0ca8382cb00542587b6bc725f59abd59ad5bb491825f7876ad6e344ef0b`.

## How we reconstructed the inventories

1. Export the commit above. Use Node 24 and pnpm 11.20.0 with
   `pnpm install --frozen-lockfile`. Enable only `build: { license: true }`
   in the desktop Vite configuration for reporting and run `pnpm -r build`.
   The 719 transformed modules produced nine JavaScript license entries.
   The report and Tailwind license matched both v0.1.1 reports after line
   ending normalization. The intervening Svelte edits changed UI markup
   and responsive styling without adding imports.
2. Run Cargo 1.100.1 for each target, `x86_64-pc-windows-msvc` and
   `x86_64-unknown-linux-gnu`, from the exported root.

   ```sh
   cargo tree --locked -p weedout --features custom-protocol --target "$target" \
     --edges normal --prefix none --format '{p}|{f}'
   ```

   We resolved both targets on Linux, including Windows as a cross-target.
   The packaging command enabled custom-protocol with defaults. Tauri
   selected Wry and compression. Both graphs include ICU normalizer and
   properties with compiled data and Unicode notices, plus web_atoms
   generated names and entities. The inventory conservatively includes
   host macros and potentially optimized-out code. It cannot establish
   retention of every generated table or documentation-only diagram.
3. Run the [notice generator and supplements](https://github.com/c3d-gg/weedout/tree/bf20dbff85950fa889767d88405e9aba83581918/scripts)
   against that export for `win32` and `linux` with separate empty output
   directories. Each full report matched the corresponding v0.1.1 notices
   after line ending normalization. These files separate identical sections
   from target-specific ones and strip trailing whitespace. Additional
   dated BSD headers come from moxcms 0.8.2 and pxfm 0.2.1 source files.
   On 14 December 2026 we downloaded all 314 distinct crate archives without
   authentication and verified each SHA-256 against the original Cargo.lock.
4. We checked the original archive hashes, inspected PE and ELF imports
   with `objdump -p` and checked loader strings and ELF symbols. Each pair
   of CPU libraries and both ORT notice files matched v0.1.1 byte for byte
   on the same platform. Neither archive contained weights or NVIDIA libraries.
   The optional GPU wheel was a separate download.

## Open review

Maintainers should seek Microsoft’s exact Eigen build inputs and ask counsel
whether additional source delivery, direct notification to earlier recipients
or other remediation is needed, including any applicable deadlines. Download
statistics cannot identify recipients or establish how many people received a copy.
