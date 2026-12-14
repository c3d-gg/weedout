# Weedout v0.1.0 · Ubuntu amd64 correction

14 December 2026 · Keep these materials with your existing copy of
`Weedout-0.1.0-ubuntu-amd64.tar.gz` (original archive SHA-256
`ef8d92403085fd24404923d4149c5258ec2f6800bf296bc8f73f2b002e5dca6a`).
You can read or save them without installing anything.

## Missing notices and source

- [Source downloads, MPL terms and Eigen patches](source.md)
- [rembg MIT notice](rembg.txt) for Daniel Gatis and the rembg contributors,
  whose work inspired segmentation and edge refinement
- [Frontend licenses](frontend.txt) for the nine JavaScript packages and Tailwind CSS
- All 289 Rust crate notices and versioned downloads across four files.
  The 236 shared entries are in [A–I](rust-a-i.txt), [J–S](rust-j-s.txt)
  and [T–Z](rust-t-z.txt). Also keep the [53 Ubuntu amd64 entries](rust-ubuntu.txt)
  and [additional moxcms and pxfm headers](headers.txt).

Keep the existing Weedout, shadcn-svelte, PyMatting and ONNX Runtime notices
from the package. [SHA256SUMS](SHA256SUMS) covers both corrections and their
accompanying files. Use the raw files with LF line endings. From a copy of
this directory run `sha256sum -c SHA256SUMS` or compare individual files
with PowerShell `Get-FileHash -Algorithm SHA256 <file>`.

## Native files

The tarball contained weedout (SHA-256
`ff498cc22a5fc4933726041952a5098823ac4e38bc965b388231eb731f78a889`),
libonnxruntime.so and libonnxruntime_providers_shared.so. ELF dependencies
include system GTK/GDK 3, GdkPixbuf, Cairo, GLib/GIO/GObject, WebKitGTK and
JavaScriptCoreGTK 4.1, libsoup 3, OpenSSL 3 and libdbus-1.so.3, plus system
C, C++ and GCC runtime libraries. The tarball did not include these system
libraries. libdbus-sys selected pkg-config without vendoring. The executable
contains the image JPEG encoder and IJG-derived transform::fdct symbols.
The Ubuntu Rust notices include memoffset’s additional raw_field.rs notice.
